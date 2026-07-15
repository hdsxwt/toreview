import { useState, useEffect } from 'react'
import { useParams, useNavigate } from 'react-router-dom'
import { ArrowLeft, RefreshCw, Loader2, CheckCircle2, Circle } from 'lucide-react'
import { invoke } from '@tauri-apps/api/core'
import type { PlanData, ReviewData } from '../types'

import { format, differenceInDays, isToday, isPast } from 'date-fns'

export default function PlanDetail() {
  const { id } = useParams<{ id: string }>()
  const navigate = useNavigate()
  const [plan, setPlan] = useState<PlanData | null>(null)
  const [reviews, setReviews] = useState<ReviewData[]>([])
  const [loading, setLoading] = useState(true)
  const [syncing, setSyncing] = useState(false)
  const [togglingId, setTogglingId] = useState<string | null>(null)

  useEffect(() => {
    if (!id) return
    loadPlan()
  }, [id])

  async function loadPlan() {
    if (!id) return
    const data = await invoke<{ plan: PlanData; reviews: ReviewData[] }>('get_plan', { planId: id })
    setPlan(data.plan)
    setReviews(data.reviews)
    setLoading(false)
  }

  async function handleSync() {
    if (!id) return
    setSyncing(true)
    const updated = await invoke<ReviewData[]>('sync_plan', { planId: id })
    setReviews(updated)
    setSyncing(false)
  }

  async function handleToggle(reviewId: string) {
    setTogglingId(reviewId)
    await invoke('toggle_review', { reviewId })
    if (id) {
      const updated = await invoke<ReviewData[]>('sync_plan', { planId: id })
      setReviews(updated)
    }
    setTogglingId(null)
  }

  if (loading || !plan) {
    return (
      <div className="flex items-center justify-center h-full">
        <Loader2 size={32} className="animate-spin text-gray-400 dark:text-gray-600" />
      </div>
    )
  }

  const completed = reviews.filter(r => r.completed).length
  const progressPct = reviews.length > 0 ? Math.round((completed / reviews.length) * 100) : 0

  return (
    <div className="max-w-2xl mx-auto py-8 px-6">
      <div className="flex items-center gap-3 mb-6">
        <button onClick={() => navigate('/')} className="p-2 text-gray-400 dark:text-gray-500 hover:text-gray-600 dark:hover:text-gray-300 hover:bg-gray-100 dark:hover:bg-gray-800 rounded-lg">
          <ArrowLeft size={20} />
        </button>
        <div className="flex-1">
          <h1 className="text-xl font-bold dark:text-gray-100">{plan.name}</h1>
          {plan.description && <p className="text-sm text-gray-500 dark:text-gray-400 mt-0.5">{plan.description}</p>}
        </div>
        <button onClick={handleSync} disabled={syncing}
          className="flex items-center gap-1.5 px-3 py-1.5 text-xs text-gray-500 dark:text-gray-300 border border-gray-200 dark:border-gray-600 rounded-lg hover:bg-gray-50 dark:hover:bg-gray-800 disabled:opacity-50">
          <RefreshCw size={13} className={syncing ? 'animate-spin' : ''} />
          Sync
        </button>
      </div>

      <div className="flex items-center gap-4 mb-6 text-sm text-gray-500 dark:text-gray-400">
        <span>Start: {plan.start_date}</span>
        {plan.tags && (
          <div className="flex gap-1">
            {plan.tags.split(',').map((t, i) => (
              <span key={i} className="text-xs bg-gray-100 dark:bg-gray-700 text-gray-500 dark:text-gray-400 px-2 py-0.5 rounded-full">{t.trim()}</span>
            ))}
          </div>
        )}
      </div>

      <div className="mb-6">
        <div className="flex justify-between text-sm text-gray-500 dark:text-gray-400 mb-1.5">
          <span>Progress</span>
          <span>{completed}/{reviews.length} ({progressPct}%)</span>
        </div>
        <div className="h-2 bg-gray-100 dark:bg-gray-700 rounded-full overflow-hidden">
          <div
            className="h-full bg-blue-500 rounded-full transition-all duration-500"
            style={{ width: `${progressPct}%` }}
          />
        </div>
      </div>

      <div className="space-y-2">
        {reviews.map(review => {
          const date = new Date(review.review_date + 'T00:00:00')
          const daysLeft = differenceInDays(date, new Date())
          let statusColor = 'text-gray-400'
          let statusText = ''
          if (review.completed) {
            statusColor = 'text-green-600 dark:text-green-400'
            statusText = 'Done'
          } else if (isToday(date)) {
            statusColor = 'text-blue-600 dark:text-blue-400'
            statusText = 'Today'
          } else if (isPast(date)) {
            statusColor = 'text-red-500 dark:text-red-400'
            statusText = `${Math.abs(daysLeft)}d overdue`
          } else {
            statusColor = 'text-gray-500 dark:text-gray-400'
            statusText = `in ${daysLeft}d`
          }

          const rowClass = review.completed
            ? 'bg-green-50 dark:bg-green-900/20 border-green-200 dark:border-green-800'
            : isPast(date) && !review.completed
            ? 'bg-red-50 dark:bg-red-900/20 border-red-200 dark:border-red-800'
            : 'bg-white dark:bg-gray-800 border-gray-200 dark:border-gray-700'

          return (
            <div key={review.id} className={`flex items-center gap-3 p-3 rounded-lg border transition-colors ${rowClass}`}>
              <button onClick={() => handleToggle(review.id)} disabled={togglingId === review.id} className="shrink-0">
                {togglingId === review.id ? (
                  <Loader2 size={20} className="animate-spin text-gray-400" />
                ) : review.completed ? (
                  <CheckCircle2 size={20} className="text-green-500" />
                ) : (
                  <Circle size={20} className="text-gray-300 dark:text-gray-600 hover:text-blue-500 dark:hover:text-blue-400 transition-colors" />
                )}
              </button>
              <div className="flex-1">
                <span className={`text-sm font-medium ${review.completed ? 'text-green-700 dark:text-green-400 line-through' : 'text-gray-800 dark:text-gray-200'}`}>
                  Day {review.day_number} - {format(date, 'MMM d, yyyy')}
                </span>
              </div>
              <span className={`text-xs font-medium ${statusColor}`}>{statusText}</span>
            </div>
          )
        })}
      </div>
    </div>
  )
}
