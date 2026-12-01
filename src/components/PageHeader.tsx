import { useNavigate } from '@tanstack/react-router'
import { ArrowLeft } from 'lucide-react'
import {
  Tooltip,
  TooltipContent,
  TooltipProvider,
  TooltipTrigger,
} from '~/components/ui/tooltip'
import type { ReactNode } from 'react'
import type { LucideIcon } from 'lucide-react'

interface PageHeaderProps {
  title: string
  icon?: LucideIcon
  backTo?: string
  backLabel?: string
  subtitle?: string
  actions?: ReactNode
}

// Encabezado unificado de página. Bloque izquierdo alineado a la izquierda:
// botón "Volver" (solo si `backTo`), icono, título y subtítulo apilados en su
// propia columna. Acciones de la vista a la derecha. Todo en flujo flex (nada
// absoluto ni centrado), permitiendo que las acciones bajen de línea en
// pantallas estrechas.
export function PageHeader({
  title,
  icon: Icon,
  backTo,
  backLabel = 'Volver',
  subtitle,
  actions,
}: PageHeaderProps) {
  const navigate = useNavigate()

  return (
    <header className="glass px-6 py-4 flex flex-wrap items-center justify-between gap-4 sticky top-0 z-10 border-b border-slate-100">
      <div className="flex items-center gap-3 min-w-0 flex-1">
        {backTo && (
          <TooltipProvider delay={200}>
            <Tooltip>
              <TooltipTrigger
                render={
                  <button
                    type="button"
                    onClick={() => void navigate({ to: backTo as '/' })}
                    aria-label={backLabel}
                    className="p-2 -ml-2 shrink-0 text-slate-500 hover:text-slate-700 hover:bg-slate-100 rounded-full transition-colors cursor-pointer"
                  >
                    <ArrowLeft size={20} />
                  </button>
                }
              />
              <TooltipContent side="bottom">{backLabel}</TooltipContent>
            </Tooltip>
          </TooltipProvider>
        )}
        <div className="min-w-0">
          <div className="flex items-center gap-2 min-w-0">
            {Icon && <Icon className="text-teal-500 shrink-0" size={24} />}
            <h2 className="text-xl font-display font-bold text-slate-800 truncate">
              {title}
            </h2>
          </div>
          {subtitle && (
            <p className="text-sm text-slate-500 mt-0.5 truncate">{subtitle}</p>
          )}
        </div>
      </div>

      {actions && (
        <div className="flex items-center justify-end gap-2 shrink-0 max-w-full flex-wrap">
          {actions}
        </div>
      )}
    </header>
  )
}
