import {
  BookOpen,
  History,
  LayoutDashboard,
  MessageSquare,
  Package,
  Settings,
  Type,
} from 'lucide-react'

export const menuRoutes = [
  { id: '/', label: 'Inicio', icon: LayoutDashboard },
  { id: '/consultation', label: 'Nueva Consulta', icon: MessageSquare },
  { id: '/history', label: 'Historial local de consultas', icon: History },
  { id: '/glossary', label: 'Glosario', icon: BookOpen },
  { id: '/corpus', label: 'Corpus', icon: Package },
  { id: '/alphabet', label: 'Alfabeto y escritura', icon: Type },
] as const

export const systemRoutes = [
  { id: '/settings', label: 'Configuración', icon: Settings },
] as const

export const menuGroups = [
  {
    label: 'Principal',
    items: menuRoutes.slice(0, 3),
  },
  {
    label: 'Recursos lingüísticos',
    items: menuRoutes.slice(3, 6),
  },
  {
    label: 'Sistema',
    items: systemRoutes,
  },
] as const
