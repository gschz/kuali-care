import { Loader2, RotateCcw } from 'lucide-react'
import { KIND_LABEL, countLabel, formatDay, orderedCounts } from './utils'
import type { CorpusResourceStatus } from './types'

interface ResourceBlockProps {
  status: CorpusResourceStatus
  busy: boolean
  onRevert: (status: CorpusResourceStatus) => void
}

export function ResourceBlock({ status, busy, onRevert }: ResourceBlockProps) {
  const isPackage = status.origin === 'package'
  const day = formatDay(status.createdAt)

  return (
    <article className="flex flex-col gap-2 rounded-xl border border-slate-100 bg-slate-50/50 p-3.5">
      <div className="flex items-start justify-between gap-2">
        <div>
          <h4 className="text-xs font-bold uppercase tracking-wider text-blue-600">
            {KIND_LABEL[status.kind]}
          </h4>
          <div className="mt-1 flex flex-wrap items-center gap-2">
            <span
              className={
                isPackage
                  ? 'inline-flex items-center rounded-full border border-emerald-100 bg-emerald-50 px-2 py-0.5 text-[10px] font-semibold uppercase text-emerald-700'
                  : 'inline-flex items-center rounded-full border border-slate-100 bg-slate-50 px-2 py-0.5 text-[10px] font-semibold uppercase text-slate-600'
              }
            >
              {isPackage
                ? `Paquete v${status.packageVersion}`
                : 'Base embebida'}
            </span>
            {day && <span className="text-xs text-slate-400">{day}</span>}
          </div>
        </div>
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
            className="shrink-0 rounded-lg p-2 text-red-400 transition-colors hover:bg-red-50 hover:text-red-600 disabled:opacity-60"
          >
            {busy ? (
              <Loader2 size={18} className="animate-spin" />
            ) : (
              <RotateCcw size={18} />
            )}
          </button>
        )}
      </div>
      {status.counts && (
        <div className="flex flex-wrap gap-1.5">
          {orderedCounts(status.counts).map(([metric, count]) => (
            <span
              key={metric}
              className="rounded bg-slate-100 px-2 py-0.5 text-[10px] font-bold uppercase tracking-wider text-slate-600"
            >
              {countLabel(metric)}: {count}
            </span>
          ))}
        </div>
      )}
      {status.sources.length > 0 && (
        <ul className="text-xs leading-relaxed text-slate-400">
          {status.sources.map((source, index) => (
            <li key={index}>• {source}</li>
          ))}
        </ul>
      )}
    </article>
  )
}
