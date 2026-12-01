import type { CorpusKind, CorpusResourceStatus, LanguageGroup } from './types'

export const KIND_LABEL: Record<CorpusKind, string> = {
  lexicon: 'Léxico',
  clinical: 'Contexto clínico',
  'es-rules': 'Reglas del español',
}

export function resourceLabel(status: CorpusResourceStatus) {
  return status.kind === 'es-rules'
    ? KIND_LABEL['es-rules']
    : `${KIND_LABEL[status.kind]} (${status.languageName ?? status.languageCode ?? 'lengua desconocida'})`
}

export function resourceKey(status: CorpusResourceStatus) {
  return `${status.kind}:${status.languageCode ?? 'global'}`
}

export function formatDay(iso: string | null) {
  if (!iso) return null
  const date = new Date(iso)
  return Number.isNaN(date.getTime())
    ? iso
    : date.toLocaleDateString('es-MX', { dateStyle: 'medium' })
}

const COUNT_LABELS: Record<string, string> = {
  concepts: 'Conceptos',
  translations: 'Traducciones',
  phrases: 'Frases clínicas',
  stopWords: 'Palabras vacías',
  synonyms: 'Sinónimos',
  verbMap: 'Verbos clínicos',
  painTokens: 'Tokens de dolor',
  symptomVerbs: 'Verbos de síntoma',
  emotionVerbs: 'Verbos de emoción',
  durationIgnores: 'Ignorados de duración',
  frequencyTokens: 'Tokens de frecuencia',
}
const COUNT_ORDER = Object.keys(COUNT_LABELS)

export function countLabel(key: string) {
  return COUNT_LABELS[key] ?? key
}

export function orderedCounts(
  counts: Record<string, number>,
): Array<[string, number]> {
  return Object.entries(counts)
    .map(([key, count], index) => {
      const rank = COUNT_ORDER.indexOf(key)
      return {
        key,
        count,
        rank: rank === -1 ? COUNT_ORDER.length + index : rank,
      }
    })
    .sort((a, b) => a.rank - b.rank)
    .map(({ key, count }) => [key, count] as [string, number])
}

export function countsSummary(counts: Record<string, number>) {
  return orderedCounts(counts)
    .map(([key, count]) => `${countLabel(key)}: ${count}`)
    .join(', ')
}

export function groupByLanguage(
  statuses: Array<CorpusResourceStatus>,
): Array<LanguageGroup> {
  const groups = new Map<string, LanguageGroup>()
  for (const status of statuses) {
    if (status.kind === 'es-rules') continue
    const code = status.languageCode ?? '?'
    const group = groups.get(code) ?? {
      code,
      name: status.languageName ?? code,
      resources: [],
    }
    group.resources.push(status)
    groups.set(code, group)
  }
  return [...groups.values()]
}
