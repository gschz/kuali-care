import { useState } from 'react'
import { Link, useLocation } from '@tanstack/react-router'
import { ChevronLeft, ChevronRight, Heart } from 'lucide-react'
import {
  Tooltip,
  TooltipContent,
  TooltipProvider,
  TooltipTrigger,
} from '~/components/ui/tooltip'
import { menuGroups } from '../constants'
import type { LucideIcon } from 'lucide-react'

// El contenido (logo y labels) permanece SIEMPRE montado: el colapso anima el
// ancho del <aside> mientras las etiquetas solo cambian de opacidad. El
// montaje condicional que había antes re-encajaba el texto durante la
// transición y provocaba el glitch.
//
// Lo mismo aplica a los tooltips (base-ui): montar/desmontar TooltipContent
// según isCollapsed dejaba `mounted=true` pegado en el store del Root cuando el
// trigger se abría con el sidebar expandido (sin popup en el árbol el ciclo de
// cierre nunca terminaba) y al colapsar remontaba TODOS los tooltips a la vez.
// El Portal de base-ui no renderiza nada mientras el popup está cerrado, y
// `disabled` en el Root impide abrirlo con el sidebar expandido, donde la
// etiqueta ya es visible.
export function Sidebar() {
  const [isCollapsed, setIsCollapsed] = useState(false)
  const location = useLocation()

  return (
    <aside
      className={`bg-white border-r border-slate-100 flex flex-col transition-all duration-300 ease-in-out sticky top-0 h-screen self-start z-20 ${
        isCollapsed ? 'w-20' : 'w-64'
      }`}
    >
      {/* delay evita ciclos abrir/cerrar instantáneos al cruzar los gaps entre
      items (parpadeo); base-ui mantiene el browsing ágil con su timeout de
      tooltips consecutivos. */}
      <TooltipProvider delay={200}>
        <div className="p-6 border-b border-slate-50 flex items-center gap-2.5 overflow-hidden whitespace-nowrap">
          <div className="w-8 h-8 rounded-xl bg-teal-500 flex items-center justify-center text-white shrink-0">
            <Heart size={16} fill="white" />
          </div>
          <span
            className={`font-display font-bold text-xl text-slate-850 transition-opacity duration-300 ${
              isCollapsed ? 'opacity-0' : 'opacity-100'
            }`}
          >
            Kuali-Care
          </span>
        </div>
        <nav className="flex-1 p-4 flex flex-col gap-6">
          {menuGroups.map((group, groupIndex) => (
            <div
              key={group.label}
              className={`flex flex-col gap-1.5 ${
                groupIndex === menuGroups.length - 1
                  ? 'pt-2 border-t border-slate-100'
                  : ''
              }`}
            >
              <p
                className={`px-4 mb-1 text-[10px] font-bold uppercase tracking-wider text-slate-400 transition-opacity duration-300 ${
                  isCollapsed ? 'opacity-0' : 'opacity-100'
                }`}
              >
                {group.label}
              </p>
              {group.items.map((item) => {
                const Icon: LucideIcon = item.icon
                const isActive = location.pathname === item.id
                return (
                  <Tooltip key={item.id} disabled={!isCollapsed}>
                    <TooltipTrigger
                      render={
                        <Link
                          to={item.id}
                          className={`flex items-center gap-3 px-4 py-3 rounded-xl text-sm font-semibold transition-all group overflow-hidden whitespace-nowrap ${
                            isActive
                              ? 'bg-teal-500 text-white shadow-sm shadow-teal-500/10'
                              : 'text-slate-500 hover:bg-slate-50 hover:text-slate-800'
                          }`}
                        >
                          <Icon
                            size={18}
                            className={`shrink-0 ${
                              isActive
                                ? 'text-white'
                                : 'text-slate-400 group-hover:text-slate-650'
                            }`}
                          />
                          <span
                            className={`transition-opacity duration-300 ${
                              isCollapsed ? 'opacity-0' : 'opacity-100'
                            }`}
                          >
                            {item.label}
                          </span>
                        </Link>
                      }
                    />
                    <TooltipContent side="right">{item.label}</TooltipContent>
                  </Tooltip>
                )
              })}
            </div>
          ))}
        </nav>
        <div
          className={`px-4 pb-4 flex ${
            isCollapsed ? 'justify-center' : 'justify-end'
          }`}
        >
          <Tooltip>
            <TooltipTrigger
              render={
                <button
                  type="button"
                  onClick={() => setIsCollapsed(!isCollapsed)}
                  aria-label={isCollapsed ? 'Expandir menú' : 'Colapsar menú'}
                  className="p-2 hover:bg-slate-50 rounded-lg text-slate-450 hover:text-slate-600 transition-colors cursor-pointer"
                >
                  {isCollapsed ? (
                    <ChevronRight size={18} />
                  ) : (
                    <ChevronLeft size={18} />
                  )}
                </button>
              }
            />
            <TooltipContent side="right">
              {isCollapsed ? 'Expandir menú' : 'Colapsar menú'}
            </TooltipContent>
          </Tooltip>
        </div>
      </TooltipProvider>
    </aside>
  )
}
