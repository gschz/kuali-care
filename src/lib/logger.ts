// Punto único de logging de diagnóstico del frontend. El `no-console` de
// ESLint solo se desactiva aquí; las vistas llaman a `logError` y el feedback
// al usuario vive en la UI, no en la consola.
export function logError(context: string, error: unknown): void {
  // eslint-disable-next-line no-console
  console.error(`[kuali] ${context}:`, error)
}
