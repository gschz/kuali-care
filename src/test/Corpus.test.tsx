import { render, screen, waitFor, within } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { beforeEach, describe, expect, it } from 'vitest'
import { Corpus } from '~/pages/Corpus'
import { mockInvoke, setInvokeResponses } from './mocks/tauri'

const LANGUAGES = [
  { code: 'hch', name: 'Wixárika', directions: [], demo: false },
  { code: 'nay', name: 'Nayeeri', directions: [], demo: true },
]

// nay con paquete activo y SIN base embebida → la acción de revertir es
// "quitar el paquete" (diálogo destructive, mensaje con un solo "Quitar").
const CORPUS_STATUS = [
  {
    kind: 'lexicon',
    languageCode: 'nay',
    languageName: 'Nayeeri',
    packageVersion: '1.0.0',
    createdAt: '2026-10-01T00:00:00Z',
    counts: { concepts: 10 },
    sources: [],
    origin: 'package',
    hasEmbedded: false,
  },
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
]

const CONTRIBUTIONS = [
  {
    id: 1,
    languageCode: 'nay',
    spanishText: 'dolor de cabeza',
    translatedText: 'k+íiyari',
    category: 'general',
    notes: '',
    correctsEntry: null,
    status: 'ACTIVE',
    fingerprint: null,
    createdAt: '2026-10-01T00:00:00Z',
  },
]

// E1/F1: la confirmación vive ahora en el diálogo propio de la app
// (ConfirmDialog) — mismos textos en español, sin título duplicado, y la
// acción solo se ejecuta al confirmar.
describe('Corpus — confirmación con diálogo propio (E1/F1)', () => {
  beforeEach(() => {
    setInvokeResponses({
      get_corpus_status: CORPUS_STATUS,
      list_languages: LANGUAGES,
      list_local_contributions: CONTRIBUTIONS,
      remove_corpus_package: '',
      remove_local_contribution: '',
    })
  })

  it('revertir/quitar paquete: botones en español, la acción aparece UNA sola vez y solo se ejecuta al confirmar', async () => {
    const user = userEvent.setup()
    render(<Corpus />)

    await user.click(
      await screen.findByRole('button', { name: 'Quitar paquete' }),
    )

    const dialog = await screen.findByRole('dialog')
    expect(((dialog.textContent ?? '').match(/Quitar/g) ?? []).length).toBe(1)
    expect(dialog).toHaveTextContent(
      'La lengua quedará sin corpus en este equipo.',
    )
    expect(
      within(dialog).getByRole('button', { name: 'Aceptar' }),
    ).toBeInTheDocument()
    expect(
      within(dialog).getByRole('button', { name: 'Cancelar' }),
    ).toBeInTheDocument()

    // Aún sin confirmar no se quitó nada.
    expect(mockInvoke).not.toHaveBeenCalledWith('remove_corpus_package', {
      kind: 'lexicon',
      lang: 'nay',
    })
    await user.click(within(dialog).getByRole('button', { name: 'Aceptar' }))
    await waitFor(() =>
      expect(mockInvoke).toHaveBeenCalledWith('remove_corpus_package', {
        kind: 'lexicon',
        lang: 'nay',
      }),
    )
    expect(screen.queryByRole('dialog')).not.toBeInTheDocument()
  })

  it('eliminar contribución: botones en español, un solo "Eliminar" y la acción solo se ejecuta al confirmar', async () => {
    const user = userEvent.setup()
    render(<Corpus />)

    await user.click(await screen.findByRole('button', { name: 'Eliminar' }))

    const dialog = await screen.findByRole('dialog')
    expect(((dialog.textContent ?? '').match(/Eliminar/g) ?? []).length).toBe(1)
    expect(dialog).toHaveTextContent('no se puede deshacer')
    expect(
      within(dialog).getByRole('button', { name: 'Aceptar' }),
    ).toBeInTheDocument()
    expect(
      within(dialog).getByRole('button', { name: 'Cancelar' }),
    ).toBeInTheDocument()

    // Aún sin confirmar no se eliminó nada.
    expect(mockInvoke).not.toHaveBeenCalledWith('remove_local_contribution', {
      id: 1,
    })
    await user.click(within(dialog).getByRole('button', { name: 'Aceptar' }))
    await waitFor(() =>
      expect(mockInvoke).toHaveBeenCalledWith('remove_local_contribution', {
        id: 1,
      }),
    )
    expect(screen.queryByRole('dialog')).not.toBeInTheDocument()
  })
})

