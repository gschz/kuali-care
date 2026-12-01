import { render, screen, waitFor, within } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { beforeEach, describe, expect, it } from 'vitest'
import { SettingsPage } from '~/pages/Settings'
import { setInvokeResponses } from './mocks/tauri'

// list_languages: hch con motor real, nay adaptador demo-passthrough (A3).
const LANGUAGES = [
  { code: 'hch', name: 'Wixárika', directions: [], demo: false },
  { code: 'nay', name: 'Nayeeri', directions: [], demo: true },
]

// get_corpus_status: hch léxico+clínico embebidos, es-rules global, nay y qaa
// con paquete léxico activo (qaa sin adaptador → fila informativa).
const CORPUS_STATUS = [
  {
    kind: 'lexicon',
    languageCode: 'hch',
    languageName: 'Wixárika',
    packageVersion: null,
    createdAt: null,
    counts: null,
    sources: [],
    origin: 'embedded',
    hasEmbedded: true,
  },
  {
    kind: 'clinical',
    languageCode: 'hch',
    languageName: 'Wixárika',
    packageVersion: null,
    createdAt: null,
    counts: null,
    sources: [],
    origin: 'embedded',
    hasEmbedded: true,
  },
  {
    kind: 'lexicon',
    languageCode: 'nay',
    languageName: 'Nayeeri',
    packageVersion: '1.0.0',
    createdAt: '2026-10-01T00:00:00Z',
    counts: { concepts: 10, translations: 12 },
    sources: [],
    origin: 'package',
    hasEmbedded: false,
  },
  {
    kind: 'lexicon',
    languageCode: 'qaa',
    languageName: 'Qaa',
    packageVersion: '0.1.0',
    createdAt: '2026-10-01T00:00:00Z',
    counts: { concepts: 3 },
    sources: [],
    origin: 'package',
    hasEmbedded: false,
  },
  {
    kind: 'es-rules',
    languageCode: null,
    languageName: null,
    packageVersion: null,
    createdAt: null,
    counts: null,
    sources: [],
    origin: 'embedded',
    hasEmbedded: true,
  },
]

// Las filas son <li>; el código de la lengua es la llave de búsqueda estable.
function rowOf(code: string): HTMLElement {
  const row = screen.getByText(code).closest('li')
  expect(row).not.toBeNull()
  return row as HTMLElement
}

async function renderSettings() {
  render(<SettingsPage />)
  // La primera lengua listada solo aparece cuando get_corpus_status resolvió.
  await screen.findByText('Wixárika')
}

describe('SettingsPage — Lenguas del sistema', () => {
  beforeEach(() => {
    setInvokeResponses({
      list_languages: LANGUAGES,
      get_corpus_status: CORPUS_STATUS,
    })
  })

  it('muestra una fila por lengua con su chip de capacidad', async () => {
    await renderSettings()

    expect(
      within(rowOf('hch')).getByText('Soporte completo'),
    ).toBeInTheDocument()
    expect(within(rowOf('nay')).getByText('Demo')).toBeInTheDocument()
  })

  it('marca hch como Activa por defecto', async () => {
    await renderSettings()

    expect(within(rowOf('hch')).getByText('Activa')).toBeInTheDocument()
  })

  it('migra el valor legado wix de localStorage a hch (§8.1)', async () => {
    localStorage.setItem('kuali_active_lang', 'wix')
    await renderSettings()

    await waitFor(() =>
      expect(localStorage.getItem('kuali_active_lang')).toBe('hch'),
    )
    expect(within(rowOf('hch')).getByText('Activa')).toBeInTheDocument()
  })

  it('activar nay mueve el badge Activa y escribe la lengua en localStorage', async () => {
    const user = userEvent.setup()
    await renderSettings()

    await user.click(
      within(rowOf('nay')).getByRole('button', {
        name: 'Activar lengua Nayeeri',
      }),
    )

    await waitFor(() => {
      expect(localStorage.getItem('kuali_active_lang')).toBe('nay')
    })
    expect(within(rowOf('nay')).getByText('Activa')).toBeInTheDocument()
    expect(within(rowOf('hch')).queryByText('Activa')).not.toBeInTheDocument()
    expect(
      within(rowOf('hch')).getByRole('button', {
        name: 'Activar lengua Wixárika',
      }),
    ).toBeInTheDocument()
  })

  it('F4: NO muestra la fila Global de es-rules (su estado vive en Corpus)', async () => {
    await renderSettings()

    expect(screen.queryByText('Global')).not.toBeInTheDocument()
    expect(screen.queryByText('global')).not.toBeInTheDocument()
    expect(
      screen.queryByText('Recurso sin lengua — no se activa.'),
    ).not.toBeInTheDocument()
  })

  it('F3: Activa y Activar comparten una caja de 4.5rem x 1.5rem', async () => {
    await renderSettings()

    expect(within(rowOf('hch')).getByText('Activa')).toHaveClass('h-6', 'w-18')
    const activar = within(rowOf('nay')).getByRole('button', {
      name: 'Activar lengua Nayeeri',
    })
    expect(activar).toHaveClass('h-6', 'w-18')
  })

  it('la lengua qaa con corpus sin motor muestra chip rojo y no es activable', async () => {
    await renderSettings()

    const row = rowOf('qaa')
    expect(within(row).getByText('Con corpus sin motor')).toBeInTheDocument()
    expect(within(row).queryByRole('button')).not.toBeInTheDocument()
  })
})

// G3: el tamaño de letra es un Select (no <select> nativo); el trigger
// muestra la etiqueta de la opción persistida.
describe('SettingsPage — Tamaño de letra (G3)', () => {
  beforeEach(() => {
    setInvokeResponses({
      list_languages: LANGUAGES,
      get_corpus_status: CORPUS_STATUS,
    })
  })

  it('el Select del tamaño muestra la opción guardada por defecto (xl)', async () => {
    await renderSettings()

    const trigger = screen.getByRole('combobox', { name: 'Tamaño de letra' })
    expect(trigger).toHaveTextContent('Muy Grande (Recomendado)')
  })

  it('muestra la etiqueta del tamaño persistido en localStorage', async () => {
    localStorage.setItem('patient_font_size', '3xl')
    await renderSettings()

    const trigger = screen.getByRole('combobox', { name: 'Tamaño de letra' })
    expect(trigger).toHaveTextContent('Giga (Para personas mayores)')
  })
})
