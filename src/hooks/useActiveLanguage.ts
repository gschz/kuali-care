import { useEffect, useState } from 'react'
import { useLanguages } from '~/hooks/useLanguages'

const ACTIVE_LANGUAGE_KEY = 'kuali_active_lang'

/**
 * Código canónico de lengua (guía §8.1): `wix` es alias legado de LECTURA de
 * `hch`. Se migra al leer valores persistidos por versiones anteriores.
 */
const LEGACY_LANGUAGE_ALIASES: Record<string, string> = { wix: 'hch' }
const DEFAULT_LANGUAGE = 'hch'

export function canonicalLanguageCode(code: string): string {
  return LEGACY_LANGUAGE_ALIASES[code] ?? code
}

function readStoredLanguage(): string {
  const stored = localStorage.getItem(ACTIVE_LANGUAGE_KEY)
  if (!stored) return DEFAULT_LANGUAGE
  const canonical = canonicalLanguageCode(stored)
  if (canonical !== stored) {
    // Migración transparente del valor legado persistido.
    localStorage.setItem(ACTIVE_LANGUAGE_KEY, canonical)
  }
  return canonical
}

interface UseActiveLanguageOptions {
  context: string
}

export function useActiveLanguage({ context }: UseActiveLanguageOptions) {
  const [activeLang, setActiveLangState] = useState(readStoredLanguage)
  const { languages, isLoading } = useLanguages(context)

  useEffect(() => {
    if (
      languages.length === 0 ||
      languages.some((language) => language.code === activeLang)
    ) {
      return
    }

    setActiveLangState(
      languages.some((language) => language.code === DEFAULT_LANGUAGE)
        ? DEFAULT_LANGUAGE
        : (languages[0]?.code ?? DEFAULT_LANGUAGE),
    )
  }, [activeLang, languages])

  const setActiveLang = (code: string) => {
    const canonical = canonicalLanguageCode(code)
    localStorage.setItem(ACTIVE_LANGUAGE_KEY, canonical)
    setActiveLangState(canonical)
  }

  return { activeLang, setActiveLang, languages, isLoading }
}
