export const FONT_SIZE_PREFERENCES = ['lg', 'xl', '2xl', '3xl'] as const

export type FontSizePreference = (typeof FONT_SIZE_PREFERENCES)[number]

const FONT_SIZE_SCALE: Record<FontSizePreference, string> = {
  lg: '100%',
  xl: '112.5%',
  '2xl': '125%',
  '3xl': '137.5%',
}

export function getFontSizePreference(): FontSizePreference {
  const value = localStorage.getItem('patient_font_size')
  return FONT_SIZE_PREFERENCES.includes(value as FontSizePreference)
    ? (value as FontSizePreference)
    : 'xl'
}

export function applyFontSizePreference(
  preference: FontSizePreference = getFontSizePreference(),
) {
  document.documentElement.dataset.fontSize = preference
  document.documentElement.style.setProperty(
    '--kuali-font-scale',
    FONT_SIZE_SCALE[preference],
  )
}
