import '@testing-library/jest-dom/vitest'
import { cleanup } from '@testing-library/react'
import { afterEach, beforeEach, vi } from 'vitest'

// Mocks globales del IPC de Tauri. Patrón documentado de Vitest para mocks en
// setup: factory asíncrona con import dinámico (los mocks viven en
// ./mocks/tauri y ./mocks/router, evaluados antes del primer test).
vi.mock('@tauri-apps/api/core', async () => {
  const { mockInvoke } = await import('./mocks/tauri')
  return { invoke: mockInvoke }
})
vi.mock('@tauri-apps/plugin-dialog', async () => {
  const { mockConfirm, mockOpen, mockSave } = await import('./mocks/tauri')
  return { confirm: mockConfirm, open: mockOpen, save: mockSave }
})
vi.mock('@tauri-apps/api/app', async () => {
  const { mockGetVersion } = await import('./mocks/tauri')
  return { getVersion: mockGetVersion }
})
vi.mock('@tauri-apps/plugin-os', async () => {
  const { mockPlatform } = await import('./mocks/tauri')
  return { platform: mockPlatform }
})
vi.mock('@tanstack/react-router', async () => await import('./mocks/router'))

// Sin `globals: true`, RTL no registra su auto-cleanup: se hace aquí.
afterEach(() => {
  cleanup()
})

beforeEach(async () => {
  const {
    mockConfirm,
    mockGetVersion,
    mockInvoke,
    mockOpen,
    mockPlatform,
    mockSave,
  } = await import('./mocks/tauri')
  mockInvoke.mockReset()
  mockOpen.mockReset()
  mockSave.mockReset()
  mockGetVersion.mockReset()
  mockPlatform.mockReset()
  mockConfirm.mockReset()
  // Defaults sensatos: confirmar acepta, diálogos de archivo "cancelan".
  mockConfirm.mockImplementation(() => Promise.resolve(true))
  mockOpen.mockImplementation(() => Promise.resolve(null))
  mockSave.mockImplementation(() => Promise.resolve(null))
  mockGetVersion.mockImplementation(() => Promise.resolve('0.0.0-test'))
  mockPlatform.mockImplementation(() => 'linux')
  // Baseline D-R3: lengua activa hch salvo que el test indique otra cosa.
  localStorage.clear()
  localStorage.setItem('kuali_active_lang', 'hch')
})