// G4: la card Reglas del español adopta la fila Global de Configuración
// (chip "Global" + hint + estado del recurso), no el formato de las cards
// por lengua.
describe('Corpus — card global es-rules (G4)', () => {
  beforeEach(() => {
    setInvokeResponses({
      get_corpus_status: [
        ...CORPUS_STATUS,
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
      ],
      list_languages: LANGUAGES,
      list_local_contributions: CONTRIBUTIONS,
    })
  })

  it('muestra chip Global, hint de recurso sin lengua y estado del recurso', async () => {
    render(<Corpus />)

    const card = (
      await screen.findByText(
        'Recurso sin lengua — se aplica a todas las lenguas.',
      )
    ).closest('section')
    expect(card).not.toBeNull()
    expect(within(card as HTMLElement).getByText('Global')).toBeInTheDocument()
    expect(
      within(card as HTMLElement).getByText('Base embebida'),
    ).toBeInTheDocument()
    expect(
      within(card as HTMLElement).getByText('Reglas del español'),
    ).toBeInTheDocument()
  })
})

describe('Corpus — advertencia de revisión clínica', () => {
  it('hace visible que las equivalencias clínicas requieren revisión nativa', async () => {
    setInvokeResponses({
      get_corpus_status: [
        ...CORPUS_STATUS,
        {
          kind: 'clinical',
          languageCode: 'hch',
          languageName: 'Wixárika',
          packageVersion: '1.3.0',
          createdAt: '2026-11-02T00:00:00Z',
          counts: { phrases: 81 },
          sources: ['revisión nativa pendiente'],
          origin: 'package',
          hasEmbedded: true,
        },
      ],
      list_languages: LANGUAGES,
      list_local_contributions: CONTRIBUTIONS,
    })

    render(<Corpus />)

    expect(
      await screen.findByText(
        /equivalencias wixárika–español aún requieren revisión nativa/,
      ),
    ).toBeInTheDocument()
  })
})

// H2: autocomplete de "Corrige la entrada". Timers REALES + polling de
// findBy (vi.useFakeTimers cuelga userEvent/act en este entorno): el debounce
// real del picker (250 ms) entra holgado en el timeout de waitFor (1 s).
describe('Corpus — picker de "Corrige la entrada" (H2)', () => {
  const SEARCH_FIXTURE = {
    total: 1,
    items: [
      {
        id: 7,
        concept: 'dolor de cabeza',
        translations: { hch: 'k+íiyari' },
        categoria: 'dolor',
        notas: '',
      },
    ],
  }

  function setupPicker(searchResponse: unknown) {
    setInvokeResponses({
      get_corpus_status: CORPUS_STATUS,
      list_languages: LANGUAGES,
      list_local_contributions: CONTRIBUTIONS,
      search_dictionary: searchResponse,
    })
    render(<Corpus />)
  }

  it('escribe, muestra coincidencias de la lengua activa y al seleccionar llena el campo con el término en español', async () => {
    setupPicker(SEARCH_FIXTURE)
    const user = userEvent.setup()

    await user.click(await screen.findByRole('button', { name: 'Añadir' }))
    const input = screen.getByLabelText('Corrige la entrada (opcional)')
    await user.type(input, 'dolor')

    const option = await screen.findByRole('option', {
      name: /dolor de cabeza/,
    })
    // Busca en la lengua activa (baseline D-R3: wix) con límite 6.
    expect(mockInvoke).toHaveBeenCalledWith('search_dictionary', {
      query: 'dolor',
      category: 'todos',
      language: 'hch',
      limit: 6,
    })
    // La opción muestra concepto (es) + traducción en la lengua activa.
    expect(option).toHaveTextContent('k+íiyari')

    await user.click(option)
    expect(input).toHaveValue('dolor de cabeza')
    expect(screen.queryByRole('listbox')).not.toBeInTheDocument()
  })

  it('sin coincidencias muestra el hint y conserva el texto libre tipeado', async () => {
    setupPicker({ total: 0, items: [] })
    const user = userEvent.setup()

    await user.click(await screen.findByRole('button', { name: 'Añadir' }))
    const input = screen.getByLabelText('Corrige la entrada (opcional)')
    await user.type(input, 'zorp')

    expect(
      await screen.findByText(
        'Sin coincidencias — puedes describir la entrada libremente.',
      ),
    ).toBeInTheDocument()
    // El texto tipeado se conserva: sigue siendo texto libre válido.
    expect(input).toHaveValue('zorp')
  })

  it('Escape cierra la lista de coincidencias', async () => {
    setupPicker(SEARCH_FIXTURE)
    const user = userEvent.setup()

    await user.click(await screen.findByRole('button', { name: 'Añadir' }))
    const input = screen.getByLabelText('Corrige la entrada (opcional)')
    await user.type(input, 'dolor')
    expect(await screen.findByRole('listbox')).toBeInTheDocument()

    await user.type(input, '{Escape}')
    expect(screen.queryByRole('listbox')).not.toBeInTheDocument()
    // Cerrar no borra lo escrito.
    expect(input).toHaveValue('dolor')
  })
})
