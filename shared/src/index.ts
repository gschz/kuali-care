import { z } from 'zod'

export const LanguageDirectionSchema = z.object({
  from: z.string(),
  to: z.string(),
})

export const LanguageMetaSchema = z.object({
  code: z.string(),
  name: z.string(),
  directions: z.array(LanguageDirectionSchema),
})

export const TranslationStatusSchema = z.enum([
  'PENDING',
  'UNDER_REVIEW',
  'APPROVED',
  'REJECTED',
])

export const ContributionStatusSchema = z.enum([
  'PENDING',
  'UNDER_REVIEW',
  'APPROVED',
  'REJECTED',
])

export const TranslationSchema = z.object({
  id: z.string(),
  conceptId: z.string(),
  languageCode: z.string(),
  text: z.string(),
  variant: z.string().optional(),
  notes: z.string().optional(),
  source: z.string(),
  status: TranslationStatusSchema,
  createdAt: z.string().datetime(),
})

export const ConceptSchema = z.object({
  id: z.string(),
  spanishText: z.string(),
  category: z.string(),
  subcategory: z.string().optional(),
  description: z.string().optional(),
  criticality: z.number().default(0),
})

export const CorpusSyncResponseSchema = z.object({
  since: z.string().datetime(),
  languages: z.array(LanguageMetaSchema),
  translations: z.array(TranslationSchema),
  concepts: z.array(ConceptSchema),
})

export const ContributionCreateSchema = z.object({
  conceptId: z.string().optional(),
  proposedSpanishText: z.string().optional(),
  category: z.string().optional(),
  languageCode: z.string(),
  contributorId: z.string().optional(),
  text: z.string().min(1),
  variant: z.string().optional(),
  notes: z.string().optional(),
  source: z.string().optional(),
})

export type LanguageDirection = z.infer<typeof LanguageDirectionSchema>
export type LanguageMeta = z.infer<typeof LanguageMetaSchema>
export type Translation = z.infer<typeof TranslationSchema>
export type Concept = z.infer<typeof ConceptSchema>
export type CorpusSyncResponse = z.infer<typeof CorpusSyncResponseSchema>
export type ContributionCreate = z.infer<typeof ContributionCreateSchema>
