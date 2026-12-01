import { render, screen } from '@testing-library/react'
import { beforeEach, describe, expect, it } from 'vitest'
import { Glossary } from '~/pages/Glossary'
import { setInvokeResponses } from './mocks/tauri'

const LANGUAGES = [
  { code: 'hch', name: 'Wixárika', directions: [], demo: false },
  { code: 'nay', name: 'Nayeeri', directions: [], demo: true },
]

// Entrada del esquema real del backend: concept-centric, la lengua vive en
// translations[activeLang].
const ENTRY_WITH_NAY = {
  id: 1,
  concept: 'dolor de cabeza',
  translations: { es: 'dolor de cabeza', nay: 'k+íiyari' },
  categoria: 'dolor',
  notas: '',
}

// Entrada SIN traducción nay (como las de un paquete que solo cubre español):
// dispara el estado "sin datos para la lengua" (G-1).
const ENTRY_WITHOUT_NAY = {
  id: 2,
  concept: 'casa',
  translations: { es: 'casa' },
  categoria: 'anatomia',
  notas: '',
}

describe('Glossary con lengua activa nay', () => {
  beforeEach(() => {
    localStorage.setItem('kuali_active_lang', 'nay')
    setInvokeResponses({
      list_languages: LANGUAGES,
      get_clinical_phrases: [],
    })
  })

  it('sin datos de Nayeeri muestra el estado vacío que nombra la lengua y enlaza a Corpus', async () => {
    setInvokeResponses({
      list_languages: LANGUAGES,
      get_clinical_phrases: [],
      search_dictionary: {
        total: 1,
        items: [ENTRY_WITHOUT_NAY],
      },
    })
    render(<Glossary />)

    expect(
      await screen.findByText(/Sin entradas para Nayeeri/),
    ).toBeInTheDocument()
    expect(
      screen.getByRole('link', { name: 'Ir a Corpus' }),
    ).toBeInTheDocument()
  })

  it('título dinámico "Búsqueda en Lengua Nayeeri" y tarjeta con la traducción nay', async () => {
    setInvokeResponses({
      list_languages: LANGUAGES,
      get_clinical_phrases: [],
      search_dictionary: {
        total: 1,
        items: [ENTRY_WITH_NAY],
      },
    })
    render(<Glossary />)

    expect(
      await screen.findByText('Búsqueda en Lengua Nayeeri'),
    ).toBeInTheDocument()
    // La tarjeta muestra translations['nay'] como encabezado.
    expect(await screen.findByText('k+íiyari')).toBeInTheDocument()
    expect(screen.getByText('dolor de cabeza')).toBeInTheDocument()
  })

  it('búsqueda sin resultados muestra el estado genérico (sin nombrar lengua)', async () => {
    setInvokeResponses({
      list_languages: LANGUAGES,
      get_clinical_phrases: [],
      search_dictionary: { total: 0, items: [] },
    })
    render(<Glossary />)

    expect(
      await screen.findByText(/No se encontraron coincidencias/),
    ).toBeInTheDocument()
    expect(screen.queryByText(/Sin entradas para/)).not.toBeInTheDocument()
  })
})
