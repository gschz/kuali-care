import { useEffect, useState } from 'react'
import { logError } from '~/lib/logger'
import { listLanguages } from '~/services/translation'
import type { LanguageMeta } from '~/types/consultation'

export function useLanguages(context: string) {
  const [languages, setLanguages] = useState<Array<LanguageMeta>>([])
  const [isLoading, setIsLoading] = useState(true)
  const [error, setError] = useState('')

  useEffect(() => {
    let active = true
    setIsLoading(true)
    setError('')

    listLanguages()
      .then((result) => {
        if (active) setLanguages(result)
      })
      .catch((reason) => {
        logError(`${context}.list_languages`, reason)
        if (active) setError('No se pudo cargar la lista de lenguas.')
      })
      .finally(() => {
        if (active) setIsLoading(false)
      })

    return () => {
      active = false
    }
  }, [context])

  return { languages, isLoading, error }
}
