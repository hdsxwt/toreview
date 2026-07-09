export interface PlanListItem {
  id: string
  name: string
  description: string
  start_date: string
  priority: number
  tags: string
  project_id: string
  parent_task_id: string
  total_reviews: number
  completed_reviews: number
  created_at: string
  updated_at: string
}

export interface PlanData {
  id: string
  name: string
  description: string
  start_date: string
  priority: number
  tags: string
  project_id: string
  parent_task_id: string
  created_at: string
  updated_at: string
}

export interface ReviewData {
  id: string
  plan_id: string
  day_number: number
  review_date: string
  subtask_id: string
  completed: number
}

export interface StatsData {
  totalReviews: number
  completedReviews: number
  upcomingWeek: number
  plans: PlanListItem[]
}
