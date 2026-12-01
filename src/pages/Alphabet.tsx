import { Info, MousePointer2, Type } from 'lucide-react'
import { PageHeader } from '~/components/PageHeader'
import {
  Tooltip,
  TooltipContent,
  TooltipProvider,
  TooltipTrigger,
} from '~/components/ui/tooltip'
import { getLanguageProfile } from '~/services/languageProfiles'
import { useActiveLanguage } from '~/hooks/useActiveLanguage'

export function Alphabet() {
  const { activeLang, languages } = useActiveLanguage({
    context: 'alphabet',
  })
  const profile = getLanguageProfile(activeLang)
  const orthography = profile?.orthography
  const activeLanguageName =
    languages.find((language) => language.code === activeLang)?.name ??
    activeLang

  if (!profile || !orthography) {
    return (
      <div className="min-h-screen flex flex-col bg-slate-50/50">
        <PageHeader title="Alfabeto y escritura" icon={Type} backTo="/" />
        <main className="p-8 max-w-7xl mx-auto w-full">
          <div className="rounded-2xl border border-amber-100 bg-amber-50 p-5 text-sm text-amber-800">
            No hay un perfil ortográfico disponible para {activeLanguageName}.
          </div>
        </main>
      </div>
    )
  }

  const notesBySymbol = new Map(
    orthography.alphabetNotes.map((entry) => [entry.symbol, entry]),
  )

  return (
    <div className="min-h-screen flex flex-col bg-slate-50/50">
      <PageHeader
        title="Alfabeto y escritura"
        icon={Type}
        backTo="/"
        subtitle="Perfil ortográfico de la lengua seleccionada"
      />

      <main className="flex-1 p-8 max-w-7xl mx-auto w-full flex flex-col gap-6">
        <section className="bg-white border border-slate-100 rounded-2xl p-6 shadow-sm shadow-slate-100/50">
          <div className="flex flex-wrap items-start justify-between gap-4 mb-6">
            <div>
              <p className="text-xs uppercase tracking-wider font-bold text-teal-600 mb-2">
                Lengua seleccionada
              </p>
              <h1 className="text-2xl font-display font-bold text-slate-800">
                {profile.languageName}
              </h1>
              {/* <p className="text-sm text-slate-500 mt-1">
                Código: {profile.languageCode} · Perfil ortográfico operativo
              </p> */}
            </div>
            <div className="flex items-center gap-2 rounded-full bg-slate-50 px-3 py-2 text-xs text-slate-500">
              <MousePointer2 size={14} />
              Pasa el cursor o enfoca un símbolo
            </div>
          </div>

          <div className="border-t border-slate-100 pt-6">
            <h2 className="text-lg font-bold text-slate-700 mb-4">
              Sistema de escritura
            </h2>
            <TooltipProvider delay={150}>
              <div
                className="grid grid-cols-3 sm:grid-cols-5 md:grid-cols-6 lg:grid-cols-9 gap-3"
                aria-label={`Alfabeto ${profile.languageName}`}
              >
                {orthography.alphabet.map((symbol) => {
                  const entry = notesBySymbol.get(symbol)
                  return (
                    <Tooltip key={symbol}>
                      <TooltipTrigger
                        render={
                          <button
                            type="button"
                            aria-label={`${symbol}: ${entry?.note ?? 'Símbolo del alfabeto operativo'}`}
                            className="h-14 rounded-xl border border-slate-200 bg-white text-xl font-display font-semibold text-slate-700 shadow-sm shadow-slate-100/50 transition-all hover:-translate-y-0.5 hover:border-teal-300 hover:bg-teal-50 hover:text-teal-700 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-teal-500 cursor-help"
                          >
                            {symbol}
                          </button>
                        }
                      />
                      <TooltipContent className="max-w-64 text-left">
                        <span>
                          <strong>{entry?.category ?? 'Símbolo'}</strong>
                          <br />
                          {entry?.note ?? 'Símbolo del alfabeto operativo.'}
                        </span>
                      </TooltipContent>
                    </Tooltip>
                  )
                })}
              </div>
            </TooltipProvider>
            <p className="mt-4 text-sm text-slate-500">
              Alfabeto canónico operativo: {orthography.alphabet.join(' ')}
            </p>
          </div>
        </section>

        <section className="grid grid-cols-1 md:grid-cols-2 gap-6">
          <div className="bg-white border border-slate-100 rounded-2xl p-6 shadow-sm shadow-slate-100/50">
            <h2 className="text-lg font-bold text-slate-700 mb-4">
              Convenciones
            </h2>
            <dl className="space-y-4 text-sm">
              <div>
                <dt className="font-semibold text-slate-700">Vocales cortas</dt>
                <dd className="font-mono text-teal-700 mt-1">
                  {orthography.shortVowels.join(' · ')}
                </dd>
              </div>
              <div>
                <dt className="font-semibold text-slate-700">Vocales largas</dt>
                <dd className="font-mono text-teal-700 mt-1">
                  {orthography.longVowels.join(' · ')}
                </dd>
              </div>
              <div>
                <dt className="font-semibold text-slate-700">
                  Frontera morfológica
                </dt>
                <dd className="font-mono text-teal-700 mt-1">
                  {orthography.morphemeBoundary}
                </dd>
              </div>
            </dl>
          </div>

          <div className="rounded-2xl border border-amber-100 bg-amber-50 p-6 text-amber-900">
            <h2 className="text-lg font-bold flex items-center gap-2 mb-3">
              <Info size={20} />
              Alcance del perfil
            </h2>
            <p className="text-sm leading-relaxed">
              {orthography.description} No asigna una variante regional y no
              sustituye la revisión de hablantes nativos.
            </p>
            <p className="text-sm leading-relaxed mt-3">{orthography.policy}</p>
          </div>
        </section>
      </main>
    </div>
  )
}
