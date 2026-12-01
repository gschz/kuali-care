import { render, screen, waitFor } from '@testing-library/react'
import { beforeEach, describe, expect, it } from 'vitest'
import { Dashboard } from '~/pages/Dashboard'
import { setInvokeResponses } from './mocks/tauri'

const LANGUAGES = [
  { code: 'hch', name: 'Wixárika', directions: [], demo: false },
  { code: 'nay', name: 'Nayeeri', directions: [], demo: true },
]

// 8 frases del paquete clínico hch; el dashboard muestra solo las primeras 4
// (QUICK_PHRASE_COUNT) con su `label` curado (D-R7).
const PHRASES = [
  { variants: ['que te duele'], target: 'ta+nee', label: '¿Qué te duele?' },
  { variants: ['desde cuando'], target: 'ka+puu', label: '¿Desde cuándo?' },
  { variants: ['tienes fiebre'], target: 'tu+tu', label: '¿Tienes fiebre?' },
  {
    variants: ['respira profundo'],
    target: 'pi+yau',
    label: 'Respira profundo',
  },
  { variants: ['donde te duele'], target: 'ka+ne', label: '¿Dónde te duele?' },
  { variants: ['cuanto tiempo'], target: 'ka+ime', label: '¿Cuánto tiempo?' },
  { variants: ['ven conmigo'], target: 'pu+avi', label: 'Ven conmigo' },
  { variants: ['abre la boca'], target: 'pu+tzi', label: 'Abre la boca' },
]

describe('Dashboard', () => {
  beforeEach(() => {
    setInvokeResponses({
      list_languages: LANGUAGES,
    })
  })

  it('muestra las primeras 4 frases rápidas con su label curado', async () => {
    setInvokeResponses({
      list_languages: LANGUAGES,
      get_clinical_phrases: PHRASES,
    })
    render(<Dashboard />)

    expect(await screen.findByText('¿Qué te duele?')).toBeInTheDocument()
    expect(screen.getByText('¿Desde cuándo?')).toBeInTheDocument()
    expect(screen.getByText('¿Tienes fiebre?')).toBeInTheDocument()
    expect(screen.getByText('Respira profundo')).toBeInTheDocument()
    // Las 4 restantes no caben en la fila del grid (QUICK_PHRASE_COUNT = 4).
    expect(screen.queryByText('¿Dónde te duele?')).not.toBeInTheDocument()
    expect(screen.queryByText('Abre la boca')).not.toBeInTheDocument()
  })

  it('el copy de acciones es honesto: sin "voz" ni "pacientes"', async () => {
    setInvokeResponses({
      list_languages: LANGUAGES,
      get_clinical_phrases: PHRASES,
    })
    render(<Dashboard />)

    await screen.findByText('Nueva Consulta')
    expect(screen.getByText('Historial local de consultas')).toBeInTheDocument()
    expect(screen.getByText('Glosario')).toBeInTheDocument()
    expect(screen.queryByText(/voz/i)).not.toBeInTheDocument()
    expect(screen.queryByText(/pacientes/i)).not.toBeInTheDocument()
  })

  it('con nay sin frases clínicas la sección de Frases Rápidas no se renderiza', async () => {
    localStorage.setItem('kuali_active_lang', 'nay')
    setInvokeResponses({
      list_languages: LANGUAGES,
      get_clinical_phrases: [],
    })
    render(<Dashboard />)

    await screen.findByText('Nueva Consulta')
    await waitFor(() => {
      expect(screen.queryByText(/Frases Rápidas/)).not.toBeInTheDocument()
    })
  })
})
