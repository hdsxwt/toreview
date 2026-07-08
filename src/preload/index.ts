import { contextBridge, ipcRenderer } from 'electron'

const api = {
  validateToken: (token: string): Promise<{ success: boolean; error?: string }> =>
    ipcRenderer.invoke('todoist:validate-token', token),
  getProjects: (): Promise<{ id: string; name: string }[]> =>
    ipcRenderer.invoke('todoist:get-projects'),
  getToken: (): Promise<string> =>
    ipcRenderer.invoke('settings:get-token'),
  getDefaultProject: (): Promise<string> =>
    ipcRenderer.invoke('settings:get-default-project'),
  setDefaultProject: (projectId: string): Promise<void> =>
    ipcRenderer.invoke('settings:set-default-project', projectId),

  createPlan: (data: {
    name: string; description: string; startDate: string
    priority: number; tags: string; projectId: string
  }): Promise<{ id: string }> =>
    ipcRenderer.invoke('plan:create', data),
  listPlans: (): Promise<PlanListItem[]> =>
    ipcRenderer.invoke('plan:list'),
  getPlan: (planId: string): Promise<{ plan: PlanData; reviews: ReviewData[] }> =>
    ipcRenderer.invoke('plan:get', planId),
  updatePlan: (data: {
    id: string; name: string; description: string; startDate: string
    priority: number; tags: string; projectId: string
  }): Promise<{ success: boolean }> =>
    ipcRenderer.invoke('plan:update', data),
  deletePlan: (planId: string): Promise<{ success: boolean }> =>
    ipcRenderer.invoke('plan:delete', planId),
  syncPlan: (planId: string): Promise<ReviewData[]> =>
    ipcRenderer.invoke('plan:sync', planId),
  toggleReview: (reviewId: string): Promise<{ success: boolean }> =>
    ipcRenderer.invoke('plan:toggle-review', reviewId),
  getStats: (): Promise<StatsData> =>
    ipcRenderer.invoke('stats:get')
}

export interface PlanListItem {
  id: string; name: string; description: string; start_date: string
  priority: number; tags: string; project_id: string; parent_task_id: string
  total_reviews: number; completed_reviews: number
  created_at: string; updated_at: string
}

export interface PlanData {
  id: string; name: string; description: string; start_date: string
  priority: number; tags: string; project_id: string; parent_task_id: string
  created_at: string; updated_at: string
}

export interface ReviewData {
  id: string; plan_id: string; day_number: number
  review_date: string; subtask_id: string; completed: number
}

export interface StatsData {
  totalReviews: number; completedReviews: number; upcomingWeek: number
  plans: PlanListItem[]
}

contextBridge.exposeInMainWorld('api', api)

export type ApiType = typeof api
