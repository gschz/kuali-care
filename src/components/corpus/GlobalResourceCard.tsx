import { Loader2, RotateCcw } from 'lucide-react'
import { Badge } from '~/components/ui/badge'
import { KIND_LABEL, countLabel, formatDay, orderedCounts } from './utils'
import type { CorpusResourceStatus } from './types'

interface GlobalResourceCardProps {
  status: CorpusResourceStatus
  busy: boolean
  onRevert: (status: CorpusResourceStatus) => void
}

export function GlobalResourceCard({
  status,
  busy,
  onRevert,
}: GlobalResourceCardProps) {
  const isPackage = status.origin === 'package'
  const day = formatDay(status.createdAt)

  return (
    <section className="rounded-3xl border border-slate-100 bg-white p-4 shadow-sm shadow-slate-100/50">
      <div className="flex flex-wrap items-center gap-2">
        <h3 className="font-display text-lg font-bold text-slate-800">
          {KIND_LABEL[status.kind]}
        </h3>
        <Badge className="rounded bg-slate-100 px-2 py-0.5 text-[10px] font-bold uppercase tracking-wider text-slate-600">
          Global
        </Badge>
        {isPackage && (
          <button
            type="button"
            onClick={() => onRevert(status)}
            disabled={busy}
            title={
              status.hasEmbedded ? 'Revertir a base embebida' : 'Quitar paquete'
            }
            aria-label={
              status.hasEmbedded ? 'Revertir a base embebida' : 'Quitar paquete'
            }
            className="ml-auto shrink-0 rounded-lg p-2 text-red-400 transition-colors hover:bg-red-50 hover:text-red-600 disabled:opacity-60"
          >
            {busy ? (
              <Loader2 size={18} className="animate-spin" />
            ) : (
              <RotateCcw size={18} />
            )}
          </button>
        )}
      </div>
      <p className="mt-0.5 text-xs text-slate-400">
        Recurso sin lengua — se aplica a todas las lenguas.
      </p>
      <div className="mt-2 flex flex-wrap items-center gap-2 text-xs text-slate-500">
        <span
          className={
            isPackage
              ? 'inline-flex items-center rounded-full border border-emerald-100 bg-emerald-50 px-2 py-0.5 text-[10px] font-semibold uppercase text-emerald-700'
              : 'inline-flex items-center rounded-full border border-slate-100 bg-slate-50 px-2 py-0.5 text-[10px] font-semibold uppercase text-slate-600'
          }
        >
          {isPackage ? `Paquete v${status.packageVersion}` : 'Base embebida'}
        </span>
        {day && <span className="text-xs text-slate-400">{day}</span>}
        {status.counts &&
          orderedCounts(status.counts).map(([metric, count]) => (
            <span
              key={metric}
              className="rounded bg-slate-100 px-2 py-0.5 text-[10px] font-bold uppercase tracking-wider text-slate-600"
            >
              {countLabel(metric)}: {count}
            </span>
          ))}
      </div>
      {/* {status.sources.length > 0 && (
        <ul className="mt-2 text-xs leading-relaxed text-slate-400">
          {status.sources.map((source, index) => (
            <li key={index}>• {source}</li>
          ))}
        </ul>
      )} */}
    </section>
  )
}
