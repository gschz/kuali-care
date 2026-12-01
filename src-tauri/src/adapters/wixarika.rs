use std::collections::{HashMap, HashSet};

use super::{LanguageAdapter, LanguageDirection};
use crate::corpus::LexiconEntry;
use crate::dictionary::{levenshtein, normalize};
use crate::packages::CorpusSnapshot;
use crate::packages::{ClinicalPhrase, EsRules};

struct TranslationContext {
    phrases: Vec<PhraseEntry>,
    index: HashMap<String, Vec<usize>>,
    spanish_vocab: HashSet<String>,
    category_index: HashMap<String, HashMap<String, String>>,
    word_index: HashMap<String, String>,
    clinical_phrases: Vec<ClinicalPhrase>,
    es_rules: EsRules,
}

struct WixTranslationContext {
    phrases: Vec<PhraseEntry>,
    index: HashMap<String, Vec<usize>>,
    clinical_phrases: Vec<ClinicalPhrase>,
}

#[derive(Clone)]
struct PhraseEntry {
    source_tokens: Vec<String>,
    source_joined: String,
    target: String,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum MatchKind {
    Exact,
    Fuzzy,
}

struct MatchCandidate {
    idx: usize,
    len: usize,
    kind: MatchKind,
    distance: usize,
}

struct WordToken {
    raw: String,
    lemma: String,
}

struct WixWordToken {
    raw: String,
    norm: String,
}

enum Token {
    Word { raw: String, norm: String },
    Sep(String),
}

fn is_word_char(c: char) -> bool {
    c.is_alphanumeric() || c == '\'' || c == '-' || c == '+'
}

fn tokenize(text: &str) -> Vec<Token> {
    let mut tokens = Vec::new();
    let mut buf = String::new();
    let mut in_word: Option<bool> = None;

    for c in text.chars() {
        let word_char = is_word_char(c);

        match in_word {
            Some(true) if !word_char => {
                let raw = std::mem::take(&mut buf);
                let norm = normalize(&raw);
                tokens.push(Token::Word { raw, norm });
                buf.push(c);
                in_word = Some(false);
            }
            Some(false) if word_char => {
                let raw = std::mem::take(&mut buf);
                tokens.push(Token::Sep(raw));
                buf.push(c);
                in_word = Some(true);
            }
            None => {
                buf.push(c);
                in_word = Some(word_char);
            }
            _ => {
                buf.push(c);
            }
        }
    }

    if !buf.is_empty() {
        if in_word == Some(true) {
            let raw = std::mem::take(&mut buf);
            let norm = normalize(&raw);
            tokens.push(Token::Word { raw, norm });
        } else {
            tokens.push(Token::Sep(buf));
        }
    }

    tokens
}

fn spanish_variants(espanol: &str) -> Vec<String> {
    espanol
        .split(|c| c == ',' || c == ';' || c == '/')
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string())
        .collect()
}

fn wix_variants(entry: &LexiconEntry) -> Vec<String> {
    let mut variants = Vec::new();
    let mut seen = HashSet::new();

    let wix_value = entry.translation.as_str();

    for source in [wix_value] {
        if source.trim().is_empty() {
            continue;
        }

        for part in source.split(|c| c == ',' || c == ';' || c == '/') {
            let trimmed = part.trim();
            if trimmed.is_empty() || trimmed.starts_with('-') {
                continue;
            }

            let normalized = normalize(trimmed);
            if normalized.is_empty() {
                continue;
            }

            if seen.insert(normalized.clone()) {
                variants.push(normalized);
            }
        }
    }

    variants
}

fn singularize_token(token: &str) -> String {
    if token.len() > 4 && token.ends_with("ces") {
        let base = &token[..token.len() - 3];
        return format!("{}z", base);
    }

    if token.len() > 4 && token.ends_with("es") {
        return token[..token.len() - 2].to_string();
    }

    if token.len() > 3 && token.ends_with('s') {
        return token[..token.len() - 1].to_string();
    }

    token.to_string()
}

fn build_spanish_vocab(dictionary: &[LexiconEntry]) -> HashSet<String> {
    let mut vocab = HashSet::new();

    for entry in dictionary {
        for variant in spanish_variants(&entry.concept) {
            let normalized = normalize(&variant);
            for token in normalized.split_whitespace() {
                if token.is_empty() {
                    continue;
                }
                vocab.insert(token.to_string());
                let singular = singularize_token(token);
                vocab.insert(singular);
            }
        }
    }

    vocab
}

