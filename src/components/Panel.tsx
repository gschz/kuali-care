import { cn } from '~/lib/utils'
import type { HTMLAttributes } from 'react'

interface PanelProps extends HTMLAttributes<HTMLElement> {
  variant?: 'default' | 'muted'
}

export function Panel({
  className,
  variant = 'default',
  ...props
}: PanelProps) {
  return (
    <section
      className={cn(
        'rounded-3xl border border-slate-100 p-6 shadow-sm shadow-slate-100/50',
        variant === 'default' ? 'bg-white' : 'bg-slate-50/50',
        className,
      )}
      {...props}
    />
  )
}
