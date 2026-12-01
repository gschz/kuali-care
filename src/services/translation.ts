import { invoke } from '@tauri-apps/api/core'
import type { LanguageMeta } from '~/types/consultation'

export function listLanguages(): Promise<Array<LanguageMeta>> {
  return invoke<Array<LanguageMeta>>('list_languages')
}

export interface TranslationParams {
  text: string
  sourceLang: string
  targetLang: string
}

export function translateText({
  text,
  sourceLang,
  targetLang,
}: TranslationParams): Promise<string> {
  return invoke<string>('translate_text', {
    text,
    source_lang: sourceLang,
    target_lang: targetLang,
  })
}
