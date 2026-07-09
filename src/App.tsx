import { useState, useEffect } from 'react'
import { HashRouter, Routes, Route, NavLink, Navigate } from 'react-router-dom'
import { Settings, ListTodo, BarChart3 } from 'lucide-react'
import { invoke } from '@tauri-apps/api/core'
import SettingsPage from './pages/Settings'
import PlanList from './pages/PlanList'
import PlanDetail from './pages/PlanDetail'
import Stats from './pages/Stats'

export default function App() {
  const [hasToken, setHasToken] = useState<boolean | null>(null)

  useEffect(() => {
    invoke<string>('get_token').then(t => setHasToken(!!t))
  }, [])

  if (hasToken === null) return null

  const navClass = (isActive: boolean) =>
    `p-3 rounded-lg transition-colors ${isActive ? "bg-blue-50 text-blue-600" : "text-gray-500 hover:bg-gray-100"}`

  return (
    <HashRouter>
      <div className="flex h-screen">
        <nav className="w-16 bg-white border-r border-gray-200 flex flex-col items-center py-4 gap-1 shrink-0">
          <NavLink to="/" className={({ isActive }) => navClass(isActive)} title="Plans">
            <ListTodo size={22} />
          </NavLink>
          <NavLink to="/stats" className={({ isActive }) => navClass(isActive)} title="Stats">
            <BarChart3 size={22} />
          </NavLink>
          <div className="flex-1" />
          <NavLink to="/settings" className={({ isActive }) => navClass(isActive)} title="Settings">
            <Settings size={22} />
          </NavLink>
        </nav>
        <main className="flex-1 overflow-auto">
          <Routes>
            <Route path="/" element={hasToken ? <PlanList /> : <Navigate to="/settings" />} />
            <Route path="/plan/:id" element={<PlanDetail />} />
            <Route path="/stats" element={hasToken ? <Stats /> : <Navigate to="/settings" />} />
            <Route path="/settings" element={<SettingsPage onTokenSet={() => setHasToken(true)} />} />
          </Routes>
        </main>
      </div>
    </HashRouter>
  )
}
