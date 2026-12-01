import { Panel } from '~/components/Panel'
import type { LucideIcon } from 'lucide-react'

interface EmptyStateProps {
  icon: LucideIcon
  title?: string
  description: string
}

export function EmptyState({
  icon: Icon,
  title,
  description,
}: EmptyStateProps) {
  return (
    <Panel className="p-12 text-center">
      <Icon
        className="mx-auto mb-4 text-slate-300"
        size={56}
        aria-hidden="true"
      />
      {title && (
        <h3 className="mb-2 text-lg font-bold text-slate-700">{title}</h3>
      )}
      <p className="mx-auto max-w-md text-sm leading-relaxed text-slate-500">
        {description}
      </p>
    </Panel>
  )
}
