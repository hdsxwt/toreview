import { useState, useEffect } from 'react'
import { HashRouter, Routes, Route, NavLink, Navigate } from 'react-router-dom'
import { Settings, ListTodo, BarChart3, Archive, Moon, Sun } from 'lucide-react'
import { invoke } from '@tauri-apps/api/core'
import SettingsPage from './pages/Settings'
import PlanList from './pages/PlanList'
import PlanDetail from './pages/PlanDetail'
import Stats from './pages/Stats'
import History from './pages/History'

function useDarkMode() {
  const getSystemPref = () => window.matchMedia('(prefers-color-scheme: dark)').matches
  const getInitial = () => {
    const saved = localStorage.getItem('theme')
    if (saved === 'dark') return true
    if (saved === 'light') return false
    return getSystemPref()
  }
  const [dark, setDark] = useState(getInitial)

  useEffect(() => {
    if (dark) {
      document.documentElement.classList.add('dark')
    } else {
      document.documentElement.classList.remove('dark')
    }
    localStorage.setItem('theme', dark ? 'dark' : 'light')
  }, [dark])

  useEffect(() => {
    const mq = window.matchMedia('(prefers-color-scheme: dark)')
    const handler = (e: MediaQueryListEvent) => {
      if (!localStorage.getItem('theme')) {
        setDark(e.matches)
      }
    }
    mq.addEventListener('change', handler)
    return () => mq.removeEventListener('change', handler)
  }, [])

  return [dark, () => setDark(p => !p)] as const
}

export default function App() {
  const [hasToken, setHasToken] = useState<boolean | null>(null)
  const [dark, toggleDark] = useDarkMode()

  useEffect(() => {
    invoke<string>('get_token').then(t => setHasToken(!!t))
  }, [])

  if (hasToken === null) return null

  const navClass = (isActive: boolean) =>
    `p-3 rounded-lg transition-colors ${
      isActive
        ? "bg-blue-50 text-blue-600 dark:bg-blue-900/50 dark:text-blue-400"
        : "text-gray-500 dark:text-gray-400 hover:bg-gray-100 dark:hover:bg-gray-800"
    }`

  return (
    <HashRouter>
      <div className="flex h-screen">
        <nav className="w-16 bg-white dark:bg-gray-900 border-r border-gray-200 dark:border-gray-700 flex flex-col items-center py-4 gap-1 shrink-0">
          <NavLink to="/" className={({ isActive }) => navClass(isActive)} title="Plans">
            <ListTodo size={22} />
          </NavLink>
          <NavLink to="/history" className={({ isActive }) => navClass(isActive)} title="History">
            <Archive size={22} />
          </NavLink>
          <div className="flex-1" />
          <NavLink to="/stats" className={({ isActive }) => navClass(isActive)} title="Stats">
            <BarChart3 size={22} />
          </NavLink>
          <button onClick={toggleDark} className="p-3 rounded-lg text-gray-500 dark:text-gray-400 hover:bg-gray-100 dark:hover:bg-gray-800 transition-colors" title="Toggle dark mode">
            {dark ? <Sun size={20} /> : <Moon size={20} />}
          </button>
          <NavLink to="/settings" className={({ isActive }) => navClass(isActive)} title="Settings">
            <Settings size={22} />
          </NavLink>
        </nav>
        <main className="flex-1 overflow-auto dark:bg-gray-950">
          <Routes>
            <Route path="/" element={hasToken ? <PlanList /> : <Navigate to="/settings" />} />
            <Route path="/plan/:id" element={<PlanDetail />} />
            <Route path="/history" element={hasToken ? <History /> : <Navigate to="/settings" />} />
            <Route path="/stats" element={hasToken ? <Stats /> : <Navigate to="/settings" />} />
            <Route path="/settings" element={<SettingsPage onTokenSet={() => setHasToken(true)} />} />
          </Routes>
        </main>
      </div>
    </HashRouter>
  )
}
