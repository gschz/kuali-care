import { Loader2 } from 'lucide-react'
import { Panel } from '~/components/Panel'

interface LoadingStateProps {
  label?: string
}

export function LoadingState({ label = 'Cargando…' }: LoadingStateProps) {
  return (
    <Panel className="p-12 text-center">
      <Loader2
        className="mx-auto mb-4 animate-spin text-teal-500"
        size={40}
        aria-hidden="true"
      />
      <p className="text-sm text-slate-500">{label}</p>
    </Panel>
  )
}
