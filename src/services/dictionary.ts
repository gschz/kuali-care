import { invoke } from '@tauri-apps/api/core'

export interface DictionaryEntry {
  id: number
  concept: string
  translations: Record<string, string>
  categoria: string
  notas: string
}

export interface ClinicalPhrase {
  variants: Array<string>
  target: string
  label?: string | null
  experimental?: boolean
}

export interface DictionarySearchResponse {
  total: number
  items: Array<DictionaryEntry>
}

export interface DictionarySearchParams {
  query: string
  category: string
  language: string
  limit: number
  offset?: number
}

export function searchDictionary(
  params: DictionarySearchParams,
): Promise<DictionarySearchResponse> {
  return invoke<DictionarySearchResponse>('search_dictionary', { ...params })
}

export function getClinicalPhrases(
  lang: string,
): Promise<Array<ClinicalPhrase>> {
  return invoke<Array<ClinicalPhrase>>('get_clinical_phrases', { lang })
}
