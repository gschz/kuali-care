import { vi } from 'vitest'

// Doble función del mock de `invoke`: registrar llamadas y responder por
// comando según lo que cada test configure con `setInvokeResponses`.
export const mockInvoke = vi.fn()
export const mockConfirm = vi.fn()
export const mockOpen = vi.fn()
export const mockSave = vi.fn()
export const mockGetVersion = vi.fn()
export const mockPlatform = vi.fn()

// Configura las respuestas de `invoke` por comando. Un comando sin respuesta
// configurada rechaza (falla ruidoso: cada test declara todo lo que renderiza).
export function setInvokeResponses(responses: Record<string, unknown>): void {
  mockInvoke.mockImplementation((command: string) => {
    if (Object.prototype.hasOwnProperty.call(responses, command)) {
      return Promise.resolve(responses[command])
    }
    return Promise.reject(new Error(`invoke sin mock: ${command}`))
  })
}
