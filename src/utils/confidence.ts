import type { TranslationConfidence } from '../types/consultation'

export function resolveConfidence(
  input: string,
  output: string,
): TranslationConfidence {
  const normInput = input.trim().toLowerCase()
  const normOutput = output.trim().toLowerCase()

  if (!normOutput) return 'low_confidence'
  if (normInput === normOutput) return 'low_confidence'
  if (
    normOutput.includes('[simulado') ||
    normOutput.includes('modelo ausente')
  ) {
    return 'low_confidence'
  }
  return 'complete'
}
