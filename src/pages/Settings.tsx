import { useEffect, useState } from 'react'
import { getVersion } from '@tauri-apps/api/app'
import { invoke } from '@tauri-apps/api/core'
import { platform } from '@tauri-apps/plugin-os'
import {
  AlertTriangle,
  BookOpen,
  Info,
  Loader2,
  Settings,
  Sliders,
} from 'lucide-react'
import { PageHeader } from '~/components/PageHeader'
import { Panel } from '~/components/Panel'
import { Badge } from '~/components/ui/badge'
import { StatusBadge } from '~/components/ui/status-badge'
import { Button } from '~/components/ui/button'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '~/components/ui/select'
import { applyFontSizePreference, getFontSizePreference } from '~/lib/font-size'
import { logError } from '~/lib/logger'
import { useActiveLanguage } from '~/hooks/useActiveLanguage'

// Estado de un recurso de corpus (`CorpusResourceStatus` en packages.rs, serializado camelCase).
type CorpusKind = 'lexicon' | 'clinical' | 'es-rules'

interface CorpusResourceStatus {
  kind: CorpusKind
  languageCode: string | null
  languageName: string | null
  packageVersion: string | null
  createdAt: string | null
  counts: Record<string, number> | null
  sources: Array<string>
  origin: 'package' | 'embedded'
  hasEmbedded: boolean
}

const RESOURCE_LABELS: Record<CorpusKind, string> = {
  lexicon: 'Léxico',
  clinical: 'Contexto clínico',
  'es-rules': 'Reglas del español',
}

// Conteos clave por recurso (los paquetes pueden declarar más métricas).
// Mapeo completo compartido con Corpus.tsx (D-R9: sin claves en inglés).
const COUNT_LABELS: Record<string, string> = {
  concepts: 'Conceptos',
  translations: 'Traducciones',
  phrases: 'Frases clínicas',
  stopWords: 'Palabras vacías',
  synonyms: 'Sinónimos',
  verbMap: 'Verbos clínicos',
  painTokens: 'Tokens de dolor',
  symptomVerbs: 'Verbos de síntoma',
  emotionVerbs: 'Verbos de emoción',
  durationIgnores: 'Ignorados de duración',
  frequencyTokens: 'Tokens de frecuencia',
}

const countLabel = (key: string) => COUNT_LABELS[key] ?? key

// Línea de estado de un recurso (etiqueta + origen + conteos) de cada fila
// de lengua.
function ResourceLine({ status }: { status: CorpusResourceStatus }) {
  return (
    <li className="flex flex-wrap items-center gap-2 text-xs text-slate-500">
      <span className="font-bold uppercase tracking-wider text-slate-500">
        {RESOURCE_LABELS[status.kind]}
      </span>
      {status.origin === 'package' ? (
        <StatusBadge tone="success">
          Paquete v{status.packageVersion}
        </StatusBadge>
      ) : (
        <StatusBadge>Base embebida</StatusBadge>
      )}
      {status.counts &&
        Object.entries(status.counts).map(([key, count]) => (
          <StatusBadge key={key}>
            {countLabel(key)}: {count}
          </StatusBadge>
        ))}
    </li>
  )
}

interface LanguageGroup {
  code: string
  name: string
  resources: Array<CorpusResourceStatus>
}

// Fila unificada de "Lenguas del sistema": capacidad del motor + estado de
// corpus + activación en una sola fila (batch C: el selector vive aquí).
interface LanguageRow {
  code: string
  name: string
  /** Nivel de soporte del motor; `undefined` = lengua sin adaptador (solo corpus). */
  demo: boolean | undefined
  /** Solo las lenguas con adaptador compilado son seleccionables como activa. */
  selectable: boolean
  group: LanguageGroup | null
}

// Agrupa el estado por lengua (el recurso global es-rules no pertenece a una lengua).
function groupByLanguage(
  statuses: Array<CorpusResourceStatus>,
): Array<LanguageGroup> {
  const groups = new Map<string, LanguageGroup>()
  for (const status of statuses) {
    if (status.kind === 'es-rules') continue
    const code = status.languageCode ?? '?'
    const group = groups.get(code) ?? {
      code,
      name: status.languageName ?? code,
      resources: [],
    }
    group.name = status.languageName ?? group.name
    group.resources.push(status)
    groups.set(code, group)
  }
  return [...groups.values()]
}

