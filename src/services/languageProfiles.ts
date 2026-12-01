import hchProfile from '../../data/language-profiles/hch.json'

export interface AlphabetNote {
  symbol: string
  category: string
  note: string
}

export interface LanguageProfile {
  languageCode: string
  languageName: string
  variant: string | null
  orthography: {
    profileId: string
    description: string
    alphabet: Array<string>
    alphabetNotes: Array<AlphabetNote>
    shortVowels: Array<string>
    longVowels: Array<string>
    glottal: string
    morphemeBoundary: string
    policy: string
  }
}

const profiles: Record<string, LanguageProfile> = {
  hch: hchProfile,
}

export function getLanguageProfile(
  languageCode: string,
): LanguageProfile | null {
  return profiles[languageCode] ?? null
}
