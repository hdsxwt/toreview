import { describe, it, expect } from 'vitest'
import type { PlanListItem, PlanData, ReviewData, StatsData } from '../types'

describe('PlanListItem interface', () => {
  const plan: PlanListItem = {
    id: 'plan-1',
    name: 'Math Review',
    description: 'Calculus chapter 3',
    start_date: '2026-01-01',
    priority: 2,
    tags: 'math, exam',
    project_id: 'proj-1',
    parent_task_id: 'pt-1',
    total_reviews: 6,
    completed_reviews: 3,
    created_at: '2026-01-01T00:00:00Z',
    updated_at: '2026-01-01T00:00:00Z',
  }

  it('has correct shape', () => {
    expect(plan.id).toBe('plan-1')
    expect(plan.name).toBe('Math Review')
    expect(plan.priority).toBe(2)
    expect(plan.total_reviews).toBe(6)
    expect(plan.completed_reviews).toBe(3)
  })

  it('progress calculation works', () => {
    const pct = plan.total_reviews > 0 ? Math.round((plan.completed_reviews / plan.total_reviews) * 100) : 0
    expect(pct).toBe(50)
  })

  it('zero reviews avoids division by zero', () => {
    const emptyPlan: PlanListItem = { ...plan, total_reviews: 0, completed_reviews: 0 }
    const pct = emptyPlan.total_reviews > 0 ? Math.round((emptyPlan.completed_reviews / emptyPlan.total_reviews) * 100) : 0
    expect(pct).toBe(0)
  })
})

describe('ReviewData interface', () => {
  it('has correct completed states', () => {
    const completed: ReviewData = {
      id: 'r1', plan_id: 'p1', day_number: 1,
      review_date: '2026-01-02', subtask_id: 'sub-1', completed: 1,
    }
    const incomplete: ReviewData = {
      id: 'r2', plan_id: 'p1', day_number: 2,
      review_date: '2026-01-03', subtask_id: '', completed: 0,
    }
    expect(completed.completed).toBe(1)
    expect(incomplete.completed).toBe(0)
    expect(incomplete.subtask_id).toBe('')
  })
})

describe('StatsData interface', () => {
  it('calculates completion correctly', () => {
    const stats: StatsData = {
      totalReviews: 12,
      completedReviews: 6,
      upcomingWeek: 4,
      plans: [],
    }
    expect(stats.totalReviews).toBe(12)
    expect(stats.completedReviews).toBe(6)
    expect(stats.completedReviews / stats.totalReviews).toBe(0.5)
  })
})

describe('PlanData interface', () => {
  it('is a subset of PlanListItem', () => {
    const data: PlanData = {
      id: 'p1', name: 'Test', description: '',
      start_date: '2026-01-01', priority: 4, tags: '',
      project_id: '', parent_task_id: '',
      created_at: '', updated_at: '',
    }
    expect(data.priority).toBe(4)
    expect(data.id).toBe('p1')
  })
})
