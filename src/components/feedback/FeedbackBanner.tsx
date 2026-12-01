import { AlertTriangle, CheckCircle2 } from 'lucide-react'
import type { ReactNode } from 'react'

interface FeedbackBannerProps {
  level: 'success' | 'warning' | 'error'
  children: ReactNode
}

const levelClasses = {
  success: 'bg-emerald-50 border-emerald-100 text-emerald-700',
  warning: 'bg-amber-50 border-amber-100 text-amber-700',
  error: 'bg-red-50 border-red-100 text-red-700',
} as const

export function FeedbackBanner({ level, children }: FeedbackBannerProps) {
  const Icon = level === 'success' ? CheckCircle2 : AlertTriangle

  return (
    <div
      role="status"
      className={`flex items-start gap-2 rounded-xl border p-4 text-sm ${levelClasses[level]}`}
    >
      <Icon size={16} className="mt-0.5 shrink-0" aria-hidden="true" />
      {children}
    </div>
  )
}
