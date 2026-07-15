import { useState, useEffect, useCallback } from 'react'
import { useNavigate } from 'react-router-dom'
import { invoke } from '@tauri-apps/api/core'
import { Loader2, ArrowRight } from 'lucide-react'
import type { PlanListItem } from '../types'

const PRIORITY_COLORS: Record<number, string> = {
  1: 'bg-red-500',
  2: 'bg-orange-500',
  3: 'bg-blue-500',
  4: 'bg-gray-300 dark:bg-gray-600'
}

export default function History() {
  const [plans, setPlans] = useState<PlanListItem[]>([])
  const [loading, setLoading] = useState(true)
  const navigate = useNavigate()

  useEffect(() => {
    invoke<PlanListItem[]>('list_plans').then(p => {
      setPlans(p.filter(p => p.total_reviews > 0 && p.completed_reviews === p.total_reviews))
      setLoading(false)
    })
  }, [])

  if (loading) {
    return (
      <div className="flex items-center justify-center h-full">
        <Loader2 size={32} className="animate-spin text-gray-400 dark:text-gray-600" />
      </div>
    )
  }

  return (
    <div className="max-w-3xl mx-auto py-8 px-6">
      <h1 className="text-2xl font-bold mb-6 dark:text-gray-100">History</h1>

      {plans.length === 0 ? (
        <div className="text-center py-16 text-gray-400 dark:text-gray-500">
          <ArchiveIcon size={48} className="mx-auto mb-3 opacity-30" />
          <p>No completed plans yet.</p>
          <p className="text-xs mt-1">Fully finished review plans will appear here.</p>
        </div>
      ) : (
        <div className="space-y-3">
          {plans.map(plan => {
            const colorClass = PRIORITY_COLORS[plan.priority] || 'bg-gray-300'
            return (
              <div
                key={plan.id}
                onClick={() => navigate(`/plan/${plan.id}`)}
                className="bg-white dark:bg-gray-800 rounded-lg border border-gray-200 dark:border-gray-700 p-4 hover:border-green-300 dark:hover:border-green-700 hover:shadow-sm transition-all cursor-pointer"
              >
                <div className="flex items-center justify-between">
                  <div className="flex items-center gap-2 min-w-0">
                    <span className={`w-2.5 h-2.5 rounded-full shrink-0 ${colorClass}`} />
                    <div>
                      <h3 className="font-semibold text-gray-900 dark:text-gray-100 truncate">{plan.name}</h3>
                      <p className="text-xs text-gray-400 dark:text-gray-500">Start: {plan.start_date}</p>
                    </div>
                  </div>
                  <div className="flex items-center gap-2 shrink-0">
                    <span className="text-xs text-green-600 dark:text-green-400 font-medium">Complete</span>
                    <ArrowRight size={16} className="text-gray-300 dark:text-gray-600" />
                  </div>
                </div>
                {plan.tags && (
                  <div className="flex gap-1 mt-2 ml-7">
                    {plan.tags.split(',').map((t, i) => (
                      <span key={i} className="text-xs bg-gray-100 dark:bg-gray-700 text-gray-500 dark:text-gray-400 px-2 py-0.5 rounded-full">{t.trim()}</span>
                    ))}
                  </div>
                )}
              </div>
            )
          })}
        </div>
      )}
    </div>
  )
}

function ArchiveIcon({ size, className }: { size: number; className?: string }) {
  return (
    <svg width={size} height={size} viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.5" strokeLinecap="round" strokeLinejoin="round" className={className}>
      <rect x="2" y="3" width="20" height="5" rx="1" />
      <path d="M4 8v10a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8" />
      <path d="M10 12h4" />
    </svg>
  )
}
