export interface Category {
  id: string
  label: string
}

export const DICTIONARY_CATEGORIES: Array<Category> = [
  { id: 'todos', label: 'Todos los términos' },
  { id: 'dolor', label: 'Dolor' },
  { id: 'sintomas', label: 'Síntomas' },
  { id: 'anatomia', label: 'Anatomía' },
  { id: 'alimentos', label: 'Alimentos / Dieta' },
  { id: 'salud', label: 'Salud General' },
  { id: 'emociones', label: 'Emociones' },
  { id: 'tiempo', label: 'Tiempo' },
  { id: 'general', label: 'General' },
]

export const CATEGORY_COLORS: Record<string, string> = {
  dolor: 'bg-red-50 text-red-600 border-red-100',
  anatomia: 'bg-blue-50 text-blue-600 border-blue-100',
  sintomas: 'bg-amber-50 text-amber-600 border-amber-100',
  alimentos: 'bg-emerald-50 text-emerald-600 border-emerald-100',
  emociones: 'bg-purple-50 text-purple-600 border-purple-100',
}
