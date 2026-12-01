export type CorpusKind = 'lexicon' | 'clinical' | 'es-rules'

export interface CorpusResourceStatus {
  kind: CorpusKind
  languageCode: string | null
  languageName: string | null
  packageVersion: string | null
  createdAt: string | null
  counts: Record<string, number> | null
  sources: Array<string>
  origin: 'package' | 'embedded'
  hasEmbedded: boolean
}

export interface PackageHeaderDto {
  kind: CorpusKind
  packageVersion: string
  languageCode: string | null
  counts: Record<string, number>
}

export interface LanguageGroup {
  code: string
  name: string
  resources: Array<CorpusResourceStatus>
}
