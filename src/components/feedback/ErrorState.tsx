import { AlertTriangle } from 'lucide-react'

interface ErrorStateProps {
  message: string
}

export function ErrorState({ message }: ErrorStateProps) {
  return (
    <div
      role="alert"
      className="mb-4 flex items-center gap-2 rounded-xl border border-red-100 bg-red-50 p-4 text-sm text-red-700"
    >
      <AlertTriangle size={16} aria-hidden="true" />
      {message}
    </div>
  )
}
