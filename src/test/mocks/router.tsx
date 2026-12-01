import { vi } from 'vitest'
import type { ReactNode } from 'react'

// Sustituto mínimo de @tanstack/react-router para jsdom: solo lo que usan las
// vistas probadas (useNavigate en PageHeader/Dashboard, useLocation y Link en
// Glossary). Las navegaciones se registran en mockNavigate para asserts.
export const mockNavigate = vi.fn()

export function useNavigate() {
  return mockNavigate
}

export function useLocation() {
  return { pathname: '/', search: '', hash: '' }
}

export function Link({
  children,
  className,
}: {
  children?: ReactNode
  className?: string
  to?: string
}) {
  // href: sin él, <a> no tiene rol ARIA de link y getByRole no lo encuentra.
  return (
    <a href="#" className={className}>
      {children}
    </a>
  )
}
