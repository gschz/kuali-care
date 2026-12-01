import { useEffect, useState } from 'react'
import { useNavigate } from '@tanstack/react-router'
import {
  Activity,
  Ear,
  FileClock,
  Languages,
  PlusCircle,
  Stethoscope,
} from 'lucide-react'
import { logError } from '~/lib/logger'
import { SectionHeading } from '~/components/SectionHeading'
import { StatusBadge } from '~/components/ui/status-badge'
import { useActiveLanguage } from '~/hooks/useActiveLanguage'
import { getClinicalPhrases } from '~/services/dictionary'
import type { ClinicalPhrase } from '~/services/dictionary'

// `ClinicalPhrase` en packages.rs serializado camelCase (D-R7).
// G-4: primeras 4–6 frases según espacio; 4 llena la fila del grid actual.
const QUICK_PHRASE_COUNT = 4

const actions = [
  {
    id: 'consultation',
    title: 'Nueva Consulta',
    icon: Ear,
    iconBg: 'bg-teal-500 text-white',
    desc: 'Traducción de texto en tiempo real para la consulta médico-paciente.',
  },
  {
    id: 'history',
    title: 'Historial local de consultas',
    icon: FileClock,
    iconBg: 'bg-teal-500 text-white',
    desc: 'Consulta el historial local de traducciones guardadas en este equipo.',
  },
  {
    id: 'glossary',
    title: 'Glosario',
    icon: Languages,
    iconBg: 'bg-teal-500 text-white',
    desc: 'Motor de búsqueda difusa sobre el corpus de la lengua activa.',
  },
]

export function Dashboard() {
  const navigate = useNavigate()
  // Lengua activa global (D-R3), misma lectura que Consultation/Glossary.
  const { activeLang } = useActiveLanguage({ context: 'dashboard' })
  const [phrases, setPhrases] = useState<Array<ClinicalPhrase>>([])

  // D-R7: frases rápidas desde el paquete clínico de la lengua activa;
  // vacío → la sección se oculta completa (sin spinner permanente).
  useEffect(() => {
    let active = true
    getClinicalPhrases(activeLang)
      .then((list) => {
        if (active) setPhrases(list.slice(0, QUICK_PHRASE_COUNT))
      })
      .catch((e) => logError('dashboard.clinical_phrases', e))
    return () => {
      active = false
    }
  }, [activeLang])

  return (
    <div className="min-h-screen p-8 bg-slate-50/50">
      <header className="flex justify-between items-center mb-10 max-w-7xl mx-auto">
        <div>
          <h1 className="text-4xl font-display font-bold text-slate-800">
            Kuali-Care
          </h1>
          <p className="text-slate-500 mt-1">
            Traductor Médico para Lenguas Indígenas
          </p>
        </div>
        <div>
          <StatusBadge tone="success" className="bg-white px-2 py-2">
            <span className="w-2 h-2 rounded-full bg-emerald-500 animate-pulse" />
            Servicio Local Activo
          </StatusBadge>
        </div>
      </header>

      <main className="max-w-7xl mx-auto p-8">
        <section className="mb-10">
          <SectionHeading icon={Activity} tone="teal">
            Acciones Clínicas
          </SectionHeading>
          <div className="grid grid-cols-1 md:grid-cols-3 gap-6">
            {actions.map((action) => {
              const Icon = action.icon
              return (
                <button
                  key={action.id}
                  onClick={() => navigate({ to: `/${action.id}` })}
                  className="group text-left overflow-hidden rounded-2xl bg-white border border-slate-100 p-6 hover-lift shadow-sm shadow-slate-100/50 transition-all cursor-pointer"
                >
                  <div
                    className={`w-12 h-12 rounded-xl flex items-center justify-center mb-5 ${action.iconBg}`}
                  >
                    <Icon size={22} />
                  </div>
                  <h3 className="text-lg font-bold text-slate-800 mb-2 group-hover:text-teal-600 transition-colors">
                    {action.title}
                  </h3>
                  <p className="text-slate-500 text-sm leading-relaxed">
                    {action.desc}
                  </p>
                </button>
              )
            })}
          </div>
        </section>

        {phrases.length > 0 && (
          <section>
            <SectionHeading icon={Stethoscope} tone="teal">
              Frases Rápidas
            </SectionHeading>
            <div className="grid grid-cols-2 md:grid-cols-4 gap-4">
              {phrases.map((phrase, index) => (
                <button
                  key={`${phrase.target}-${index}`}
                  type="button"
                  onClick={() =>
                    navigate({
                      to: `/glossary?query=${encodeURIComponent(phrase.target)}`,
                    })
                  }
                  className="bg-white p-5 rounded-2xl flex flex-col items-center justify-center gap-3 cursor-pointer border border-slate-100 shadow-sm shadow-slate-100/30 hover-lift text-center"
                >
                  <div className="w-12 h-12 rounded-full bg-slate-50 flex items-center justify-center text-slate-400 group-hover:text-teal-600 transition-colors">
                    <PlusCircle size={20} />
                  </div>
                  <div>
                    <span className="font-bold text-slate-800 text-sm block">
                      {phrase.label ?? phrase.variants[0]}
                    </span>
                    <span className="text-xs text-teal-600 font-semibold font-mono mt-0.5 block">
                      {phrase.target}
                    </span>
                  </div>
                </button>
              ))}
            </div>
          </section>
        )}
      </main>
    </div>
  )
}
