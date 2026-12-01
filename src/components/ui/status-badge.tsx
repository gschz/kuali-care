// Badge de estado compartido: unifica la geometría de las etiquetas pequeñas.
import { cn } from 'cn'
import type { ReactNode } from 'react'

interface StatusBadgeProps {
  tone?: 'neutral' | 'success' | 'warning' | 'error' | 'brand'
  children: ReactNode
  className?: string
}

const tones = {
  neutral: 'bg-slate-100 text-slate-600 border-slate-100',
  success: 'bg-emerald-50 text-emerald-700 border-emerald-100',
  warning: 'bg-amber-50 text-amber-700 border-amber-100',
  error: 'bg-red-50 text-red-700 border-red-100',
  brand: 'bg-teal-50 text-teal-700 border-teal-100',
}

export function StatusBadge({
  tone = 'neutral',
  children,
  className,
}: StatusBadgeProps) {
  return (
    <span
      className={cn(
        'inline-flex items-center gap-1.5 text-[10px] font-bold uppercase tracking-wider px-2 py-1 rounded-md border',
        tones[tone],
        className,
      )}
    >
      {children}
    </span>
  )
}
