export type TranslationConfidence =
  'complete' | 'partial' | 'low_confidence' | 'error'

export interface LanguageDirection {
  from: string
  to: string
}

export interface LanguageMeta {
  code: string
  name: string
  directions: Array<LanguageDirection>
  // true = adaptador demo-passthrough, no motor real de traducción (A3).
  // Requerido: el backend (`LanguageMeta` en adapters/mod.rs) siempre lo envía.
  demo: boolean
}

export interface NewConsultationRecord {
  source_lang: string
  target_lang: string
  direction: string
  source_text: string
  translated_text: string
  confidence: TranslationConfidence | string
}

export interface ConsultationRecord extends NewConsultationRecord {
  id: string
  created_at: number
}

export interface ListConsultationResponse {
  total: number
  items: Array<ConsultationRecord>
}

export interface ClearHistoryResponse {
  deleted: number
}
