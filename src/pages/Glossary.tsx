import { useEffect, useMemo, useRef, useState } from 'react'
import { Link, useLocation } from '@tanstack/react-router'
import { BookOpen, Info, Loader2, Search, Stethoscope } from 'lucide-react'
import { PageHeader } from '~/components/PageHeader'
import { Input } from '~/components/ui/input'
import { StatusBadge } from '~/components/ui/status-badge'
import { DICTIONARY_CATEGORIES } from '~/constants'
import { useActiveLanguage } from '~/hooks/useActiveLanguage'
import { getClinicalPhrases, searchDictionary } from '~/services/dictionary'
import type { ClinicalPhrase, DictionaryEntry } from '~/services/dictionary'

// Esquema real del backend (`search_dictionary`), concept-centric: el término
// de la lengua vive en `translations[activeLang]` y el español en
// `concept`/`translations.es`.
// (La interface anterior usaba huichol/clean_huichol/espanol, eliminados del
// backend en el refactor a adapters — dejaba los resultados en blanco.)
const PAGE_SIZE = 100

export function Glossary() {
  const location = useLocation()
  const searchParams = new URLSearchParams(location.search)
  const urlQuery = searchParams.get('query') ?? ''

  const [searchQuery, setSearchQuery] = useState(urlQuery)
  const [selectedCategory, setSelectedCategory] = useState('todos')
  const [selectedEntry, setSelectedEntry] = useState<DictionaryEntry | null>(
    null,
  )
  const [results, setResults] = useState<Array<DictionaryEntry>>([])
  const [totalCount, setTotalCount] = useState(0)
  const [isLoading, setIsLoading] = useState(false)
  const [errorMsg, setErrorMsg] = useState('')
  const [page, setPage] = useState(0)
  const skipNextFetch = useRef(false)
  const prevUrlQuery = useRef(urlQuery)

  // G-1: lengua activa global (D-R3), compartida con Consultation; esta vista
  // no tiene selector propio. La lengua activa siempre es la indígena: el
  // español es el pivote, no una lengua de búsqueda.
  const { activeLang, languages } = useActiveLanguage({ context: 'glossary' })
  const [phrases, setPhrases] = useState<Array<ClinicalPhrase>>([])

  // D-R7 (parcial de R-4): frases rápidas desde el paquete clínico de la
  // lengua activa; vacío → la sección se oculta completa.
  useEffect(() => {
    let active = true
    getClinicalPhrases(activeLang).then((list) => {
      if (active) setPhrases(list)
    })
    return () => {
      active = false
    }
  }, [activeLang])

  useEffect(() => {
    if (urlQuery !== prevUrlQuery.current) {
      prevUrlQuery.current = urlQuery
      setSearchQuery(urlQuery)
      setPage(0)
      setResults([])
      setSelectedEntry(null)
      setTotalCount(0)
      skipNextFetch.current = false
    }
  }, [urlQuery])

  useEffect(() => {
    if (skipNextFetch.current) {
      skipNextFetch.current = false
      return
    }

    let active = true
    setIsLoading(true)

    const performSearch = async () => {
      try {
        const data = await searchDictionary({
          query: searchQuery,
          category: selectedCategory,
          language: activeLang,
          limit: PAGE_SIZE,
          offset: page * PAGE_SIZE,
        })
        if (active) {
          setResults((prev) =>
            page === 0 ? data.items : [...prev, ...data.items],
          )
          setTotalCount(data.total)
          setErrorMsg('')
        }
      } catch (err) {
        if (active) {
          setErrorMsg('Error al conectar con el motor de búsqueda en Rust')
          setTotalCount(0)
        }
      } finally {
        if (active) {
          setIsLoading(false)
        }
      }
    }

    const delayDebounceFn = setTimeout(() => {
      performSearch()
    }, 150)

    return () => {
      active = false
      clearTimeout(delayDebounceFn)
    }
  }, [searchQuery, selectedCategory, page, activeLang])

  const handleSelectPhrase = async (term: string) => {
    try {
      setIsLoading(true)
      const data = await searchDictionary({
        query: term,
        category: 'todos',
        language: activeLang,
        limit: PAGE_SIZE,
        offset: 0,
      })
      const first = data.items[0]
      if (first) {
        setSelectedEntry(first)
        setResults(data.items)
        setTotalCount(data.total)
      } else {
        setSelectedEntry(null)
        setResults([])
        setTotalCount(0)
      }
      skipNextFetch.current = true
      setPage(0)
      setSelectedCategory('todos')
      setSearchQuery(term)
    } catch (err) {
      //
    } finally {
      setIsLoading(false)
    }
  }

  const categoryColor = (cat: string) => {
    const map: Record<string, string> = {
      dolor: 'bg-red-50 text-red-600 border-red-100',
      anatomia: 'bg-blue-50 text-blue-600 border-blue-100',
      sintomas: 'bg-amber-50 text-amber-600 border-amber-100',
      alimentos: 'bg-emerald-50 text-emerald-600 border-emerald-100',
      emociones: 'bg-purple-50 text-purple-600 border-purple-100',
    }
    return map[cat] ?? 'bg-slate-50 text-slate-500 border-slate-100'
  }

  // Frases clínicas del cartucho indexadas por su término en la lengua
  // activa: permite reconocer en los resultados las entradas sintetizadas
  // por search_dictionary (id negativo) y aplicar su display curado.
  const phraseByTarget = useMemo(
    () => new Map(phrases.map((p) => [p.target, p])),
    [phrases],
  )

  // El Glosario muestra el término en la lengua activa como título (crudo,
  // sin capitalizar); el label curado de la frase clínica solo se usa como
  // subtítulo/sección para las entradas sintéticas (id negativo, emitidas por
  // search_dictionary) cuyo target coincide con la frase.
  const clinicalSubtitleFor = (entry: DictionaryEntry) => {
    if (entry.id >= 0) return entry.concept
    const langValue = entry.translations[activeLang]
    const phrase =
      langValue !== undefined ? phraseByTarget.get(langValue) : undefined
    return phrase?.label ?? entry.concept
  }

  const selectedPhrase = selectedEntry
    ? phraseByTarget.get(selectedEntry.translations[activeLang] ?? '')
    : undefined
  const isSelectedExperimental =
    (selectedEntry?.id ?? 0) < 0 && selectedPhrase?.experimental === true

  const hasMoreResults = results.length < totalCount

  const activeLangName =
    languages.find((lang) => lang.code === activeLang)?.name ?? activeLang

  // G-1: sin datos de la lengua activa en este equipo → estado vacío honesto
  // en vez de tarjetas que solo repetirían el español.
  const activeLangHasData = results.some(
    (entry) => entry.translations[activeLang] !== undefined,
  )
  const showNoDataState = !isLoading && results.length > 0 && !activeLangHasData

  return (
    <div className="min-h-screen flex flex-col bg-slate-50/50">
      <PageHeader
        title={`Búsqueda en Lengua ${activeLangName}`}
        icon={BookOpen}
        backTo="/"
        subtitle={`Búsqueda difusa en el corpus ${activeLangName}–español`}
      />

      <main className="flex-1 p-8 max-w-7xl mx-auto w-full grid grid-cols-1 lg:grid-cols-3 gap-6">
        <div className="lg:col-span-2 flex flex-col gap-6">
          <div className="bg-white border border-slate-100 p-6 rounded-3xl shadow-sm shadow-slate-100/50">
            <div className="relative mb-6">
              <Search
                className="absolute left-4 top-3.5 text-slate-400"
                size={20}
              />
              <Input
                type="text"
                placeholder={`Buscar término en español o ${activeLangName}...`}
                value={searchQuery}
                onChange={(e) => {
                  setSearchQuery(e.target.value)
                  setPage(0)
                  setResults([])
                  setSelectedEntry(null)
                  setTotalCount(0)
                }}
                className="h-12 bg-slate-50/30 pl-12 pr-12 font-sans text-lg text-slate-800"
              />
              {isLoading && (
                <Loader2
                  className="absolute right-4 top-3.5 text-teal-500 animate-spin"
                  size={20}
                />
              )}
            </div>

            <div className="flex flex-wrap gap-2">
              {DICTIONARY_CATEGORIES.map((cat) => (
                <button
                  key={cat.id}
                  onClick={() => {
                    setSelectedCategory(cat.id)
                    setPage(0)
                    setResults([])
                    setSelectedEntry(null)
                    setTotalCount(0)
                  }}
                  className={`px-3 py-1.5 rounded-full text-xs font-semibold uppercase tracking-wider transition-all border ${
                    selectedCategory === cat.id
                      ? 'bg-teal-500 border-teal-500 text-white shadow-sm shadow-teal-500/10'
                      : 'bg-slate-50 border-slate-100 hover:bg-slate-100 text-slate-500'
                  }`}
                >
                  {cat.label}
                </button>
              ))}
            </div>
          </div>

          <div className="flex-1 overflow-y-auto max-h-[60vh] lg:max-h-[70vh] flex flex-col gap-3 pr-2">
            {errorMsg && (
              <div className="p-4 bg-red-50 border border-red-100 text-red-700 text-sm rounded-xl">
                {errorMsg}
              </div>
            )}

            {!showNoDataState && (
              <div className="text-sm font-semibold text-slate-500 px-1 mb-2">
                Coincidencias encontradas: {totalCount}
                {totalCount > 0 && (
                  <span className="text-xs text-slate-400 font-normal ml-2">
                    Mostrando {results.length}
                  </span>
                )}
              </div>
            )}

            {showNoDataState ? (
              <div className="text-center py-12 bg-white rounded-3xl border border-slate-100 shadow-sm shadow-slate-100/30">
                <p className="text-lg text-slate-400 italic">
                  Sin entradas para {activeLangName} en este equipo. Importa un
                  paquete de corpus desde la vista Corpus.
                </p>
                <Link
                  to="/corpus"
                  className="mt-4 inline-block px-4 py-2 rounded-xl bg-teal-500 text-white text-sm font-semibold hover:bg-teal-600 transition-all cursor-pointer"
                >
                  Ir a Corpus
                </Link>
              </div>
            ) : (
              results.map((entry) => (
                <div
                  key={entry.id}
                  onClick={() => setSelectedEntry(entry)}
                  className={`bg-white p-5 rounded-2xl border cursor-pointer hover-lift flex justify-between items-center transition-all ${
                    selectedEntry?.id === entry.id
                      ? 'border-teal-500 bg-teal-500/5 shadow-sm'
                      : 'border-slate-100 hover:border-teal-500/40'
                  }`}
                >
                  <div>
                    <h3 className="text-xl font-display font-bold text-slate-800">
                      {entry.translations[activeLang]}
                    </h3>
                    <p className="text-slate-500 mt-1 text-sm">
                      {clinicalSubtitleFor(entry)}
                    </p>
                  </div>
                  <div className="flex items-center gap-3">
                    <StatusBadge className={categoryColor(entry.categoria)}>
                      {entry.categoria}
                    </StatusBadge>
                  </div>
                </div>
              ))
            )}

            {!showNoDataState && !isLoading && results.length === 0 && (
              <div className="text-center py-12 bg-white rounded-3xl border border-slate-100 shadow-sm shadow-slate-100/30">
                <p className="text-lg text-slate-400 italic">
                  No se encontraron coincidencias. Prueba con otras palabras o
                  revisa tu ortografía (el motor de búsqueda tolera hasta 2
                  errores).
                </p>
              </div>
            )}

            {!showNoDataState && hasMoreResults && (
              <button
                onClick={() => setPage((prev) => prev + 1)}
                disabled={isLoading}
                className="mt-2 py-2.5 rounded-xl border border-slate-100 bg-white text-slate-600 font-semibold hover:bg-slate-50 transition-all disabled:opacity-60 cursor-pointer"
              >
                {isLoading ? 'Cargando...' : 'Cargar más'}
              </button>
            )}
          </div>
        </div>

        <div className="flex flex-col gap-6">
          {selectedEntry ? (
            <div className="bg-white rounded-3xl p-6 border border-teal-500 shadow-sm shadow-slate-100/50 relative overflow-hidden">
              <h3 className="text-xs font-bold uppercase tracking-wider text-teal-600 mb-2 flex items-center gap-2">
                <Info size={14} /> Detalle del Término
              </h3>
              <h1 className="text-3xl font-display font-bold text-slate-800 mb-4">
                {selectedEntry.translations[activeLang]}
              </h1>

              <div className="border-t border-slate-100 pt-4 flex flex-col gap-4">
                <div>
                  <h4 className="text-xs font-bold uppercase tracking-wider text-slate-400 mb-1">
                    Traducción al Español
                  </h4>
                  <p className="text-xl text-slate-700 leading-snug font-medium">
                    {clinicalSubtitleFor(selectedEntry)}
                  </p>
                </div>

                <div>
                  <h4 className="text-xs font-bold uppercase tracking-wider text-slate-400 mb-1">
                    Categoría
                  </h4>
                  <StatusBadge
                    className={categoryColor(selectedEntry.categoria)}
                  >
                    {selectedEntry.categoria}
                  </StatusBadge>
                </div>

                {isSelectedExperimental && (
                  <div className="relative p-3 bg-slate-50/50 rounded-2xl border border-slate-100 text-xs text-slate-500 leading-relaxed">
                    <strong>Composición experimental:</strong> salida generada
                    estadísticamente, pendiente de revisión lingüística. No
                    sustituye una traducción validada.
                  </div>
                )}

                {selectedEntry.id >= 0 && (
                  <div className="relative p-3 bg-slate-50/50 rounded-2xl border border-slate-100 text-xs text-slate-500 leading-relaxed">
                    <strong>Nota clínica:</strong> Este término proviene del
                    corpus de {activeLangName} cargado en este equipo. Las
                    variantes gramaticales pueden indicar pluralización u otros
                    modos aspectuales.
                  </div>
                )}
              </div>
            </div>
          ) : (
            <div className="bg-white rounded-3xl p-6 border border-slate-100 text-center py-12 shadow-sm shadow-slate-100/50">
              <BookOpen className="mx-auto text-slate-300 mb-4" size={48} />
              <p className="text-slate-400 italic text-sm">
                Selecciona una palabra de la lista para ver sus detalles
                gramaticales y clínicos.
              </p>
            </div>
          )}

          {phrases.length > 0 && (
            <div className="bg-white rounded-3xl p-6 shadow-sm shadow-slate-100/50 border border-slate-100">
              <h3 className="text-sm font-bold uppercase tracking-wider mb-4 flex items-center gap-2">
                <Stethoscope className="text-teal-600" size={16} /> Frases
                Médicas Rápidas
              </h3>
              <p className="text-xs text-slate-400 mb-4">
                Frases clínicas extraídas y validadas a partir del vocabulario
                del corpus {activeLangName}:
              </p>

              <div className="flex flex-col gap-3">
                {phrases.map((phrase, index) => (
                  <button
                    key={`${phrase.target}-${index}`}
                    onClick={() => handleSelectPhrase(phrase.target)}
                    onKeyDown={(e) => {
                      if (e.key === 'Enter' || e.key === ' ') {
                        e.preventDefault()
                        handleSelectPhrase(phrase.target)
                      }
                    }}
                    className="p-3 rounded-xl bg-slate-50 hover:bg-teal-50 cursor-pointer border border-transparent hover:border-teal-500/10 transition-all text-left"
                  >
                    <h4 className="font-semibold text-slate-700 text-sm">
                      {phrase.label ?? phrase.variants[0]}
                    </h4>
                    <div className="flex justify-between items-center mt-1.5">
                      <span className="font-mono font-bold text-teal-600 text-sm">
                        {phrase.target}
                      </span>
                    </div>
                  </button>
                ))}
              </div>
            </div>
          )}
        </div>
      </main>
    </div>
  )
}