fn normalize_spanish_token_from_norm(
    norm: &str,
    vocab: &HashSet<String>,
    rules: &EsRules,
) -> String {
    if norm.is_empty() {
        return String::new();
    }

    let mut token = match norm {
        "del" => "de",
        "al" => "a",
        other => other,
    }
    .to_string();

    token = singularize_token(&token);

    for (from, to) in &rules.verb_map {
        if token == *from {
            token = to.clone();
            break;
        }
    }

    for (from, to) in &rules.synonyms {
        if token == *from && vocab.contains(to) {
            token = to.clone();
            break;
        }
    }

    if token.len() > 3 && token.ends_with('a') {
        let masculine = format!("{}o", &token[..token.len() - 1]);
        if vocab.contains(&masculine) {
            token = masculine;
        }
    }

    token
}

fn normalize_spanish_phrase(text: &str, vocab: &HashSet<String>, rules: &EsRules) -> String {
    normalize(text)
        .split_whitespace()
        .map(|token| normalize_spanish_token_from_norm(token, vocab, rules))
        .filter(|token| !token.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

fn build_phrase_index(
    dictionary: &[LexiconEntry],
    vocab: &HashSet<String>,
    rules: &EsRules,
) -> (Vec<PhraseEntry>, HashMap<String, Vec<usize>>) {
    let mut phrases = Vec::new();
    let mut index: HashMap<String, Vec<usize>> = HashMap::new();

    for entry in dictionary {
        let target = entry.translation.clone();

        if target.trim().is_empty() {
            continue;
        }

        for variant in spanish_variants(&entry.concept) {
            let normalized = normalize_spanish_phrase(&variant, vocab, rules);
            let tokens: Vec<String> = normalized
                .split_whitespace()
                .map(|s| s.to_string())
                .collect();

            if tokens.is_empty() {
                continue;
            }

            let phrase = PhraseEntry {
                source_tokens: tokens.clone(),
                source_joined: normalized,
                target: target.clone(),
            };

            let idx = phrases.len();
            phrases.push(phrase);
            index.entry(tokens[0].clone()).or_default().push(idx);
        }
    }

    (phrases, index)
}

fn build_wix_phrase_index(
    dictionary: &[LexiconEntry],
) -> (Vec<PhraseEntry>, HashMap<String, Vec<usize>>) {
    let mut phrases = Vec::new();
    let mut index: HashMap<String, Vec<usize>> = HashMap::new();

    for entry in dictionary {
        let target = entry.concept.trim();
        if target.is_empty() {
            continue;
        }

        for normalized in wix_variants(entry) {
            let tokens: Vec<String> = normalized
                .split_whitespace()
                .map(|s| s.to_string())
                .collect();

            if tokens.is_empty() {
                continue;
            }

            let phrase = PhraseEntry {
                source_tokens: tokens.clone(),
                source_joined: normalized,
                target: target.to_string(),
            };

            let idx = phrases.len();
            phrases.push(phrase);
            index.entry(tokens[0].clone()).or_default().push(idx);
        }
    }

    (phrases, index)
}

fn category_priority(category: &str) -> u8 {
    match category {
        "salud" => 0,
        "sintomas" => 1,
        "dolor" => 1,
        "anatomia" => 2,
        "emociones" => 3,
        "general" => 4,
        _ => 5,
    }
}

fn build_category_index(
    dictionary: &[LexiconEntry],
    vocab: &HashSet<String>,
    rules: &EsRules,
) -> HashMap<String, HashMap<String, String>> {
    let mut index: HashMap<String, HashMap<String, String>> = HashMap::new();

    for entry in dictionary {
        let target = entry.translation.clone();

        if target.trim().is_empty() {
            continue;
        }

        for variant in spanish_variants(&entry.concept) {
            let normalized = normalize_spanish_phrase(&variant, vocab, rules);
            for token in normalized.split_whitespace() {
                if token.len() < 2 || rules.stop_words.iter().any(|stop| stop == token) {
                    continue;
                }

                let category_map = index
                    .entry(entry.category.clone())
                    .or_insert_with(HashMap::new);
                category_map
                    .entry(token.to_string())
                    .or_insert_with(|| target.clone());
            }
        }
    }

    index
}

fn build_word_index(
    dictionary: &[LexiconEntry],
    vocab: &HashSet<String>,
    rules: &EsRules,
) -> HashMap<String, String> {
    let mut index: HashMap<String, (String, u8)> = HashMap::new();

    for entry in dictionary {
        let target = entry.translation.clone();

        if target.trim().is_empty() {
            continue;
        }

        let priority = category_priority(&entry.category);

        for variant in spanish_variants(&entry.concept) {
            let normalized = normalize_spanish_phrase(&variant, vocab, rules);
            let tokens: Vec<&str> = normalized.split_whitespace().collect();

            if tokens.len() != 1 {
                continue;
            }

            let token = tokens[0].to_string();
            match index.get(&token) {
                None => {
                    index.insert(token, (target.clone(), priority));
                }
                Some((_, existing_priority)) if priority < *existing_priority => {
                    index.insert(token, (target.clone(), priority));
                }
                _ => {}
            }
        }
    }

    index
        .into_iter()
        .map(|(token, (target, _))| (token, target))
        .collect()
}

fn build_translation_context(
    dictionary: &[LexiconEntry],
    clinical_phrases: Vec<ClinicalPhrase>,
    es_rules: EsRules,
) -> TranslationContext {
    let spanish_vocab = build_spanish_vocab(dictionary);
    let (phrases, index) = build_phrase_index(dictionary, &spanish_vocab, &es_rules);
    let category_index = build_category_index(dictionary, &spanish_vocab, &es_rules);
    let word_index = build_word_index(dictionary, &spanish_vocab, &es_rules);

    TranslationContext {
        phrases,
        index,
        spanish_vocab,
        category_index,
        word_index,
        clinical_phrases,
        es_rules,
    }
}

fn build_wix_translation_context(
    dictionary: &[LexiconEntry],
    clinical_phrases: Vec<ClinicalPhrase>,
) -> WixTranslationContext {
    let (phrases, index) = build_wix_phrase_index(dictionary);

    WixTranslationContext {
        phrases,
        index,
        clinical_phrases,
    }
}

fn max_distance(len: usize) -> usize {
    let scaled = (len / 6).max(1);
    scaled.min(3)
}

fn better_match(candidate: &MatchCandidate, best: &Option<MatchCandidate>) -> bool {
    match best {
        None => true,
        Some(current) => {
            let cand_rank = match candidate.kind {
                MatchKind::Exact => 0,
                MatchKind::Fuzzy => 1,
            };
            let curr_rank = match current.kind {
                MatchKind::Exact => 0,
                MatchKind::Fuzzy => 1,
            };

            cand_rank < curr_rank
                || (cand_rank == curr_rank && candidate.distance < current.distance)
                || (cand_rank == curr_rank
                    && candidate.distance == current.distance
                    && candidate.len > current.len)
        }
    }
}

fn apply_case(translation: &str, source: &str) -> String {
    if translation.is_empty() {
        return String::new();
    }

    if source.chars().all(|c| c.is_uppercase()) {
        return translation.to_uppercase();
    }

    if source
        .chars()
        .next()
        .map(|c| c.is_uppercase())
        .unwrap_or(false)
    {
        let mut chars = translation.chars();
        if let Some(first) = chars.next() {
            let mut out = String::new();
            out.extend(first.to_uppercase());
            out.push_str(chars.as_str());
            return out;
        }
    }

    translation.to_string()
}

fn build_word_tokens(
    tokens: &[Token],
    vocab: &HashSet<String>,
    rules: &EsRules,
) -> (Vec<WordToken>, Vec<usize>) {
    let mut word_positions = Vec::new();
    let mut words = Vec::new();

    for (i, token) in tokens.iter().enumerate() {
        if let Token::Word { raw, norm } = token {
            word_positions.push(i);
            let lemma = normalize_spanish_token_from_norm(norm, vocab, rules);
            words.push(WordToken {
                raw: raw.clone(),
                lemma,
            });
        }
    }

    (words, word_positions)
}

fn build_wix_word_tokens(tokens: &[Token]) -> (Vec<WixWordToken>, Vec<usize>) {
    let mut word_positions = Vec::new();
    let mut words = Vec::new();

    for (i, token) in tokens.iter().enumerate() {
        if let Token::Word { raw, norm } = token {
            word_positions.push(i);
            words.push(WixWordToken {
                raw: raw.clone(),
                norm: norm.clone(),
            });
        }
    }

    (words, word_positions)
}

fn extract_prefix_suffix(tokens: &[Token], word_positions: &[usize]) -> (String, String) {
    let mut prefix = String::new();
    let mut suffix = String::new();

    if let Some(&first) = word_positions.first() {
        for token in &tokens[..first] {
            if let Token::Sep(raw) = token {
                prefix.push_str(raw);
            }
        }
    }

    if let Some(&last) = word_positions.last() {
        for token in &tokens[last + 1..] {
            if let Token::Sep(raw) = token {
                suffix.push_str(raw);
            }
        }
    }

    (prefix, suffix)
}

fn find_category_translation(
    words: &[WordToken],
    category_index: &HashMap<String, HashMap<String, String>>,
    category: &str,
) -> Option<String> {
    let map = category_index.get(category)?;
    for word in words {
        if let Some(target) = map.get(&word.lemma) {
            return Some(target.clone());
        }
    }

    None
}

fn find_category_translation_for_token(
    category_index: &HashMap<String, HashMap<String, String>>,
    category: &str,
    token: &str,
) -> Option<String> {
    category_index
        .get(category)
        .and_then(|map| map.get(token).cloned())
}

fn find_slot_translation(
    words: &[WordToken],
    category_index: &HashMap<String, HashMap<String, String>>,
    categories: &[&str],
    ignore: &[String],
    stop_words: &[String],
) -> Option<String> {
    for word in words {
        let lemma = word.lemma.as_str();
        let is_ignored = lemma.is_empty()
            || stop_words.iter().any(|stop| stop == lemma)
            || ignore.iter().any(|skip| skip == lemma);
        if is_ignored {
            continue;
        }

        for category in categories {
            if let Some(target) = category_index.get(*category).and_then(|map| map.get(lemma)) {
                return Some(target.clone());
            }
        }
    }

    None
}

fn find_word_translation(context: &TranslationContext, token: &str) -> Option<String> {
    context.word_index.get(token).cloned()
}

fn extract_number_tokens(words: &[WordToken]) -> Vec<String> {
    let mut numbers = Vec::new();
    for word in words {
        if word.raw.chars().any(|c| c.is_ascii_digit()) {
            numbers.push(word.raw.clone());
        }
    }

    numbers
}

fn contains_any(words: &[WordToken], candidates: &[String]) -> Option<String> {
    for word in words {
        if candidates.iter().any(|candidate| candidate == &word.lemma) {
            return Some(word.lemma.clone());
        }
    }

    None
}

fn try_translate_medical_phrases(text: &str, context: &TranslationContext) -> Option<String> {
    let normalized = normalize_spanish_phrase(text, &context.spanish_vocab, &context.es_rules);
    if normalized.is_empty() {
        return None;
    }

    let tokens = tokenize(text);
    let (_words, word_positions) =
        build_word_tokens(&tokens, &context.spanish_vocab, &context.es_rules);

    if word_positions.is_empty() {
        return None;
    }

    let (prefix, suffix) = extract_prefix_suffix(&tokens, &word_positions);
    let mut best_target: Option<&str> = None;
    let mut best_distance = usize::MAX;

    for phrase in &context.clinical_phrases {
        for variant in &phrase.variants {
            let variant_norm =
                normalize_spanish_phrase(variant, &context.spanish_vocab, &context.es_rules);
            if variant_norm.is_empty() {
                continue;
            }

            if variant_norm == normalized {
                return Some(format!("{}{}{}", prefix, phrase.target, suffix));
            }

            if variant_norm.len() < 4 {
                continue;
            }

            let dist = levenshtein(&variant_norm, &normalized);
            let max_dist = max_distance(variant_norm.len());
            if dist <= max_dist && dist < best_distance {
                best_distance = dist;
                best_target = Some(&phrase.target);
            }
        }
    }

    best_target.map(|target| format!("{}{}{}", prefix, target, suffix))
}

fn try_translate_pain_template(text: &str, context: &TranslationContext) -> Option<String> {
    let tokens = tokenize(text);
    let (words, word_positions) =
        build_word_tokens(&tokens, &context.spanish_vocab, &context.es_rules);

    if words.is_empty() {
        return None;
    }

    let pain_token = contains_any(&words, &context.es_rules.pain_tokens)?;
    let pain_translation =
        find_category_translation_for_token(&context.category_index, "dolor", &pain_token)
            .or_else(|| {
                find_category_translation_for_token(&context.category_index, "dolor", "dolor")
            })?;

    let anatomy_translation =
        find_category_translation(&words, &context.category_index, "anatomia")?;

    let (prefix, suffix) = extract_prefix_suffix(&tokens, &word_positions);
    let translated = format!("{} {}", pain_translation, anatomy_translation);

    Some(format!("{}{}{}", prefix, translated, suffix))
}

fn try_translate_symptom_template(text: &str, context: &TranslationContext) -> Option<String> {
    let tokens = tokenize(text);
    let (words, word_positions) =
        build_word_tokens(&tokens, &context.spanish_vocab, &context.es_rules);
    if words.is_empty() {
        return None;
    }

    let verb_lemma = contains_any(&words, &context.es_rules.symptom_verbs)?;
    let symptom_translation = find_slot_translation(
        &words,
        &context.category_index,
        &["sintomas", "salud", "dolor"],
        &context.es_rules.symptom_verbs,
        &context.es_rules.stop_words,
    )?;

    let (prefix, suffix) = extract_prefix_suffix(&tokens, &word_positions);
    let verb_translation = find_word_translation(context, &verb_lemma);

    let translated = if let Some(verb) = verb_translation {
        format!("{} {}", verb, symptom_translation)
    } else {
        symptom_translation
    };

    Some(format!("{}{}{}", prefix, translated, suffix))
}

fn try_translate_emotion_template(text: &str, context: &TranslationContext) -> Option<String> {
    let tokens = tokenize(text);
    let (words, word_positions) =
        build_word_tokens(&tokens, &context.spanish_vocab, &context.es_rules);
    if words.is_empty() {
        return None;
    }

    let verb_lemma = contains_any(&words, &context.es_rules.emotion_verbs)?;
    let emotion_translation = find_slot_translation(
        &words,
        &context.category_index,
        &["emociones"],
        &context.es_rules.emotion_verbs,
        &context.es_rules.stop_words,
    )?;

    let (prefix, suffix) = extract_prefix_suffix(&tokens, &word_positions);
    let verb_translation = find_word_translation(context, &verb_lemma);

    let translated = if let Some(verb) = verb_translation {
        format!("{} {}", verb, emotion_translation)
    } else {
        emotion_translation
    };

    Some(format!("{}{}{}", prefix, translated, suffix))
}

fn try_translate_time_template(text: &str, context: &TranslationContext) -> Option<String> {
    let tokens = tokenize(text);
    let (words, word_positions) =
        build_word_tokens(&tokens, &context.spanish_vocab, &context.es_rules);

    if words.is_empty() {
        return None;
    }

    let time_translation = find_slot_translation(
        &words,
        &context.category_index,
        &["tiempo"],
        &context.es_rules.duration_ignores,
        &context.es_rules.stop_words,
    )?;

    let symptom_translation = find_slot_translation(
        &words,
        &context.category_index,
        &["sintomas", "salud", "dolor"],
        &context.es_rules.duration_ignores,
        &context.es_rules.stop_words,
    );

    let verb_lemma = contains_any(&words, &context.es_rules.symptom_verbs);
    let verb_translation = verb_lemma
        .as_deref()
        .and_then(|lemma| find_word_translation(context, lemma));

    if symptom_translation.is_none() && verb_translation.is_none() {
        return None;
    }

    let numbers = extract_number_tokens(&words);
    let (prefix, suffix) = extract_prefix_suffix(&tokens, &word_positions);
    let mut parts = Vec::new();

    if let Some(verb) = verb_translation {
        parts.push(verb);
    }

    if let Some(symptom) = symptom_translation {
        parts.push(symptom);
    }

    if !numbers.is_empty() {
        parts.push(numbers.join(" "));
    }

    if let Some(freq) = contains_any(&words, &context.es_rules.frequency_tokens) {
        if let Some(freq_tr) = find_slot_translation(
            &words,
            &context.category_index,
            &["tiempo"],
            std::slice::from_ref(&freq),
            &context.es_rules.stop_words,
        ) {
            parts.push(freq_tr);
        }
    }

    parts.push(time_translation);

    Some(format!("{}{}{}", prefix, parts.join(" "), suffix))
}

fn translate_text_with_phrases(text: &str, context: &TranslationContext) -> String {
    let tokens = tokenize(text);
    let (words, word_positions) =
        build_word_tokens(&tokens, &context.spanish_vocab, &context.es_rules);

    if word_positions.is_empty() {
        return text.to_string();
    }

    let mut prefix = String::new();
    for token in &tokens[..word_positions[0]] {
        if let Token::Sep(raw) = token {
            prefix.push_str(raw);
        }
    }

    let mut after_word = Vec::with_capacity(words.len());
    for (i, &idx) in word_positions.iter().enumerate() {
        let start = idx + 1;
        let end = if i + 1 < word_positions.len() {
            word_positions[i + 1]
        } else {
            tokens.len()
        };

        let mut sep = String::new();
        for token in &tokens[start..end] {
            if let Token::Sep(raw) = token {
                sep.push_str(raw);
            }
        }
        after_word.push(sep);
    }

    let mut output = String::new();
    output.push_str(&prefix);

    let mut i = 0;
    while i < words.len() {
        let word = &words[i];
        let mut best: Option<MatchCandidate> = None;

        if !word.lemma.is_empty() {
            if let Some(candidates) = context.index.get(&word.lemma) {
                for &idx in candidates {
                    let phrase = &context.phrases[idx];
                    let len = phrase.source_tokens.len();

                    if i + len > words.len() {
                        continue;
                    }

                    let exact = phrase
                        .source_tokens
                        .iter()
                        .zip(words[i..i + len].iter())
                        .all(|(p, w)| p == &w.lemma);

                    if exact {
                        let candidate = MatchCandidate {
                            idx,
                            len,
                            kind: MatchKind::Exact,
                            distance: 0,
                        };

                        if better_match(&candidate, &best) {
                            best = Some(candidate);
                        }

                        continue;
                    }

                    if phrase.source_joined.len() < 4 {
                        continue;
                    }

                    let input_joined = words[i..i + len]
                        .iter()
                        .map(|w| w.lemma.as_str())
                        .collect::<Vec<_>>()
                        .join(" ");

                    let dist = levenshtein(&phrase.source_joined, &input_joined);
                    let max_dist = max_distance(phrase.source_joined.len());

                    if dist <= max_dist {
                        let candidate = MatchCandidate {
                            idx,
                            len,
                            kind: MatchKind::Fuzzy,
                            distance: dist,
                        };

                        if better_match(&candidate, &best) {
                            best = Some(candidate);
                        }
                    }
                }
            }
        }

        if let Some(best) = best {
            let phrase = &context.phrases[best.idx];
            let translated = apply_case(&phrase.target, &word.raw);
            output.push_str(&translated);
            output.push_str(&after_word[i + best.len - 1]);
            i += best.len;
        } else {
            output.push_str(&word.raw);
            output.push_str(&after_word[i]);
            i += 1;
        }
    }

    output
}

fn translate_wix_clinical_phrase(
    text: &str,
    clinical_phrases: &[ClinicalPhrase],
) -> Option<String> {
    let normalized = normalize(text);
    clinical_phrases.iter().find_map(|phrase| {
        let target = normalize(&phrase.target);
        if target == normalized {
            phrase.variants.first().cloned()
        } else {
            None
        }
    })
}

fn translate_wix_with_phrases(text: &str, context: &WixTranslationContext) -> String {
    let tokens = tokenize(text);
    let (words, word_positions) = build_wix_word_tokens(&tokens);

    if word_positions.is_empty() {
        return text.to_string();
    }

    let mut prefix = String::new();
    for token in &tokens[..word_positions[0]] {
        if let Token::Sep(raw) = token {
            prefix.push_str(raw);
        }
    }

    let mut after_word = Vec::with_capacity(words.len());
    for (i, &idx) in word_positions.iter().enumerate() {
        let start = idx + 1;
        let end = if i + 1 < word_positions.len() {
            word_positions[i + 1]
        } else {
            tokens.len()
        };

        let mut sep = String::new();
        for token in &tokens[start..end] {
            if let Token::Sep(raw) = token {
                sep.push_str(raw);
            }
        }
        after_word.push(sep);
    }

    let mut output = String::new();
    output.push_str(&prefix);

    let mut i = 0;
    while i < words.len() {
        let word = &words[i];
        let mut best: Option<MatchCandidate> = None;

        if !word.norm.is_empty() {
            if let Some(candidates) = context.index.get(&word.norm) {
                for &idx in candidates {
                    let phrase = &context.phrases[idx];
                    let len = phrase.source_tokens.len();

                    if i + len > words.len() {
                        continue;
                    }

                    let exact = phrase
                        .source_tokens
                        .iter()
                        .zip(words[i..i + len].iter())
                        .all(|(p, w)| p == &w.norm);

                    if exact {
                        let candidate = MatchCandidate {
                            idx,
                            len,
                            kind: MatchKind::Exact,
                            distance: 0,
                        };

                        if better_match(&candidate, &best) {
                            best = Some(candidate);
                        }

                        continue;
                    }

                    if phrase.source_joined.len() < 4 {
                        continue;
                    }

                    let input_joined = words[i..i + len]
                        .iter()
                        .map(|w| w.norm.as_str())
                        .collect::<Vec<_>>()
                        .join(" ");

                    let dist = levenshtein(&phrase.source_joined, &input_joined);
                    let max_dist = max_distance(phrase.source_joined.len());

                    if dist <= max_dist {
                        let candidate = MatchCandidate {
                            idx,
                            len,
                            kind: MatchKind::Fuzzy,
                            distance: dist,
                        };

                        if better_match(&candidate, &best) {
                            best = Some(candidate);
                        }
                    }
                }
            }
        }

        if let Some(best) = best {
            let phrase = &context.phrases[best.idx];
            output.push_str(&phrase.target);
            output.push_str(&after_word[i + best.len - 1]);
            i += best.len;
        } else {
            output.push_str(&word.raw);
            output.push_str(&after_word[i]);
            i += 1;
        }
    }

    output
}

pub struct WixarikaAdapter;

impl WixarikaAdapter {
    pub fn new() -> Self {
        Self
    }
}

impl LanguageAdapter for WixarikaAdapter {
    fn code(&self) -> &str {
        "hch"
    }

    fn name(&self) -> &str {
        "Wixárika"
    }

    fn directions(&self) -> Vec<LanguageDirection> {
        vec![
            LanguageDirection {
                from: "es".into(),
                to: "hch".into(),
            },
            LanguageDirection {
                from: "hch".into(),
                to: "es".into(),
            },
        ]
    }

    fn translate_from_spanish(
        &self,
        text: &str,
        snapshot: &CorpusSnapshot,
    ) -> Result<String, String> {
        if text.trim().is_empty() {
            return Ok(String::new());
        }

        let dictionary = snapshot.lexicon.entries_for_language("hch");
        let context = build_translation_context(
            &dictionary,
            snapshot.clinical.clone(),
            snapshot.es_rules.clone(),
        );

        if let Some(translation) = try_translate_medical_phrases(text, &context) {
            return Ok(translation);
        }

        if let Some(translation) = try_translate_pain_template(text, &context) {
            return Ok(translation);
        }

        if let Some(translation) = try_translate_emotion_template(text, &context) {
            return Ok(translation);
        }

        if let Some(translation) = try_translate_symptom_template(text, &context) {
            return Ok(translation);
        }

        if let Some(translation) = try_translate_time_template(text, &context) {
            return Ok(translation);
        }

        Ok(translate_text_with_phrases(text, &context))
    }

    fn translate_to_spanish(
        &self,
        text: &str,
        snapshot: &CorpusSnapshot,
    ) -> Result<String, String> {
        if text.trim().is_empty() {
            return Ok(String::new());
        }

        let dictionary = snapshot.lexicon.entries_for_language("hch");
        let context = build_wix_translation_context(&dictionary, snapshot.clinical.clone());

        if let Some(translation) = translate_wix_clinical_phrase(text, &context.clinical_phrases) {
            return Ok(translation);
        }

        Ok(translate_wix_with_phrases(text, &context))
    }

    fn normalize_token(&self, token: &str) -> String {
        normalize(token)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wixarika_adapter_code_and_name() {
        let adapter = WixarikaAdapter::new();
        assert_eq!(adapter.code(), "hch");
        assert_eq!(adapter.name(), "Wixárika");
    }

    #[test]
    fn wixarika_adapter_directions() {
        let adapter = WixarikaAdapter::new();
        let dirs = adapter.directions();
        assert_eq!(dirs.len(), 2);
        assert_eq!(dirs[0].from, "es");
        assert_eq!(dirs[0].to, "hch");
        assert_eq!(dirs[1].from, "hch");
        assert_eq!(dirs[1].to, "es");
    }

    #[test]
    fn wixarika_empty_input_returns_empty() {
        let adapter = WixarikaAdapter::new();
        let snapshot = crate::packages::load_translation_snapshot("wix").unwrap();
        let result = adapter.translate_from_spanish("", &snapshot).unwrap();
        assert_eq!(result, "");
    }

    #[test]
    fn wixarika_medical_phrase_match() {
        let adapter = WixarikaAdapter::new();
        let snapshot = crate::packages::load_translation_snapshot("wix").unwrap();
        let result = adapter
            .translate_from_spanish("¿Qué le duele?", &snapshot)
            .unwrap();
        assert_eq!(result, "¿piicucuíne?");
    }

    #[test]
    fn wixarika_clinical_phrase_match() {
        let adapter = WixarikaAdapter::new();
        let snapshot = crate::packages::load_translation_snapshot("hch").unwrap();
        let result = adapter
            .translate_to_spanish("Peh+iyaka.", &snapshot)
            .unwrap();
        assert_eq!(result, "Fiebre (calentura)");
    }

    #[test]
    fn wixarika_to_spanish_empty() {
        let adapter = WixarikaAdapter::new();
        let snapshot = crate::packages::load_translation_snapshot("wix").unwrap();
        let result = adapter.translate_to_spanish("", &snapshot).unwrap();
        assert_eq!(result, "");
    }

    #[test]
    fn wixarika_normalize_token() {
        let adapter = WixarikaAdapter::new();
        assert_eq!(adapter.normalize_token("Árbol"), "arbol");
    }

    #[test]
    fn wixarika_golden_generate() {
        let adapter = WixarikaAdapter::new();
        let snapshot = crate::packages::load_translation_snapshot("wix").unwrap();

        let test_cases: Vec<(&str, &str, &str)> = vec![
            ("es", "wix", "¿Qué le duele?"),
            ("es", "wix", "Tengo dolor de cabeza"),
            ("es", "wix", "Me duele el estómago"),
            ("es", "wix", "Tengo fiebre"),
            ("es", "wix", "¿Qué tienes?"),
            ("es", "wix", "Tengo sueno"),
            ("es", "wix", "Tengo hambre"),
            ("es", "wix", "Estoy enfermo"),
            ("es", "wix", "Tengo diarrea"),
            ("es", "wix", "Tengo tos"),
            ("es", "wix", "Siento tristeza"),
            ("wix", "es", "piicucuíne"),
            ("wix", "es", "t+cúuye"),
            ("wix", "es", "nepeucum+c+"),
        ];

        let mut golden = Vec::new();
        for (src, tgt, input) in &test_cases {
            let result = if *src == "es" {
                adapter.translate_from_spanish(input, &snapshot)
            } else {
                adapter.translate_to_spanish(input, &snapshot)
            };
            match result {
                Ok(output) => {
                    golden.push(format!(
                        r#"  {{ "input": "{}", "source_lang": "{}", "target_lang": "{}", "expected_output": "{}" }}"#,
                        input.replace('"', "\\\""),
                        src,
                        tgt,
                        output.replace('"', "\\\"")
                    ));
                }
                Err(e) => {
                    eprintln!("ERROR {}: {} → {}: {}", src, input, tgt, e);
                }
            }
        }

        println!("[");
        for (i, entry) in golden.iter().enumerate() {
            if i < golden.len() - 1 {
                println!("{},", entry);
            } else {
                println!("{}", entry);
            }
        }
        println!("]");
    }
}
