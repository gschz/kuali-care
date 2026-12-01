import { Outlet } from '@tanstack/react-router'
import { Sidebar } from '../components/Sidebar'

export function RootLayout() {
  return (
    <div className="min-h-screen flex bg-slate-50/50 text-slate-800">
      <Sidebar />
      <div className="flex-1 flex flex-col overflow-y-auto">
        <main className="flex-1">
          <Outlet />
        </main>
      </div>
    </div>
  )
}
