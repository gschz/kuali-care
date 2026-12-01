import { useCallback, useEffect, useState } from 'react'
import { invoke } from '@tauri-apps/api/core'
import { save } from '@tauri-apps/plugin-dialog'
import {
  AlertTriangle,
  CheckCircle2,
  Download,
  Info,
  Loader2,
  Pencil,
  Plus,
  Trash2,
} from 'lucide-react'
import { DICTIONARY_CATEGORIES } from '~/constants'
import { ConfirmDialog } from '~/components/ui/confirm-dialog'
import { Input } from '~/components/ui/input'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '~/components/ui/select'
import { Textarea } from '~/components/ui/textarea'
import {
  Tooltip,
  TooltipContent,
  TooltipProvider,
  TooltipTrigger,
} from '~/components/ui/tooltip'
import { CorrectsEntryPicker } from '~/components/corpus'
import { logError } from '~/lib/logger'

// Contribuciones locales

type ContributionStatus = 'ACTIVE' | 'EXPORTED' | 'SUPERSEDED'

// `LocalContribution` en contributions.rs serializado camelCase.
interface LocalContribution {
  id: number
  languageCode: string
  spanishText: string
  translatedText: string
  category: string
  notes: string
  correctsEntry: string | null
  status: ContributionStatus
  fingerprint: string | null
  createdAt: string
}

const STATUS_BADGE: Record<
  ContributionStatus,
  { label: string; className: string }
> = {
  ACTIVE: {
    label: 'Activa',
    className: 'bg-emerald-50 text-emerald-700 border border-emerald-100',
  },
  EXPORTED: {
    label: 'Exportada',
    className: 'bg-blue-50 text-blue-700 border border-blue-100',
  },
  SUPERSEDED: {
    label: 'Superada',
    className: 'bg-slate-50 text-slate-600 border border-slate-100',
  },
}

// Categorías del glosario (sin el filtro global "todos").
const CONTRIBUTION_CATEGORIES = DICTIONARY_CATEGORIES.filter(
  (cat) => cat.id !== 'todos',
)

interface ContributionForm {
  languageCode: string
  spanishText: string
  translatedText: string
  category: string
  notes: string
  correctsEntry: string
}

// D-R1: la lengua por defecto del form es la activa global (D-R3); si no está
// entre las lenguas con corpus listadas, cae a la primera listada (o 'hch').
function defaultContributionLanguage(
  languages: Array<{ code: string }>,
): string {
  const active = localStorage.getItem('kuali_active_lang')
  if (active && languages.some((lang) => lang.code === active)) return active
  return languages[0]?.code ?? 'hch'
}

function contributionForm(
  row?: LocalContribution,
  defaultLanguageCode = 'hch',
): ContributionForm {
  return {
    languageCode: row?.languageCode ?? defaultLanguageCode,
    spanishText: row?.spanishText ?? '',
    translatedText: row?.translatedText ?? '',
    category: row?.category ?? 'general',
    notes: row?.notes ?? '',
    correctsEntry: row?.correctsEntry ?? '',
  }
}

