import { useState, useEffect, useCallback } from 'react'
import { useNavigate } from 'react-router-dom'
import { Plus, Pencil, Trash2, Search, Loader2, RefreshCw } from 'lucide-react'
import { invoke } from '@tauri-apps/api/core'
import type { PlanListItem } from '../types'

import PlanForm from '../components/PlanForm'

const PRIORITY_COLORS: Record<number, string> = {
  1: 'bg-red-500',
  2: 'bg-orange-500',
  3: 'bg-blue-500',
  4: 'bg-gray-300'
}

const PRIORITY_LABELS: Record<number, string> = {
  1: 'P1',
  2: 'P2',
  3: 'P3',
  4: 'P4'
}

export default function PlanList() {
  const [plans, setPlans] = useState<PlanListItem[]>([])
  const [loading, setLoading] = useState(true)
  const [search, setSearch] = useState('')
  const [showForm, setShowForm] = useState(false)
  const [editingPlan, setEditingPlan] = useState<PlanListItem | null>(null)
  const [deletingId, setDeletingId] = useState<string | null>(null)
  const [syncing, setSyncing] = useState(false)
  const navigate = useNavigate()

  const loadPlans = useCallback(async () => {
    const p = await invoke<PlanListItem[]>('list_plans')
    setPlans(p)
    setLoading(false)
  }, [])

  useEffect(() => { loadPlans() }, [loadPlans])

  const filtered = plans.filter(p =>
    p.total_reviews === 0 || p.completed_reviews < p.total_reviews
  ).filter(p =>
    p.name.toLowerCase().includes(search.toLowerCase()) ||
    p.tags.toLowerCase().includes(search.toLowerCase())
  )

  async function handleDelete(id: string) {
    setDeletingId(id)
    await invoke('delete_plan', { planId: id })
    setDeletingId(null)
    loadPlans()
  }

  function handleEdit(plan: PlanListItem) {
    setEditingPlan(plan)
    setShowForm(true)
  }

  function handleFormClose() {
    setShowForm(false)
    setEditingPlan(null)
    loadPlans()
  }

  async function handleSyncAll() {
    setSyncing(true)
    const updated = await invoke<PlanListItem[]>('sync_all_plans')
    setPlans(updated)
    setSyncing(false)
  }

  if (loading) {
    return (
      <div className="flex items-center justify-center h-full">
        <Loader2 size={32} className="animate-spin text-gray-400 dark:text-gray-600" />
      </div>
    )
  }

  return (
    <div className="max-w-3xl mx-auto py-8 px-6">
      <div className="flex items-center justify-between mb-6">
        <h1 className="text-2xl font-bold dark:text-gray-100">Review Plans</h1>
        <div className="flex items-center gap-2">
          <button
            onClick={handleSyncAll}
            disabled={syncing}
            className="flex items-center gap-2 px-4 py-2 text-sm text-gray-600 dark:text-gray-300 border border-gray-200 dark:border-gray-600 rounded-lg hover:bg-gray-50 dark:hover:bg-gray-800 disabled:opacity-50"
            title="Sync all plans from Todoist"
          >
            <RefreshCw size={16} className={syncing ? 'animate-spin' : ''} />
            Sync All
          </button>
          <button
            onClick={() => { setEditingPlan(null); setShowForm(true) }}
            className="flex items-center gap-2 px-4 py-2 bg-blue-600 text-white text-sm rounded-lg hover:bg-blue-700"
          >
            <Plus size={16} /> New Plan
          </button>
        </div>
      </div>

      {plans.length > 0 && (
        <div className="relative mb-6">
          <Search size={16} className="absolute left-3 top-1/2 -translate-y-1/2 text-gray-400 dark:text-gray-500" />
          <input
            type="text"
            value={search}
            onChange={e => setSearch(e.target.value)}
            placeholder="Search plans..."
            className="w-full pl-10 pr-4 py-2 border border-gray-200 dark:border-gray-600 dark:bg-gray-800 dark:text-gray-100 dark:placeholder:text-gray-500 rounded-lg text-sm focus:outline-none focus:ring-2 focus:ring-blue-500"
          />
        </div>
      )}

      {filtered.length === 0 && !loading && (
        <div className="text-center py-16 text-gray-400 dark:text-gray-500">
          {plans.length === 0
            ? 'No review plans yet. Create your first one!'
            : 'No plans match your search.'}
        </div>
      )}

      <div className="space-y-3">
        {filtered.map(plan => {
          const pct = plan.total_reviews > 0 ? Math.round((plan.completed_reviews / plan.total_reviews) * 100) : 0
          const colorClass = PRIORITY_COLORS[plan.priority] || 'bg-gray-300'
          return (
            <div
              key={plan.id}
              onClick={() => navigate(`/plan/${plan.id}`)}
              className="bg-white dark:bg-gray-800 rounded-lg border border-gray-200 dark:border-gray-700 p-4 hover:border-blue-300 dark:hover:border-blue-600 hover:shadow-sm transition-all cursor-pointer"
            >
              <div className="flex items-start justify-between">
                <div className="flex-1 min-w-0">
                  <div className="flex items-center gap-2 mb-1">
                    <span className={`w-2.5 h-2.5 rounded-full shrink-0 ${colorClass}`} />
                    <span className="text-xs font-medium text-gray-400 dark:text-gray-500">{PRIORITY_LABELS[plan.priority]}</span>
                    <h3 className="font-semibold text-gray-900 dark:text-gray-100 truncate">{plan.name}</h3>
                  </div>
                  {plan.tags && (
                    <div className="flex gap-1 mb-2">
                      {plan.tags.split(',').map((t, i) => (
                        <span key={i} className="text-xs bg-gray-100 dark:bg-gray-700 text-gray-500 dark:text-gray-400 px-2 py-0.5 rounded-full">{t.trim()}</span>
                      ))}
                    </div>
                  )}
                  <div className="flex items-center gap-4 text-xs text-gray-400 dark:text-gray-500">
                    <span>Start: {plan.start_date}</span>
                    <span>{plan.completed_reviews}/{plan.total_reviews} done</span>
                  </div>
                </div>
                <div className="flex items-center gap-1 ml-3" onClick={e => e.stopPropagation()}>
                  <button onClick={() => handleEdit(plan)}
                    className="p-2 text-gray-400 dark:text-gray-500 hover:text-blue-600 dark:hover:text-blue-400 hover:bg-blue-50 dark:hover:bg-blue-900/30 rounded-lg transition-colors" title="Edit">
                    <Pencil size={15} />
                  </button>
                  <button onClick={() => handleDelete(plan.id)} disabled={deletingId === plan.id}
                    className="p-2 text-gray-400 dark:text-gray-500 hover:text-red-600 hover:bg-red-50 dark:hover:bg-red-900/30 rounded-lg transition-colors disabled:opacity-50" title="Delete">
                    {deletingId === plan.id ? <Loader2 size={15} className="animate-spin" /> : <Trash2 size={15} />}
                  </button>
                </div>
              </div>
              <div className="mt-3">
                <div className="h-1.5 bg-gray-100 dark:bg-gray-700 rounded-full overflow-hidden">
                  <div
                    className={`h-full rounded-full transition-all duration-500 ${pct === 100 ? 'bg-green-500' : 'bg-blue-500'}`}
                    style={{ width: `${pct}%` }}
                  />
                </div>
              </div>
            </div>
          )
        })}
      </div>

      {showForm && (
        <PlanForm
          plan={editingPlan ? {
            id: editingPlan.id,
            name: editingPlan.name,
            description: editingPlan.description,
            startDate: editingPlan.start_date,
            priority: editingPlan.priority,
            tags: editingPlan.tags,
            projectId: editingPlan.project_id
          } : null}
          onClose={handleFormClose}
        />
      )}
    </div>
  )
}
