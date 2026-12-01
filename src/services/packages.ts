import { invoke } from '@tauri-apps/api/core'
import type {
  CorpusResourceStatus,
  PackageHeaderDto,
} from '~/components/corpus/types'

export function getCorpusStatus(): Promise<Array<CorpusResourceStatus>> {
  return invoke<Array<CorpusResourceStatus>>('get_corpus_status')
}

export function peekCorpusPackage(path: string): Promise<PackageHeaderDto> {
  return invoke<PackageHeaderDto>('peek_corpus_package', { path })
}

export function importCorpusPackage(path: string): Promise<string> {
  return invoke<string>('import_corpus_package', { path })
}

export function removeCorpusPackage(
  kind: string,
  languageCode: string | null,
): Promise<void> {
  return invoke<void>('remove_corpus_package', {
    kind,
    lang: languageCode ?? undefined,
  })
}