// / // Dato del card "Corpus base": conteo real del léxico wix (paquete activo);
// / // la base embebida no declara conteos (D-R1).
// / function corpusBaseLabel(statuses: Array<CorpusResourceStatus>): string {
// /   const concepts = statuses.find(
// /     (s) => s.kind === 'lexicon' && s.languageCode === 'wix',
// /   )?.counts?.['concepts']
// /   return concepts === undefined
// /     ? 'Wixarika'
// /     : `${concepts.toLocaleString('es-MX')} conceptos`
// / }

function getPlatformLabel(): string {
  const labels: Record<string, string> = {
    linux: 'Linux',
    windows: 'Windows',
    macos: 'macOS',
  }

  return labels[platform()] ?? platform()
}

// G3: opciones de tamaño de letra (clave = la que Consultation lee de
// `patient_font_size`; label visible en el trigger vía `items` del Select).
const FONT_SIZES: Array<{ value: string; label: string }> = [
  { value: 'lg', label: 'Normal (Grande)' },
  { value: 'xl', label: 'Muy Grande (Recomendado)' },
  { value: '2xl', label: 'Extra Grande' },
  { value: '3xl', label: 'Giga (Para personas mayores)' },
]

export function SettingsPage() {
  const [patientFontSize, setPatientFontSize] = useState(() => {
    return getFontSizePreference()
  })
  const [autoSave, setAutoSave] = useState(() => {
    return localStorage.getItem('auto_save_consultations') !== 'false'
  })
  const [showConfidenceBadges, setShowConfidenceBadges] = useState(() => {
    return localStorage.getItem('show_confidence_badges') !== 'false'
  })
  const [saveSuccess, setSaveSuccess] = useState(false)
  const [statuses, setStatuses] = useState<Array<CorpusResourceStatus> | null>(
    null,
  )
  const [statusError, setStatusError] = useState('')
  const { activeLang, setActiveLang, languages } = useActiveLanguage({
    context: 'settings',
  })
  const [appVersion, setAppVersion] = useState<string | null>(null)

  useEffect(() => {
    localStorage.setItem('patient_font_size', patientFontSize)
    applyFontSizePreference(patientFontSize)
    localStorage.setItem('auto_save_consultations', String(autoSave))
    localStorage.setItem('show_confidence_badges', String(showConfidenceBadges))

    setSaveSuccess(true)
    const timer = setTimeout(() => setSaveSuccess(false), 2000)
    return () => clearTimeout(timer)
  }, [patientFontSize, autoSave, showConfidenceBadges])

  useEffect(() => {
    invoke<Array<CorpusResourceStatus>>('get_corpus_status')
      .then(setStatuses)
      .catch((err) => {
        logError('settings.get_corpus_status', err)
        setStatusError('No se pudo cargar el estado del corpus local.')
      })
  }, [])

  useEffect(() => {
    getVersion()
      .then(setAppVersion)
      .catch((err) => {
        logError('settings.get_version', err)
      })
  }, [])

  const groups = statuses ? groupByLanguage(statuses) : []
  // F4: el recurso global es-rules NO se lista en "Lenguas del sistema" (no
  // es una lengua); su estado vive en la vista Corpus.

  // Unión de lenguas (batch C): `list_languages` como base (orden del motor)
  // más las lenguas con corpus que el motor no soporta, al final. Una lengua
  // con corpus sin adaptador se muestra informativa, no seleccionable.
  const rows: Array<LanguageRow> = [
    ...languages.map((lang) => ({
      code: lang.code,
      name: lang.name,
      demo: lang.demo,
      selectable: true,
      group: groups.find((group) => group.code === lang.code) ?? null,
    })),
    ...groups
      .filter((group) => !languages.some((lang) => lang.code === group.code))
      .map((group) => ({
        code: group.code,
        name: group.name,
        demo: undefined,
        selectable: false,
        group,
      })),
  ]

  const handleActivateLanguage = (code: string) => {
    if (code === activeLang) return
    setActiveLang(code)
  }

  return (
    <div className="min-h-screen flex flex-col bg-slate-50/50">
      <PageHeader
        title="Configuración del Sistema"
        icon={Settings}
        backTo="/"
        subtitle="Gestión del motor clínico y estado de las lenguas del sistema."
        actions={
          saveSuccess ? (
            <span className="text-xs px-3 py-1.5 bg-emerald-50 text-emerald-700 border border-emerald-100 rounded-xl font-semibold transition-all">
              ✓ Guardado automático
            </span>
          ) : null
        }
      />

      <main className="flex-1 p-8 max-w-4xl mx-auto w-full flex flex-col gap-6">
        <Panel>
          <h3 className="font-bold text-slate-800 mb-4 flex items-center gap-2 text-base">
            <Sliders size={18} className="text-teal-500" /> Preferencias de la
            Interfaz
          </h3>

          <div className="flex flex-col gap-6">
            <div className="flex flex-col md:flex-row md:items-center justify-between gap-4">
              <div>
                <h4 className="font-semibold text-slate-700 text-sm">
                  Tamaño de letra
                </h4>
                <p className="text-xs text-slate-400 mt-0.5">
                  Controla la legibilidad del texto de traducción clínica en
                  pantalla para el paciente.
                </p>
              </div>
              <Select
                value={patientFontSize}
                onValueChange={(value) => {
                  if (value !== null) setPatientFontSize(value)
                }}
                items={FONT_SIZES}
              >
                <SelectTrigger
                  className="w-full md:w-56"
                  aria-label="Tamaño de letra"
                >
                  <SelectValue />
                </SelectTrigger>
                <SelectContent>
                  {FONT_SIZES.map((size) => (
                    <SelectItem key={size.value} value={size.value}>
                      {size.label}
                    </SelectItem>
                  ))}
                </SelectContent>
              </Select>
            </div>

            <div className="border-t border-slate-50 pt-4 flex items-center justify-between gap-4">
              <div>
                <h4 className="font-semibold text-slate-700 text-sm">
                  Auto-guardar consultas
                </h4>
                <p className="text-xs text-slate-400 mt-0.5">
                  Almacena automáticamente cada traducción válida en el
                  historial clínico local del equipo.
                </p>
              </div>
              <label className="relative inline-flex items-center cursor-pointer">
                <input
                  type="checkbox"
                  checked={autoSave}
                  onChange={(e) => setAutoSave(e.target.checked)}
                  className="sr-only peer"
                />
                <div className="w-11 h-6 bg-slate-200 peer-focus:outline-none rounded-full peer peer-checked:after:translate-x-full peer-checked:after:border-white after:content-[''] after:absolute after:top-0.5 after:left-0.5 after:bg-white after:border-slate-300 after:border after:rounded-full after:h-5 after:w-5 after:transition-all peer-checked:bg-teal-500" />
              </label>
            </div>

            <div className="border-t border-slate-50 pt-4 flex items-center justify-between gap-4">
              <div>
                <h4 className="font-semibold text-slate-700 text-sm">
                  Mostrar badges de confianza
                </h4>
                <p className="text-xs text-slate-400 mt-0.5">
                  Muestra etiquetas visuales de nivel de coincidencia en el
                  historial clínico (Completa, Parcial, Baja).
                </p>
              </div>
              <label className="relative inline-flex items-center cursor-pointer">
                <input
                  type="checkbox"
                  checked={showConfidenceBadges}
                  onChange={(e) => setShowConfidenceBadges(e.target.checked)}
                  className="sr-only peer"
                />
                <div className="w-11 h-6 bg-slate-200 peer-focus:outline-none rounded-full peer peer-checked:after:translate-x-full peer-checked:after:border-white after:content-[''] after:absolute after:top-0.5 after:left-0.5 after:bg-white after:border-slate-300 after:border after:rounded-full after:h-5 after:w-5 after:transition-all peer-checked:bg-teal-500" />
              </label>
            </div>
          </div>
        </Panel>

        <Panel>
          <h3 className="font-bold text-slate-800 mb-3 flex items-center gap-2 text-base">
            <BookOpen size={18} className="text-teal-500" /> Lenguas del sistema
          </h3>
          <p className="text-xs text-slate-400 mb-4 leading-relaxed">
            Activa la lengua de trabajo del equipo y revisa el estado de sus
            corpus. La lengua activa se usa en todo el sistema.
          </p>
          {statusError ? (
            <p className="text-xs text-red-600">{statusError}</p>
          ) : statuses === null ? (
            <div className="py-6 text-center">
              <Loader2
                className="mx-auto text-teal-500 animate-spin mb-2"
                size={20}
              />
              <p className="text-slate-500 text-sm">
                Cargando estado del corpus…
              </p>
            </div>
          ) : rows.length === 0 ? (
            <p className="py-2 text-sm text-slate-400 italic">
              Sin paquetes de corpus instalados — usando base embebida.
            </p>
          ) : (
            <ul className="flex flex-col gap-3">
              {rows.map((row) => (
                <li
                  key={row.code}
                  className="p-4 bg-slate-50/50 rounded-xl border border-slate-100"
                >
                  <div className="flex flex-wrap items-center gap-2">
                    <h4 className="text-sm font-bold text-slate-700">
                      {row.name}
                    </h4>
                    <StatusBadge>{row.code}</StatusBadge>
                    {row.demo === undefined ? (
                      <StatusBadge tone="error">
                        <AlertTriangle size={11} /> Con corpus sin motor
                      </StatusBadge>
                    ) : row.demo ? (
                      <StatusBadge tone="warning">Demo</StatusBadge>
                    ) : (
                      <StatusBadge tone="success">Soporte completo</StatusBadge>
                    )}
                    {row.code === activeLang ? (
                      <Badge className="ml-auto h-6 w-18 bg-teal-500 px-2 text-white">
                        Activa
                      </Badge>
                    ) : row.selectable ? (
                      <Button
                        size="xs"
                        variant="outline"
                        onClick={() => handleActivateLanguage(row.code)}
                        aria-label={`Activar lengua ${row.name}`}
                        className="ml-auto w-18 cursor-pointer px-2"
                      >
                        Activar
                      </Button>
                    ) : null}
                  </div>
                  {row.group && (
                    <ul className="mt-2.5 flex flex-col gap-1.5">
                      {row.group.resources.map((status) => (
                        <ResourceLine key={status.kind} status={status} />
                      ))}
                    </ul>
                  )}
                </li>
              ))}
            </ul>
          )}
        </Panel>

        <Panel variant="muted" className="flex flex-col gap-3">
          <h4 className="text-xs font-bold uppercase tracking-wider text-slate-500 flex items-center gap-1.5">
            <Info size={14} /> Información de compilación local
          </h4>
          <div className="grid grid-cols-2 md:grid-cols-4 gap-4 mt-2">
            <div className="bg-white p-3.5 rounded-2xl border border-slate-100 shadow-xs">
              <span className="text-[10px] uppercase font-bold text-slate-400 block">
                Versión
              </span>
              <span className="font-semibold text-slate-700 text-sm mt-0.5 block">
                {appVersion ? `v${appVersion}` : 'Instalación local'}
              </span>
            </div>
            <div className="bg-white p-3.5 rounded-2xl border border-slate-100 shadow-xs">
              <span className="text-[10px] uppercase font-bold text-slate-400 block">
                Corpus base
              </span>
              <span className="font-semibold text-slate-700 text-sm mt-0.5 block">
                Wixarika
              </span>
            </div>
            <div className="bg-white p-3.5 rounded-2xl border border-slate-100 shadow-xs">
              <span className="text-[10px] uppercase font-bold text-slate-400 block">
                Motor backend
              </span>
              <span className="font-semibold text-slate-700 text-sm mt-0.5 block">
                Rust Levenshtein
              </span>
            </div>
            <div className="bg-white p-3.5 rounded-2xl border border-slate-100 shadow-xs">
              <span className="text-[10px] uppercase font-bold text-slate-400 block">
                Plataforma
              </span>
              <span className="font-semibold text-slate-700 text-sm mt-0.5 block">
                {getPlatformLabel()}
              </span>
            </div>
          </div>
        </Panel>
      </main>
    </div>
  )
}
