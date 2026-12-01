import {
  createRootRoute,
  createRoute,
  createRouter,
} from '@tanstack/react-router'
import { RootLayout } from './routes/__root'
import { Dashboard } from './pages/Dashboard'
import { Consultation } from './pages/Consultation'
import { Glossary } from './pages/Glossary'
import { HistoryPage } from './pages/History'
import { Corpus } from './pages/Corpus'
import { SettingsPage } from './pages/Settings'
import { Alphabet } from './pages/Alphabet'

const rootRoute = createRootRoute({
  component: RootLayout,
})

const indexRoute = createRoute({
  getParentRoute: () => rootRoute,
  path: '/',
  component: Dashboard,
})

const consultationRoute = createRoute({
  getParentRoute: () => rootRoute,
  path: '/consultation',
  component: Consultation,
})

const glossaryRoute = createRoute({
  getParentRoute: () => rootRoute,
  path: '/glossary',
  component: Glossary,
})

const corpusRoute = createRoute({
  getParentRoute: () => rootRoute,
  path: '/corpus',
  component: Corpus,
})

const historyRoute = createRoute({
  getParentRoute: () => rootRoute,
  path: '/history',
  component: HistoryPage,
})

const settingsRoute = createRoute({
  getParentRoute: () => rootRoute,
  path: '/settings',
  component: SettingsPage,
})

const alphabetRoute = createRoute({
  getParentRoute: () => rootRoute,
  path: '/alphabet',
  component: Alphabet,
})

const routeTree = rootRoute.addChildren([
  indexRoute,
  consultationRoute,
  glossaryRoute,
  corpusRoute,
  historyRoute,
  settingsRoute,
  alphabetRoute,
])

export const router = createRouter({ routeTree })

declare module '@tanstack/react-router' {
  interface Register {
    router: typeof router
  }
}
