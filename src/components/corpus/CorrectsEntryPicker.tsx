import { useEffect, useRef, useState } from 'react'
import { Input } from '~/components/ui/input'
import { logError } from '~/lib/logger'
import { searchDictionary } from '~/services/dictionary'
import type { DictionaryEntry } from '~/services/dictionary'

const PICKER_SEARCH_DEBOUNCE_MS = 250
const PICKER_MIN_QUERY = 2
const PICKER_LIMIT = 6

interface CorrectsEntryPickerProps {
  value: string
  onChange: (value: string) => void
  languageCode: string
}

export function CorrectsEntryPicker({
  value,
  onChange,
  languageCode,
}: CorrectsEntryPickerProps) {
  const [options, setOptions] = useState<Array<DictionaryEntry>>([])
  const [searchedQuery, setSearchedQuery] = useState('')
  const [isOpen, setIsOpen] = useState(false)
  const [highlight, setHighlight] = useState(0)
  const rootRef = useRef<HTMLDivElement>(null)

  const query = value.trim()
  const showList = isOpen && options.length > 0
  const showHint =
    isOpen &&
    query.length >= PICKER_MIN_QUERY &&
    searchedQuery === query &&
    options.length === 0

  useEffect(() => {
    if (!isOpen || query.length < PICKER_MIN_QUERY) {
      setOptions([])
      setSearchedQuery('')
      return
    }

    let active = true
    const timer = setTimeout(() => {
      searchDictionary({
        query,
        category: 'todos',
        language: languageCode,
        limit: PICKER_LIMIT,
      })
        .then((data) => {
          if (!active) return
          setOptions(data.items)
          setSearchedQuery(query)
          setHighlight(0)
        })
        .catch((error) => logError('corpus.contributions.picker', error))
    }, PICKER_SEARCH_DEBOUNCE_MS)

    return () => {
      active = false
      clearTimeout(timer)
    }
  }, [query, isOpen, languageCode])

  useEffect(() => {
    if (!isOpen) return

    function onPointerDown(event: MouseEvent) {
      if (!rootRef.current?.contains(event.target as Node)) setIsOpen(false)
    }

    document.addEventListener('mousedown', onPointerDown)
    return () => document.removeEventListener('mousedown', onPointerDown)
  }, [isOpen])

  function select(entry: DictionaryEntry) {
    onChange(entry.concept)
    setIsOpen(false)
    setOptions([])
    setSearchedQuery('')
  }

  return (
    <div ref={rootRef} className="relative">
      <Input
        id="contribution-corrects-entry"
        value={value}
        onChange={(event) => {
          onChange(event.target.value)
          setIsOpen(true)
        }}
        onFocus={() => setIsOpen(true)}
        onKeyDown={(event) => {
          if (event.key === 'Escape') {
            if (showList || showHint) event.preventDefault()
            setIsOpen(false)
            return
          }
          if (!showList) return
          if (event.key === 'ArrowDown') {
            event.preventDefault()
            setHighlight((index) => Math.min(index + 1, options.length - 1))
          } else if (event.key === 'ArrowUp') {
            event.preventDefault()
            setHighlight((index) => Math.max(index - 1, 0))
          } else if (event.key === 'Enter') {
            const selected = options[highlight]
            if (selected) {
              event.preventDefault()
              select(selected)
            }
          }
        }}
        aria-expanded={showList || showHint}
        aria-controls={
          showList || showHint ? 'contribution-corrects-entry-list' : undefined
        }
        aria-autocomplete="list"
        aria-activedescendant={
          showList ? `contribution-corrects-entry-opt-${highlight}` : undefined
        }
        placeholder="Entrada del paquete o base que corrije"
      />
      {showList && (
        <ul
          id="contribution-corrects-entry-list"
          role="listbox"
          aria-label="Entradas que puede corregir"
          className="absolute z-20 mt-1 max-h-60 w-full overflow-y-auto rounded-xl border border-slate-100 bg-white py-1 font-normal normal-case shadow-md shadow-slate-100/50"
        >
          {options.map((entry, index) => (
            <li
              key={entry.id}
              id={`contribution-corrects-entry-opt-${index}`}
              role="option"
              aria-selected={index === highlight}
              className={`flex cursor-pointer items-center justify-between gap-3 px-3 py-2 text-sm ${
                index === highlight
                  ? 'bg-teal-50 text-teal-700'
                  : 'text-slate-700'
              }`}
              onMouseEnter={() => setHighlight(index)}
              onClick={() => select(entry)}
            >
              <span className="font-medium">{entry.concept}</span>
              <span className="text-xs text-slate-400">
                {entry.translations[languageCode] ?? ''}
              </span>
            </li>
          ))}
        </ul>
      )}
      {showHint && (
        <div
          id="contribution-corrects-entry-list"
          role="status"
          className="absolute z-20 mt-1 w-full rounded-xl border border-slate-100 bg-white px-3 py-2 text-xs font-normal normal-case text-slate-400 shadow-md shadow-slate-100/50"
        >
          Sin coincidencias — puedes describir la entrada libremente.
        </div>
      )}
    </div>
  )
}
