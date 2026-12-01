use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct DictionaryEntry {
    pub id: i32,
    pub concept: String,
    pub translations: HashMap<String, String>,
    pub categoria: String,
    pub notas: String,
}

#[derive(Serialize, Clone, Debug)]
pub struct DictionarySearchResponse {
    pub total: usize,
    pub items: Vec<DictionaryEntry>,
}

const EMBEDDED_LEXICON_JSON: &str = include_str!("../resources/lexicon-hch.json");

fn category_priority(category: &str) -> usize {
    match category {
        "salud" => 0,
        "dolor" => 0,
        "sintomas" => 1,
        "anatomia" => 1,
        "emociones" => 2,
        "tiempo" => 3,
        "alimentos" => 4,
        "general" => 5,
        _ => 6,
    }
}

pub(crate) fn normalize(s: &str) -> String {
    s.to_lowercase()
        .chars()
        .map(|c| match c {
            'á' | 'ä' => 'a',
            'é' | 'ë' => 'e',
            'í' => 'i',
            'ï' | 'ɨ' => '+',
            'ó' | 'ö' => 'o',
            'ú' | 'ü' => 'u',
            '+' => '+',
            other => other,
        })
        .filter(|c: &char| c.is_alphanumeric() || *c == ' ' || *c == '\'' || *c == '-' || *c == '+')
        .collect()
}

pub(crate) fn levenshtein(s1: &str, s2: &str) -> usize {
    let s1_chars: Vec<char> = s1.chars().collect();
    let s2_chars: Vec<char> = s2.chars().collect();
    let len1 = s1_chars.len();
    let len2 = s2_chars.len();

    let mut dp: Vec<Vec<usize>> = vec![vec![0; len2 + 1]; len1 + 1];

    for i in 0..=len1 {
        dp[i][0] = i;
    }
    for j in 0..=len2 {
        dp[0][j] = j;
    }

    for i in 1..=len1 {
        for j in 1..=len2 {
            if s1_chars[i - 1] == s2_chars[j - 1] {
                dp[i][j] = dp[i - 1][j - 1];
            } else {
                dp[i][j] =
                    1 + std::cmp::min(dp[i - 1][j], std::cmp::min(dp[i][j - 1], dp[i - 1][j - 1]));
            }
        }
    }

    dp[len1][len2]
}

#[tauri::command]
pub async fn search_dictionary(
    query: String,
    category: String,
    language: Option<String>,
    limit: Option<usize>,
    offset: Option<usize>,
) -> Result<DictionarySearchResponse, String> {
    let limit: usize = limit.unwrap_or(100).min(200).max(1);
    let offset: usize = offset.unwrap_or(0);
    let lang_key: String =
        crate::packages::canonical_language_code(&language.unwrap_or_else(|| "hch".to_string()));
    let snapshot = crate::packages::load_translation_snapshot(&lang_key)?;
    let dictionary = crate::corpus::corpus_to_dictionary(&snapshot.lexicon);

    if query.trim().is_empty() {
        let filtered: Vec<DictionaryEntry> = dictionary
            .into_iter()
            .filter(|entry| category == "todos" || entry.categoria == category)
            .filter(|entry| entry.translations.contains_key(&lang_key))
            .collect();

        let mut filtered = filtered;

        if category == "todos" {
            filtered.sort_by_key(|entry: &DictionaryEntry| {
                (category_priority(&entry.categoria), entry.id)
            });
        }

        let total: usize = filtered.len();
        let items: Vec<DictionaryEntry> = filtered.into_iter().skip(offset).take(limit).collect();

        return Ok(DictionarySearchResponse { total, items });
    }

    let norm_query: String = normalize(&query);
    let mut scored_results: Vec<(DictionaryEntry, usize)> = Vec::new();

    for entry in dictionary {
        if category != "todos" && entry.categoria != category {
            continue;
        }

        let norm_concept: String = normalize(&entry.concept);
        let norm_lang: String = entry
            .translations
            .get(&lang_key)
            .map(|v| normalize(v))
            .unwrap_or_default();

        let mut score: usize = usize::MAX;

        if norm_concept == norm_query || norm_lang == norm_query {
            score = 0;
        } else if norm_concept.starts_with(&norm_query) || norm_lang.starts_with(&norm_query) {
            score = 1;
        } else if norm_concept.contains(&norm_query) || norm_lang.contains(&norm_query) {
            score = 5;
        } else if norm_query.len() > 3 {
            let min_dist_es = norm_concept
                .split_whitespace()
                .map(|w| levenshtein(w, &norm_query))
                .min()
                .unwrap_or(usize::MAX);

            let dist_lang: usize = levenshtein(&norm_lang, &norm_query);

            let min_dist: usize = std::cmp::min(min_dist_es, dist_lang);

            if min_dist <= 2 {
                score = 10 + min_dist;
            }
        }

        if score != usize::MAX {
            let weighted_score = if category == "todos" {
                score.saturating_add(category_priority(&entry.categoria))
            } else {
                score
            };
            scored_results.push((entry, weighted_score));
        }
    }

    for (index, phrase) in snapshot.clinical.iter().enumerate() {
        if category != "todos" && category != "salud" {
            continue;
        }

        let target = normalize(&phrase.target);
        let matches_target =
            target == norm_query || target.starts_with(&norm_query) || target.contains(&norm_query);
        let matches_spanish = phrase.variants.iter().any(|variant| {
            let normalized = normalize(variant);
            normalized == norm_query
                || normalized.starts_with(&norm_query)
                || normalized.contains(&norm_query)
        });

        if matches_target || matches_spanish {
            let concept = phrase
                .variants
                .first()
                .cloned()
                .unwrap_or_else(|| "Frase clínica".to_string());
            let mut translations = std::collections::HashMap::new();
            translations.insert(lang_key.clone(), phrase.target.clone());
            scored_results.push((
                DictionaryEntry {
                    id: -((index + 1) as i32),
                    concept,
                    translations,
                    categoria: "salud".to_string(),
                    notas: "Frase clínica del cartucho; no es una entrada léxica individual."
                        .to_string(),
                },
                0,
            ));
        }
    }

    scored_results.sort_by_key(|&(_, score)| score);

    scored_results.retain(|(entry, _)| entry.translations.contains_key(&lang_key));

    let total: usize = scored_results.len();
    let items: Vec<DictionaryEntry> = scored_results
        .into_iter()
        .skip(offset)
        .take(limit)
        .map(|(entry, _)| entry)
        .collect();

    Ok(DictionarySearchResponse { total, items })
}

pub(crate) fn load_embedded_lexicon() -> Result<crate::corpus::LexiconCorpus, String> {
    serde_json::from_str(EMBEDDED_LEXICON_JSON)
        .map_err(|e| format!("Error al decodificar el léxico incrustado: {}", e))
}
