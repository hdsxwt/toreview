import { useState, useEffect } from 'react'
import { X, Loader2, Inbox } from 'lucide-react'
import { invoke } from '@tauri-apps/api/core'
import type { PlanListItem } from '../types'

interface FormData {
  name: string
  description: string
  startDate: string
  priority: number
  tags: string
  projectId: string
}

interface InboxTaskItem {
  id: string
  content: string
  description: string
  priority: number
  tags: string
}

interface Props {
  plan: ({ id: string } & FormData) | null
  onClose: () => void
}

export default function PlanForm({ plan, onClose }: Props) {
  const [name, setName] = useState('')
  const [description, setDescription] = useState('')
  const [startDate, setStartDate] = useState(new Date().toISOString().split('T')[0])
  const [priority, setPriority] = useState(4)
  const [tags, setTags] = useState('')
  const [projectId, setProjectId] = useState('')
  const [projects, setProjects] = useState<{ id: string; name: string }[]>([])
  const [saving, setSaving] = useState(false)
  const [error, setError] = useState('')
  const [inboxTasks, setInboxTasks] = useState<InboxTaskItem[]>([])
  const [loadingInbox, setLoadingInbox] = useState(false)
  const [showInboxPicker, setShowInboxPicker] = useState(false)

  useEffect(() => {
    if (plan) {
      setName(plan.name)
      setDescription(plan.description)
      setStartDate(plan.startDate)
      setPriority(plan.priority)
      setTags(plan.tags)
      setProjectId(plan.projectId)
    } else {
      invoke<string>('get_default_project').then(setProjectId)
    }
    invoke<{ id: string; name: string }[]>('get_projects').then(ps => setProjects(ps.filter(p => p.name !== 'Inbox'))).catch(() => {})
  }, [plan])

  async function loadInboxTasks() {
    setLoadingInbox(true)
    try {
      const tasks = await invoke<InboxTaskItem[]>('get_inbox_tasks')
      setInboxTasks(tasks)
      setShowInboxPicker(true)
    } catch (e) {
      setError('Failed to load Inbox tasks')
    }
    setLoadingInbox(false)
  }

  function selectInboxTask(task: InboxTaskItem) {
    setName(task.content)
    setDescription(task.description || '')
    setPriority(task.priority || 4)
    setTags(task.tags || '')
    setShowInboxPicker(false)
  }

  async function handleSubmit(e: React.FormEvent) {
    e.preventDefault()
    if (!name.trim()) { setError('Name is required'); return }
    setSaving(true)
    setError('')
    try {
      if (plan) {
        await invoke('update_plan', { data: { id: plan.id, name: name.trim(), description: description.trim(), startDate, priority, tags: tags.trim(), projectId } })
      } else {
        await invoke('create_plan', { data: { name: name.trim(), description: description.trim(), startDate, priority, tags: tags.trim(), projectId } })
      }
      onClose()
    } catch (err) {
      setError(String(err))
    }
    setSaving(false)
  }

  return (
    <div className="fixed inset-0 bg-black/30 dark:bg-black/50 flex items-center justify-center z-50" onClick={onClose}>
      <div className="bg-white dark:bg-gray-800 rounded-xl shadow-xl w-full max-w-md mx-4 p-6" onClick={e => e.stopPropagation()}>
        <div className="flex items-center justify-between mb-5">
          <h2 className="text-lg font-semibold dark:text-gray-100">{plan ? 'Edit Plan' : 'New Plan'}</h2>
          <button onClick={onClose} className="p-1 text-gray-400 dark:text-gray-500 hover:text-gray-600 dark:hover:text-gray-300 rounded"><X size={20} /></button>
        </div>

        <form onSubmit={handleSubmit} className="space-y-4">
          <div>
            <div className="flex items-center justify-between mb-1">
              <label className="text-sm font-medium text-gray-700 dark:text-gray-300">Name *</label>
              {!plan && (
                <button type="button" onClick={loadInboxTasks} disabled={loadingInbox}
                  className="flex items-center gap-1 text-xs text-blue-600 dark:text-blue-400 hover:text-blue-700 dark:hover:text-blue-300">
                  {loadingInbox ? <Loader2 size={12} className="animate-spin" /> : <Inbox size={12} />}
                  From Inbox
                </button>
              )}
            </div>
            <input type="text" value={name} onChange={e => setName(e.target.value)}
              placeholder="e.g. Review Calculus Chapter 3"
              className="w-full px-3 py-2 border border-gray-300 dark:border-gray-600 dark:bg-gray-700 dark:text-gray-100 rounded-lg text-sm focus:outline-none focus:ring-2 focus:ring-blue-500" autoFocus />
          </div>

          <div>
            <label className="block text-sm font-medium text-gray-700 dark:text-gray-300 mb-1">Description</label>
            <textarea value={description} onChange={e => setDescription(e.target.value)} rows={2}
              className="w-full px-3 py-2 border border-gray-300 dark:border-gray-600 dark:bg-gray-700 dark:text-gray-100 rounded-lg text-sm focus:outline-none focus:ring-2 focus:ring-blue-500 resize-none" />
          </div>

          <div className="grid grid-cols-2 gap-3">
            <div>
              <label className="block text-sm font-medium text-gray-700 dark:text-gray-300 mb-1">Start Date</label>
              <input type="date" value={startDate} onChange={e => setStartDate(e.target.value)}
                className="w-full px-3 py-2 border border-gray-300 dark:border-gray-600 dark:bg-gray-700 dark:text-gray-100 rounded-lg text-sm focus:outline-none focus:ring-2 focus:ring-blue-500" />
            </div>
            <div>
              <label className="block text-sm font-medium text-gray-700 dark:text-gray-300 mb-1">Priority</label>
              <div className="flex gap-1">
                {[1, 2, 3, 4].map(p => (
                  <button key={p} type="button" onClick={() => setPriority(p)}
                    className={`flex-1 py-2 text-xs font-medium rounded-lg border transition-colors ${
                      priority === p ? 'border-blue-500 bg-blue-50 dark:bg-blue-900/30 text-blue-700 dark:text-blue-400' : 'border-gray-200 dark:border-gray-600 text-gray-500 dark:text-gray-400 hover:border-gray-300 dark:hover:border-gray-500'
                    }`}>
                    P{p}
                  </button>
                ))}
              </div>
            </div>
          </div>

          <div>
            <label className="block text-sm font-medium text-gray-700 dark:text-gray-300 mb-1">Tags</label>
            <input type="text" value={tags} onChange={e => setTags(e.target.value)}
              placeholder="comma separated, e.g. math, exam"
              className="w-full px-3 py-2 border border-gray-300 dark:border-gray-600 dark:bg-gray-700 dark:text-gray-100 rounded-lg text-sm focus:outline-none focus:ring-2 focus:ring-blue-500" />
          </div>

          <div>
            <label className="block text-sm font-medium text-gray-700 dark:text-gray-300 mb-1">Project</label>
            <select value={projectId} onChange={e => setProjectId(e.target.value)}
              className="w-full px-3 py-2 border border-gray-300 dark:border-gray-600 dark:bg-gray-700 dark:text-gray-100 rounded-lg text-sm focus:outline-none focus:ring-2 focus:ring-blue-500">
              <option value="">-- Inbox --</option>
              {projects.map(p => <option key={p.id} value={p.id}>{p.name}</option>)}
            </select>
          </div>

          {error && <p className="text-sm text-red-500 dark:text-red-400">{error}</p>}

          <div className="flex gap-2 pt-2">
            <button type="button" onClick={onClose} className="flex-1 py-2 text-sm text-gray-600 dark:text-gray-300 border border-gray-200 dark:border-gray-600 rounded-lg hover:bg-gray-50 dark:hover:bg-gray-700">
              Cancel
            </button>
            <button type="submit" disabled={saving} className="flex-1 py-2 text-sm bg-blue-600 text-white rounded-lg hover:bg-blue-700 disabled:opacity-50 flex items-center justify-center gap-2">
              {saving && <Loader2 size={14} className="animate-spin" />}
              {plan ? 'Save' : 'Create'}
            </button>
          </div>
        </form>
      </div>

      {showInboxPicker && (
        <div className="fixed inset-0 bg-black/40 dark:bg-black/60 flex items-center justify-center z-[60]" onClick={() => setShowInboxPicker(false)}>
          <div className="bg-white dark:bg-gray-800 rounded-xl shadow-xl w-full max-w-sm mx-4 p-5 max-h-80 flex flex-col" onClick={e => e.stopPropagation()}>
            <div className="flex items-center justify-between mb-3">
              <h3 className="text-sm font-semibold dark:text-gray-100">Select Inbox Task</h3>
              <button onClick={() => setShowInboxPicker(false)} className="p-1 text-gray-400 dark:text-gray-500 hover:text-gray-600 dark:hover:text-gray-300 rounded"><X size={18} /></button>
            </div>
            {inboxTasks.length === 0 ? (
              <p className="text-sm text-gray-400 dark:text-gray-500 text-center py-8">No tasks in Inbox</p>
            ) : (
              <div className="overflow-y-auto flex-1 space-y-1">
                {inboxTasks.map(task => (
                  <button key={task.id} type="button" onClick={() => selectInboxTask(task)}
                    className="w-full text-left px-3 py-2 rounded-lg text-sm text-gray-700 dark:text-gray-200 hover:bg-blue-50 dark:hover:bg-blue-900/30 truncate block">
                    {task.content}
                  </button>
                ))}
              </div>
            )}
          </div>
        </div>
      )}
    </div>
  )
}
