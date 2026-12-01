import { invoke } from '@tauri-apps/api/core'

export function getOrCreateFingerprint(): Promise<string> {
  return invoke<string>('get_or_create_fingerprint_command')
}
