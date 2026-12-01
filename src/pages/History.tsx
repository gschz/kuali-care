import { useCallback, useEffect, useState } from 'react'
import { ChevronDown, ChevronUp, History, Trash2 } from 'lucide-react'
import { excerpt, formatDate } from '~/utils'
import { PageHeader } from '~/components/PageHeader'
import { logError } from '~/lib/logger'
import { EmptyState, ErrorState, LoadingState } from '~/components/feedback'
import { ConfirmDialog } from '~/components/ui/confirm-dialog'
import { StatusBadge } from '~/components/ui/status-badge'
import { useLanguages } from '~/hooks/useLanguages'
import {
  clearConsultationHistory,
  deleteConsultationRecord,
  listConsultationRecords,
} from '~/services/history'
import type { ConsultationRecord } from '~/types/consultation'

const PAGE_SIZE = 30

function confidenceBadge(confidence: string) {
  switch (confidence) {
    case 'complete':
      return <StatusBadge tone="success">Completa</StatusBadge>
    case 'partial':
      return <StatusBadge tone="warning">Parcial</StatusBadge>
    case 'low_confidence':
      return <StatusBadge tone="error">Baja confianza</StatusBadge>
    default:
      return <StatusBadge>{confidence}</StatusBadge>
  }
}

export function HistoryPage() {
  const [records, setRecords] = useState<Array<ConsultationRecord>>([])
  const [total, setTotal] = useState(0)
  const [page, setPage] = useState(0)
  const [isLoading, setIsLoading] = useState(true)
  const [error, setError] = useState('')
  const [expandedId, setExpandedId] = useState<string | null>(null)
  const [isClearing, setIsClearing] = useState(false)
  const [confirmClear, setConfirmClear] = useState(false)
  const { languages } = useLanguages('history')

  const languageName = useCallback(
    (code: string) =>
      languages.find((l) => l.code === code)?.name ?? code.toUpperCase(),
    [languages],
  )

  const directionLabel = useCallback(
    (direction: string) => {
      const [from, to] = direction.split('-')
      return `${languageName(from ?? '')} ➔ ${languageName(to ?? '')}`
    },
    [languageName],
  )

  const loadRecords = useCallback(
    async (pageIndex: number, append: boolean) => {
      setIsLoading(true)
      setError('')
      try {
        const data = await listConsultationRecords(
          PAGE_SIZE,
          pageIndex * PAGE_SIZE,
        )

        setTotal(data.total)
        setRecords((prev) => (append ? [...prev, ...data.items] : data.items))
      } catch (err) {
        logError('history.list_consultation_records', err)
        setError('No se pudo cargar el historial local.')
      } finally {
        setIsLoading(false)
      }
    },
    [],
  )

  useEffect(() => {
    loadRecords(0, false)
    setPage(0)
  }, [loadRecords])

  const handleLoadMore = () => {
    const nextPage = page + 1
    setPage(nextPage)
    loadRecords(nextPage, true)
  }

  const handleDelete = async (id: string) => {
    try {
      await deleteConsultationRecord(id)
      setRecords((prev) => prev.filter((r) => r.id !== id))
      setTotal((prev) => Math.max(0, prev - 1))
      if (expandedId === id) setExpandedId(null)
    } catch (err) {
      logError('history.delete_consultation_record', err)
      setError('No se pudo eliminar la consulta.')
    }
  }

  const handleClearAll = async () => {
    setIsClearing(true)
    setError('')
    try {
      const result = await clearConsultationHistory()
      setRecords([])
      setTotal(0)
      setExpandedId(null)
      setConfirmClear(false)
      if (result.deleted === 0) {
        setError('')
      }
    } catch (err) {
      logError('history.clear_consultation_history', err)
      setError('No se pudo vaciar el historial.')
    } finally {
      setIsClearing(false)
    }
  }

  const hasMore = records.length < total

  return (
    <div className="min-h-screen flex flex-col bg-slate-50/50">
      <PageHeader
        title="Historial local de consultas"
        icon={History}
        backTo="/"
        subtitle={`Traducciones guardadas solo en este equipo (${total} ${total === 1 ? 'registro' : 'registros'}).`}
        actions={
          total > 0 ? (
            <button
              type="button"
              onClick={() => setConfirmClear(true)}
              disabled={isClearing}
              className="inline-flex items-center gap-2 px-4 py-2 rounded-xl text-sm font-semibold text-red-700 bg-red-50 border border-red-100 hover:bg-red-100 transition-colors disabled:opacity-60 cursor-pointer"
            >
              <Trash2 size={16} />
              {isClearing ? 'Borrando…' : 'Vaciar historial'}
            </button>
          ) : null
        }
      />

      <main className="flex-1 p-8 max-w-4xl mx-auto w-full">
        {error && <ErrorState message={error} />}

        {isLoading && records.length === 0 ? (
          <LoadingState label="Cargando historial local…" />
        ) : records.length === 0 ? (
          <EmptyState
            icon={History}
            title="Sin consultas registradas"
            description="Las traducciones de Nueva Consulta se guardan aquí de forma segura y 100% local en este equipo, sin enviar datos a la nube."
          />
        ) : (
          <div className="flex flex-col gap-3">
            {records.map((record) => {
              const isExpanded = expandedId === record.id
              const showBadges =
                localStorage.getItem('show_confidence_badges') !== 'false'
              return (
                <article
                  key={record.id}
                  className={`bg-white border rounded-2xl p-5 shadow-sm shadow-slate-100/50 ${
                    isExpanded
                      ? 'border-teal-500 shadow-md shadow-teal-500/5'
                      : 'border-slate-100 hover:border-teal-500/40 hover-lift'
                  }`}
                >
                  <div className="flex items-start justify-between gap-3">
                    <button
                      type="button"
                      onClick={() =>
                        setExpandedId(isExpanded ? null : record.id)
                      }
                      className="flex-1 text-left cursor-pointer"
                    >
                      <div className="flex flex-wrap items-center gap-2 mb-2">
                        <span className="text-xs font-semibold text-slate-500">
                          {formatDate(record.created_at)}
                        </span>
                        <StatusBadge>
                          {directionLabel(record.direction)}
                        </StatusBadge>
                        {showBadges && confidenceBadge(record.confidence)}
                      </div>
                      <p className="text-sm text-slate-700 font-medium">
                        {excerpt(record.source_text)}
                      </p>
                      <p className="text-sm text-teal-700 font-display font-semibold mt-1">
                        → {excerpt(record.translated_text)}
                      </p>
                    </button>
                    <div className="flex items-center gap-1 shrink-0">
                      <button
                        type="button"
                        onClick={() =>
                          setExpandedId(isExpanded ? null : record.id)
                        }
                        className="p-2 rounded-lg text-slate-400 hover:text-slate-600 hover:bg-slate-50 cursor-pointer"
                        title={isExpanded ? 'Ocultar detalle' : 'Ver detalle'}
                      >
                        {isExpanded ? (
                          <ChevronUp size={18} />
                        ) : (
                          <ChevronDown size={18} />
                        )}
                      </button>
                      <button
                        type="button"
                        onClick={() => handleDelete(record.id)}
                        className="p-2 rounded-lg text-red-400 hover:text-red-600 hover:bg-red-50 cursor-pointer"
                        title="Eliminar consulta"
                      >
                        <Trash2 size={18} />
                      </button>
                    </div>
                  </div>

                  {isExpanded && (
                    <div className="mt-4 pt-4 border-t border-slate-100 grid gap-4 md:grid-cols-2">
                      <div className="p-3 bg-slate-50/50 rounded-xl border border-slate-100">
                        <h4 className="text-xs font-bold uppercase tracking-wider text-blue-600 mb-1">
                          Origen ({languageName(record.source_lang)})
                        </h4>
                        <p className="text-sm text-slate-700 leading-relaxed whitespace-pre-wrap">
                          {record.source_text}
                        </p>
                      </div>
                      <div className="p-3 bg-teal-50/20 rounded-xl border border-teal-50/50">
                        <h4 className="text-xs font-bold uppercase tracking-wider text-teal-600 mb-1">
                          Traducción ({languageName(record.target_lang)})
                        </h4>
                        <p className="text-sm text-teal-900 leading-relaxed whitespace-pre-wrap font-display font-semibold">
                          {record.translated_text}
                        </p>
                      </div>
                    </div>
                  )}
                </article>
              )
            })}

            {hasMore && (
              <button
                type="button"
                onClick={handleLoadMore}
                disabled={isLoading}
                className="py-3 rounded-xl border border-slate-100 bg-white text-slate-600 font-semibold hover:bg-slate-50 transition-all disabled:opacity-60 cursor-pointer"
              >
                {isLoading ? 'Cargando…' : 'Cargar más consultas'}
              </button>
            )}
          </div>
        )}
      </main>

      <ConfirmDialog
        open={confirmClear}
        title="¿Vaciar todo el historial?"
        description={`Se borrarán las ${total} consultas guardadas en este equipo. Esta acción no se puede deshacer.`}
        confirmLabel={isClearing ? 'Borrando…' : 'Vaciar'}
        cancelLabel="Cancelar"
        destructive
        isBusy={isClearing}
        onConfirm={handleClearAll}
        onCancel={() => setConfirmClear(false)}
      />
    </div>
  )
}
