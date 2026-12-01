import type { LucideIcon } from 'lucide-react'
import type { ReactNode } from 'react'

interface SectionHeadingProps {
  children: ReactNode
  icon?: LucideIcon
  tone?: 'slate' | 'teal' | 'blue'
  className?: string
}

const toneClasses = {
  slate: 'text-slate-400',
  teal: 'text-teal-600',
  blue: 'text-blue-600',
} as const

export function SectionHeading({
  children,
  icon: Icon,
  tone = 'slate',
  className = '',
}: SectionHeadingProps) {
  return (
    <h2
      className={`text-xl font-bold text-slate-700 mb-6 flex items-center gap-2 ${className}`}
    >
      {Icon && <Icon size={20} className={toneClasses[tone]} />}
      {children}
    </h2>
  )
}