export function LocalContributionsSection({
  languages,
}: {
  languages: Array<{ code: string; name: string }>
}) {
  const [contributions, setContributions] =
    useState<Array<LocalContribution> | null>(null)
  const [isLoading, setIsLoading] = useState(true)
  const [formOpen, setFormOpen] = useState(false)
  const [editingId, setEditingId] = useState<number | null>(null)
  const [form, setForm] = useState<ContributionForm>(() =>
    contributionForm(undefined, defaultContributionLanguage(languages)),
  )
  const [formError, setFormError] = useState('')
  const [busyId, setBusyId] = useState<number | null>(null)
  // Confirmación de borrado con el diálogo propio de la app; guarda la fila
  // pendiente hasta que el usuario decide.
  const [confirmDelete, setConfirmDelete] = useState<LocalContribution | null>(
    null,
  )
  const [selectedIds, setSelectedIds] = useState<Set<number>>(new Set())
  const [includeFingerprint, setIncludeFingerprint] = useState(false)
  const [isExporting, setIsExporting] = useState(false)
  const [feedback, setFeedback] = useState<{
    ok: boolean
    text: string
  } | null>(null)

  const load = useCallback(async () => {
    setIsLoading(true)
    try {
      const rows = await invoke<Array<LocalContribution>>(
        'list_local_contributions',
      )
      setContributions(rows)
      // DL-9: todas las activas seleccionadas por defecto.
      setSelectedIds(
        new Set(rows.filter((r) => r.status === 'ACTIVE').map((r) => r.id)),
      )
    } catch (err) {
      logError('corpus.contributions.load', err)
      setContributions([])
    } finally {
      setIsLoading(false)
    }
  }, [])

  useEffect(() => {
    void load()
  }, [load])

  function openForm(row?: LocalContribution) {
    setEditingId(row?.id ?? null)
    setForm(contributionForm(row, defaultContributionLanguage(languages)))
    setFormError('')
    setFormOpen(true)
  }

  function closeForm() {
    setFormOpen(false)
    setEditingId(null)
    setFormError('')
  }

  const handleSubmit = async () => {
    const spanishText = form.spanishText.trim()
    const translatedText = form.translatedText.trim()
    if (!spanishText || !translatedText) {
      setFormError(
        'El texto en español y la traducción propuesta son obligatorios.',
      )
      return
    }

    const payload = {
      languageCode: form.languageCode,
      spanishText,
      translatedText,
      category: form.category,
      notes: form.notes.trim(),
      correctsEntry: form.correctsEntry.trim() || null,
    }

    try {
      if (editingId === null) {
        await invoke('add_local_contribution', { contribution: payload })
        setFeedback({
          ok: true,
          text: 'Contribución guardada. Ya afecta a tu traductor.',
        })
      } else {
        const previous = contributions?.find((r) => r.id === editingId)
        await invoke('update_local_contribution', {
          contribution: {
            ...payload,
            id: editingId,
            status: 'ACTIVE',
            fingerprint: null,
            createdAt: previous?.createdAt ?? '',
          },
        })
        setFeedback({ ok: true, text: 'Contribución actualizada.' })
      }
      closeForm()
    } catch (err) {
      const detail = err instanceof Error ? err.message : String(err)
      logError('corpus.contributions.save', err)
      setFormError(detail)
    } finally {
      await load()
    }
  }

  const runDelete = async (row: LocalContribution) => {
    setFeedback(null)
    setBusyId(row.id)
    try {
      await invoke('remove_local_contribution', { id: row.id })
      setFeedback({ ok: true, text: 'Contribución eliminada.' })
    } catch (err) {
      const detail = err instanceof Error ? err.message : String(err)
      logError('corpus.contributions.delete', err)
      setFeedback({
        ok: false,
        text: `No se pudo eliminar la contribución: ${detail}`,
      })
    } finally {
      setBusyId(null)
      await load()
    }
  }

  const activeRows = contributions?.filter((r) => r.status === 'ACTIVE') ?? []
  const allSelected =
    activeRows.length > 0 && activeRows.every((r) => selectedIds.has(r.id))

  const toggleRow = (id: number) => {
    setSelectedIds((current) => {
      const next = new Set(current)
      if (next.has(id)) next.delete(id)
      else next.add(id)
      return next
    })
  }

  const handleExport = async () => {
    if (selectedIds.size === 0) {
      setFeedback({
        ok: false,
        text: 'Selecciona al menos una contribución para exportar.',
      })
      return
    }

    setFeedback(null)
    let path: string | null = null
    try {
      path = await save({
        defaultPath: 'contribuciones-locales.json',
        filters: [
          { name: 'Solicitud de contribuciones (JSON)', extensions: ['json'] },
        ],
      })
    } catch (err) {
      logError('corpus.contributions.export_dialog', err)
      setFeedback({
        ok: false,
        text: 'No se pudo abrir el diálogo de guardado.',
      })
      return
    }
    if (!path) return

    setIsExporting(true)
    try {
      const message = await invoke<string>('export_local_contributions', {
        path,
        include_fingerprint: includeFingerprint,
        ids: [...selectedIds],
      })
      setFeedback({ ok: true, text: message })
    } catch (err) {
      const detail = err instanceof Error ? err.message : String(err)
      logError('corpus.contributions.export', err)
      setFeedback({ ok: false, text: `No se pudo exportar: ${detail}` })
    } finally {
      setIsExporting(false)
      await load()
    }
  }

  return (
    <section className="bg-white border border-slate-100 rounded-3xl p-5 shadow-sm shadow-slate-100/50">
      <div className="flex items-start justify-between gap-2 mb-4">
        <div>
          <h3 className="text-lg font-display font-bold text-slate-800">
            Contribuciones locales
          </h3>
          <p className="text-sm text-slate-500 mt-0.5">
            Tus propuestas y correcciones de traducción. Tienen efecto inmediato
            en este equipo y puedes exportarlas como solicitud para el equipo
            del corpus.
          </p>
        </div>
        {!formOpen && (
          <button
            type="button"
            onClick={() => openForm()}
            className="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-xl text-sm font-semibold bg-teal-50 text-teal-700 border border-teal-100 hover:bg-teal-100 transition-colors shrink-0 cursor-pointer"
          >
            <Plus size={15} /> Añadir
          </button>
        )}
      </div>

      {feedback && (
        <div
          className={`mb-4 p-3 border text-sm rounded-xl flex items-start gap-2 ${
            feedback.ok
              ? 'bg-emerald-50 border-emerald-100 text-emerald-700'
              : 'bg-red-50 border-red-100 text-red-700'
          }`}
        >
          {feedback.ok ? (
            <CheckCircle2 size={16} className="shrink-0 mt-0.5" />
          ) : (
            <AlertTriangle size={16} className="shrink-0 mt-0.5" />
          )}
          {feedback.text}
        </div>
      )}

      {formOpen && (
        <form
          className="mb-4 p-4 bg-slate-50/60 border border-slate-100 rounded-2xl flex flex-col gap-3"
          onSubmit={(e) => {
            e.preventDefault()
            void handleSubmit()
          }}
        >
          <div className="grid gap-3 md:grid-cols-2">
            <label className="flex flex-col gap-1 text-xs font-bold uppercase tracking-wider text-slate-500">
              Lengua
              <Select
                value={form.languageCode}
                onValueChange={(value) =>
                  setForm({ ...form, languageCode: value ?? form.languageCode })
                }
                items={languages.map((lang) => ({
                  value: lang.code,
                  label: `${lang.name} (${lang.code})`,
                }))}
              >
                <SelectTrigger className="w-full">
                  <SelectValue />
                </SelectTrigger>
                <SelectContent>
                  {languages.map((lang) => (
                    <SelectItem key={lang.code} value={lang.code}>
                      {lang.name} ({lang.code})
                    </SelectItem>
                  ))}
                </SelectContent>
              </Select>
            </label>
            <label className="flex flex-col gap-1 text-xs font-bold uppercase tracking-wider text-slate-500">
              Categoría
              <Select
                value={form.category}
                onValueChange={(value) =>
                  setForm({ ...form, category: value ?? form.category })
                }
                items={CONTRIBUTION_CATEGORIES.map((cat) => ({
                  value: cat.id,
                  label: cat.label,
                }))}
              >
                <SelectTrigger className="w-full">
                  <SelectValue />
                </SelectTrigger>
                <SelectContent>
                  {CONTRIBUTION_CATEGORIES.map((cat) => (
                    <SelectItem key={cat.id} value={cat.id}>
                      {cat.label}
                    </SelectItem>
                  ))}
                </SelectContent>
              </Select>
            </label>
            <label className="flex flex-col gap-1 text-xs font-bold uppercase tracking-wider text-slate-500">
              Texto en español *
              <Input
                value={form.spanishText}
                onChange={(e) =>
                  setForm({ ...form, spanishText: e.target.value })
                }
                placeholder="p. ej. dolor de cabeza"
              />
            </label>
            <label className="flex flex-col gap-1 text-xs font-bold uppercase tracking-wider text-slate-500">
              Traducción propuesta *
              <Input
                value={form.translatedText}
                onChange={(e) =>
                  setForm({ ...form, translatedText: e.target.value })
                }
                placeholder="Tu propuesta en la lengua"
              />
            </label>
            <div className="flex flex-col gap-1 text-xs font-bold uppercase tracking-wider text-slate-500">
              <span className="flex items-center gap-1.5">
                {/* G2: aclaración en tooltip (mismo patrón Info 14px que el
                    del identificador anónimo); la ayuda no vive dentro del
                    <label> para no anidar interactivos. */}
                <label
                  htmlFor="contribution-corrects-entry"
                  className="cursor-pointer"
                >
                  Corrige la entrada (opcional)
                </label>
                <TooltipProvider delay={200}>
                  <Tooltip>
                    <TooltipTrigger
                      render={
                        <button
                          type="button"
                          aria-label="Sobre el campo corrige la entrada"
                          className="text-slate-400 hover:text-slate-600 transition-colors cursor-help"
                        >
                          <Info size={14} />
                        </button>
                      }
                    />
                    <TooltipContent side="top">
                      Si tu propuesta corrige una entrada existente, escribe
                      aquí su término en español tal como aparece. Ayuda al
                      equipo a saber qué entrada revisar.
                    </TooltipContent>
                  </Tooltip>
                </TooltipProvider>
              </span>
              <CorrectsEntryPicker
                value={form.correctsEntry}
                onChange={(correctsEntry) =>
                  setForm({ ...form, correctsEntry })
                }
                languageCode={form.languageCode}
              />
            </div>
            <label className="flex flex-col gap-1 text-xs font-bold uppercase tracking-wider text-slate-500">
              Notas (opcional)
              <Textarea
                rows={2}
                value={form.notes}
                onChange={(e) => setForm({ ...form, notes: e.target.value })}
                placeholder="Contexto de uso, variante regional…"
              />
            </label>
          </div>
          {formError && (
            <p className="text-xs text-red-600 flex items-center gap-1.5">
              <AlertTriangle size={13} /> {formError}
            </p>
          )}
          <div className="flex justify-end gap-2">
            <button
              type="button"
              onClick={closeForm}
              className="px-4 py-2 rounded-xl text-sm font-semibold text-slate-500 hover:text-slate-700 hover:bg-slate-100 transition-colors cursor-pointer"
            >
              Cancelar
            </button>
            <button
              type="submit"
              className="px-4 py-2 rounded-xl text-sm font-semibold bg-teal-500 text-white hover:bg-teal-600 shadow-sm shadow-teal-500/10 transition-colors cursor-pointer"
            >
              {editingId === null ? 'Guardar contribución' : 'Guardar cambios'}
            </button>
          </div>
        </form>
      )}

      {isLoading && contributions === null ? (
        <div className="py-8 text-center">
          <Loader2
            className="mx-auto text-teal-500 animate-spin mb-2"
            size={24}
          />
          <p className="text-slate-500 text-sm">Cargando contribuciones…</p>
        </div>
      ) : contributions?.length === 0 ? (
        <p className="py-6 text-center text-sm text-slate-400 italic">
          Aún no hay contribuciones locales. Añade la primera con el botón
          «Añadir».
        </p>
      ) : (
        <>
          <ul className="flex flex-col gap-2">
            {contributions?.map((row) => {
              const badge = STATUS_BADGE[row.status]
              const isActive = row.status === 'ACTIVE'
              return (
                <li
                  key={row.id}
                  className="flex items-start gap-3 p-3 bg-slate-50/50 border border-slate-100 rounded-2xl"
                >
                  {isActive && (
                    <input
                      type="checkbox"
                      checked={selectedIds.has(row.id)}
                      onChange={() => toggleRow(row.id)}
                      title="Incluir en la exportación"
                      className="mt-1 accent-teal-500 cursor-pointer"
                    />
                  )}
                  <div className="flex-1 min-w-0">
                    <div className="flex flex-wrap items-center gap-2">
                      <span className="text-sm font-semibold text-slate-700">
                        {row.spanishText}
                      </span>
                      <span className="text-slate-400">→</span>
                      <span className="text-sm font-display font-bold text-slate-800">
                        {row.translatedText}
                      </span>
                      <span
                        className={`text-[10px] font-bold uppercase tracking-wider px-2 py-0.5 rounded-full ${badge.className}`}
                      >
                        {badge.label}
                      </span>
                    </div>
                    <div className="mt-1 flex flex-wrap items-center gap-2 text-[11px] text-slate-400">
                      <span className="font-bold uppercase tracking-wider text-slate-500">
                        {row.languageCode}
                      </span>
                      <span>• {row.category}</span>
                      {row.correctsEntry && (
                        <span>• corrige: {row.correctsEntry}</span>
                      )}
                      {row.notes && <span>• {row.notes}</span>}
                    </div>
                  </div>
                  <div className="flex items-center gap-1 shrink-0">
                    <button
                      type="button"
                      onClick={() => openForm(row)}
                      title="Editar"
                      className="p-2 rounded-lg text-slate-400 hover:text-teal-600 hover:bg-teal-50 transition-colors cursor-pointer"
                    >
                      <Pencil size={15} />
                    </button>
                    <button
                      type="button"
                      onClick={() => setConfirmDelete(row)}
                      disabled={busyId === row.id}
                      title="Eliminar"
                      className="p-2 rounded-lg text-slate-400 hover:text-red-600 hover:bg-red-50 transition-colors disabled:opacity-60 cursor-pointer"
                    >
                      {busyId === row.id ? (
                        <Loader2 size={15} className="animate-spin" />
                      ) : (
                        <Trash2 size={15} />
                      )}
                    </button>
                  </div>
                </li>
              )
            })}
          </ul>

          {activeRows.length > 0 && (
            <div className="mt-4 pt-4 border-t border-slate-100 flex flex-wrap items-center gap-4">
              <label className="flex items-center gap-2 text-sm text-slate-600 cursor-pointer">
                <input
                  type="checkbox"
                  checked={allSelected}
                  onChange={() =>
                    setSelectedIds(
                      allSelected
                        ? new Set()
                        : new Set(activeRows.map((r) => r.id)),
                    )
                  }
                  className="accent-teal-500 cursor-pointer"
                />
                Seleccionar todas ({activeRows.length})
              </label>
              {/* F5: explicación del identificador en tooltip (patrón
                  PageHeader), no en el atributo nativo title. */}
              <div className="flex items-center gap-1.5">
                <label className="flex items-center gap-2 text-sm text-slate-600 cursor-pointer">
                  <input
                    type="checkbox"
                    checked={includeFingerprint}
                    onChange={(e) => setIncludeFingerprint(e.target.checked)}
                    className="accent-teal-500 cursor-pointer"
                  />
                  Incluir identificador anónimo
                </label>
                <TooltipProvider delay={200}>
                  <Tooltip>
                    <TooltipTrigger
                      render={
                        <button
                          type="button"
                          aria-label="Sobre el identificador anónimo"
                          className="text-slate-400 hover:text-slate-600 transition-colors cursor-help"
                        >
                          <Info size={14} />
                        </button>
                      }
                    />
                    <TooltipContent side="top">
                      El identificador es anónimo y ayuda al equipo a vincular
                      tus exportaciones entre sí. Solo se incluye si lo activas.
                    </TooltipContent>
                  </Tooltip>
                </TooltipProvider>
              </div>
              <button
                type="button"
                onClick={() => void handleExport()}
                disabled={isExporting || selectedIds.size === 0}
                className="ml-auto inline-flex items-center gap-2 px-4 py-2 rounded-xl text-sm font-semibold bg-blue-500 text-white hover:bg-blue-600 shadow-sm shadow-blue-500/10 transition-colors disabled:opacity-60 cursor-pointer"
              >
                {isExporting ? (
                  <Loader2 size={15} className="animate-spin" />
                ) : (
                  <Download size={15} />
                )}
                {isExporting ? 'Exportando…' : 'Exportar contribuciones…'}
              </button>
            </div>
          )}
        </>
      )}

      {confirmDelete && (
        <ConfirmDialog
          open
          destructive
          title={`¿Eliminar la contribución "${confirmDelete.spanishText}"?`}
          description="Esta acción no se puede deshacer."
          confirmLabel="Aceptar"
          onConfirm={() => {
            const row = confirmDelete
            setConfirmDelete(null)
            void runDelete(row)
          }}
          onCancel={() => setConfirmDelete(null)}
        />
      )}
    </section>
  )
}
