import { useState, useEffect } from 'react'
import { CheckCircle, XCircle, Loader2 } from 'lucide-react'
import { invoke } from '@tauri-apps/api/core'

export default function SettingsPage({ onTokenSet }: { onTokenSet: () => void }) {
  const [token, setToken] = useState('')
  const [validating, setValidating] = useState(false)
  const [valid, setValid] = useState<boolean | null>(null)
  const [error, setError] = useState('')
  const [projects, setProjects] = useState<{ id: string; name: string }[]>([])
  const [defaultProject, setDefaultProject] = useState('')

  useEffect(() => {
    invoke<string>('get_token').then(t => {
      if (t) {
        setToken(t)
        setValid(true)
        loadProjects()
        invoke<string>('get_default_project').then(setDefaultProject)
      }
    })
  }, [])

  async function loadProjects() {
    try {
      const p = await invoke<{ id: string; name: string }[]>('get_projects')
      setProjects(p.filter((p: { name: string }) => p.name !== 'Inbox'))
    } catch { /* ignore */ }
  }

  async function handleValidate() {
    setValidating(true)
    setError('')
    const result = await invoke<{ success: boolean; error?: string }>('validate_token', { token: token.trim() })
    setValidating(false)
    if (result.success) {
      setValid(true)
      onTokenSet()
      loadProjects()
    } else {
      setValid(false)
      setError(result.error || 'Invalid token')
    }
  }

  async function handleProjectChange(projectId: string) {
    setDefaultProject(projectId)
    await invoke('set_default_project', { projectId })
  }

  return (
    <div className="max-w-lg mx-auto py-12 px-6">
      <h1 className="text-2xl font-bold mb-8 dark:text-gray-100">Settings</h1>
      <div className="space-y-6">
        <div>
          <label className="block text-sm font-medium text-gray-700 dark:text-gray-300 mb-2">Todoist API Token</label>
          <div className="flex gap-2">
            <input type="password" value={token} onChange={e => { setToken(e.target.value); setValid(null) }}
              placeholder="Paste your Todoist API token..."
              className="flex-1 px-3 py-2 border border-gray-300 dark:border-gray-600 dark:bg-gray-800 dark:text-gray-100 rounded-lg text-sm focus:outline-none focus:ring-2 focus:ring-blue-500 focus:border-transparent" />
            <button onClick={handleValidate} disabled={validating || !token.trim()}
              className="px-4 py-2 bg-blue-600 text-white text-sm rounded-lg hover:bg-blue-700 disabled:opacity-50 disabled:cursor-not-allowed flex items-center gap-2">
              {validating && <Loader2 size={14} className="animate-spin" />} Validate
            </button>
          </div>
          {valid === true && <p className="mt-2 text-sm text-green-600 dark:text-green-400 flex items-center gap-1"><CheckCircle size={14} /> Token valid</p>}
          {valid === false && <p className="mt-2 text-sm text-red-600 dark:text-red-400 flex items-center gap-1"><XCircle size={14} /> {error}</p>}
          <p className="mt-2 text-xs text-gray-400 dark:text-gray-500">Get your token at todoist.com &rarr; Settings &rarr; Integrations &rarr; Developer</p>
        </div>
        {valid && projects.length > 0 && (
          <div>
            <label className="block text-sm font-medium text-gray-700 dark:text-gray-300 mb-2">Default Project</label>
            <select value={defaultProject} onChange={e => handleProjectChange(e.target.value)}
              className="w-full px-3 py-2 border border-gray-300 dark:border-gray-600 dark:bg-gray-800 dark:text-gray-100 rounded-lg text-sm focus:outline-none focus:ring-2 focus:ring-blue-500">
              <option value="">-- Inbox --</option>
              {projects.map(p => <option key={p.id} value={p.id}>{p.name}</option>)}
            </select>
          </div>
        )}
      </div>
    </div>
  )
}
