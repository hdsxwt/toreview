import { useState, useEffect } from 'react'
import { PieChart, Pie, Cell, ResponsiveContainer, Tooltip } from 'recharts'
import { invoke } from '@tauri-apps/api/core'
import type { StatsData } from '../types'
import { Loader2 } from 'lucide-react'


const PRIORITY_COLORS: Record<number, string> = { 1: '#ef4444', 2: '#f97316', 3: '#3b82f6', 4: '#9ca3af' }

export default function Stats() {
  const [stats, setStats] = useState<StatsData | null>(null)
  const [loading, setLoading] = useState(true)

  useEffect(() => {
    invoke<StatsData>('get_stats').then(s => {
      setStats(s)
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

  if (!stats) return null

  const overallPct = stats.totalReviews > 0 ? Math.round((stats.completedReviews / stats.totalReviews) * 100) : 0
  const pieData = [
    { name: 'Completed', value: stats.completedReviews, color: '#22c55e' },
    { name: 'Remaining', value: stats.totalReviews - stats.completedReviews, color: '#374151' }
  ]

  return (
    <div className="max-w-3xl mx-auto py-8 px-6">
      <h1 className="text-2xl font-bold mb-8 dark:text-gray-100">Statistics</h1>

      <div className="grid grid-cols-3 gap-4 mb-8">
        <div className="bg-white dark:bg-gray-800 rounded-xl border border-gray-200 dark:border-gray-700 p-5 text-center">
          <p className="text-3xl font-bold text-gray-900 dark:text-gray-100">{stats.totalReviews}</p>
          <p className="text-xs text-gray-500 dark:text-gray-400 mt-1">Total Reviews</p>
        </div>
        <div className="bg-white dark:bg-gray-800 rounded-xl border border-gray-200 dark:border-gray-700 p-5 text-center">
          <p className="text-3xl font-bold text-green-600 dark:text-green-400">{stats.completedReviews}</p>
          <p className="text-xs text-gray-500 dark:text-gray-400 mt-1">Completed</p>
        </div>
        <div className="bg-white dark:bg-gray-800 rounded-xl border border-gray-200 dark:border-gray-700 p-5 text-center">
          <p className="text-3xl font-bold text-blue-600 dark:text-blue-400">{stats.upcomingWeek}</p>
          <p className="text-xs text-gray-500 dark:text-gray-400 mt-1">Next 7 Days</p>
        </div>
      </div>

      {stats.totalReviews > 0 && (
        <div className="bg-white dark:bg-gray-800 rounded-xl border border-gray-200 dark:border-gray-700 p-6 mb-8">
          <h2 className="text-sm font-semibold text-gray-700 dark:text-gray-300 mb-4">Overall Completion</h2>
          <div className="flex items-center gap-8">
            <div className="w-36 h-36">
              <ResponsiveContainer width="100%" height="100%">
                <PieChart>
                  <Pie data={pieData} dataKey="value" innerRadius={38} outerRadius={58} paddingAngle={2}>
                    {pieData.map((entry, i) => (
                      <Cell key={i} fill={entry.color} stroke="none" />
                    ))}
                  </Pie>
                  <Tooltip />
                </PieChart>
              </ResponsiveContainer>
            </div>
            <div>
              <p className="text-4xl font-bold text-gray-900 dark:text-gray-100">{overallPct}%</p>
              <p className="text-sm text-gray-500 dark:text-gray-400">{stats.completedReviews} of {stats.totalReviews} reviews done</p>
            </div>
          </div>
        </div>
      )}

      <div className="space-y-4">
        <h2 className="text-sm font-semibold text-gray-700 dark:text-gray-300">Per Plan</h2>
        {stats.plans.map(plan => {
          const pct = plan.total_reviews > 0 ? Math.round((plan.completed_reviews / plan.total_reviews) * 100) : 0
          return (
            <div key={plan.id} className="bg-white dark:bg-gray-800 rounded-lg border border-gray-200 dark:border-gray-700 p-4">
              <div className="flex items-center gap-2 mb-2">
                <span className="w-2.5 h-2.5 rounded-full shrink-0" style={{ backgroundColor: PRIORITY_COLORS[plan.priority] || '#9ca3af' }} />
                <span className="font-medium text-sm text-gray-800 dark:text-gray-200">{plan.name}</span>
                <span className="text-xs text-gray-400 dark:text-gray-500 ml-auto">{plan.completed_reviews}/{plan.total_reviews}</span>
              </div>
              <div className="h-1.5 bg-gray-100 dark:bg-gray-700 rounded-full overflow-hidden">
                <div
                  className={`h-full rounded-full transition-all ${pct === 100 ? 'bg-green-500' : 'bg-blue-500'}`}
                  style={{ width: `${pct}%` }}
                />
              </div>
            </div>
          )
        })}
      </div>
    </div>
  )
}
