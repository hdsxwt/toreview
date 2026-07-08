import { ipcMain } from 'electron'
import { randomUUID } from 'crypto'
import { dbGet, dbAll, dbRun, getSetting, setSetting } from './database'
import * as todoist from './todoist'
import { generateReviewDates, inheritPriority } from './ebbinghaus'

function getToken(): string {
  const token = getSetting('todoist_token')
  if (!token) throw new Error('Todoist API token not configured')
  return token
}

export function registerIpcHandlers(): void {
  ipcMain.handle('todoist:validate-token', async (_e, token: string) => {
    try {
      await todoist.getProjects(token)
      setSetting('todoist_token', token)
      return { success: true }
    } catch (err) {
      return { success: false, error: String(err) }
    }
  })

  ipcMain.handle('todoist:get-projects', async () => {
    return await todoist.getProjects(getToken())
  })

  ipcMain.handle('settings:get-token', () => getSetting('todoist_token') || '')
  ipcMain.handle('settings:get-default-project', () => getSetting('default_project_id') || '')
  ipcMain.handle('settings:set-default-project', (_e, projectId: string) => {
    setSetting('default_project_id', projectId)
  })

  ipcMain.handle('plan:create', async (_e, data: {
    name: string; description: string; startDate: string
    priority: number; tags: string; projectId: string
  }) => {
    const token = getToken()
    const planId = randomUUID()
    const reviewDates = generateReviewDates(data.startDate)
    const tagsArray = data.tags.split(',').map((t: string) => t.trim()).filter(Boolean)
    const subtaskPriority = inheritPriority(data.priority)

    const parentTask = await todoist.createTask(token, {
      content: data.name,
      description: data.description,
      project_id: data.projectId || undefined,
      priority: data.priority,
      labels: tagsArray
    })

    dbRun(
      'INSERT INTO plans (id, name, description, start_date, priority, tags, project_id, parent_task_id) VALUES (?,?,?,?,?,?,?,?)',
      [planId, data.name, data.description, data.startDate, data.priority, tagsArray.join(', '), data.projectId, parentTask.id]
    )

    for (const rd of reviewDates) {
      dbRun(
        'INSERT INTO review_tasks (id, plan_id, day_number, review_date, subtask_id, completed) VALUES (?,?,?,?,?,0)',
        [randomUUID(), planId, rd.dayNumber, rd.date, '']
      )
      const subtask = await todoist.createSubtask(token, parentTask.id, {
        content: `Review: ${data.name} (Day ${rd.dayNumber})`,
        priority: subtaskPriority,
        due_date: rd.date,
        labels: tagsArray
      })
      dbRun(
        'UPDATE review_tasks SET subtask_id = ? WHERE plan_id = ? AND day_number = ?',
        [subtask.id, planId, rd.dayNumber]
      )
    }

    return { id: planId }
  })

  ipcMain.handle('plan:list', () => {
    return dbAll(`
      SELECT p.*,
        (SELECT COUNT(*) FROM review_tasks WHERE plan_id = p.id) AS total_reviews,
        (SELECT COUNT(*) FROM review_tasks WHERE plan_id = p.id AND completed = 1) AS completed_reviews
      FROM plans p ORDER BY p.created_at DESC
    `)
  })

  ipcMain.handle('plan:get', (_e, planId: string) => {
    const plan = dbGet('SELECT * FROM plans WHERE id = ?', [planId])
    const reviews = dbAll('SELECT * FROM review_tasks WHERE plan_id = ? ORDER BY day_number', [planId])
    return { plan, reviews }
  })

  ipcMain.handle('plan:update', async (_e, data: {
    id: string; name: string; description: string; startDate: string
    priority: number; tags: string; projectId: string
  }) => {
    const token = getToken()
    const tagsArray = data.tags.split(',').map((t: string) => t.trim()).filter(Boolean)
    const subtaskPriority = inheritPriority(data.priority)

    const plan = dbGet<{ parent_task_id: string }>('SELECT parent_task_id FROM plans WHERE id = ?', [data.id])
    if (!plan) throw new Error('Plan not found')

    await todoist.updateTask(token, plan.parent_task_id, {
      content: data.name,
      description: data.description,
      priority: data.priority,
      labels: tagsArray
    })

    const oldReviews = dbAll<{ subtask_id: string }>('SELECT subtask_id FROM review_tasks WHERE plan_id = ?', [data.id])
    for (const r of oldReviews) {
      if (r.subtask_id) {
        try { await todoist.deleteTask(token, r.subtask_id) } catch { /* ignore */ }
      }
    }
    dbRun('DELETE FROM review_tasks WHERE plan_id = ?', [data.id])

    dbRun(
      "UPDATE plans SET name=?, description=?, start_date=?, priority=?, tags=?, project_id=?, updated_at=datetime('now') WHERE id=?",
      [data.name, data.description, data.startDate, data.priority, tagsArray.join(', '), data.projectId, data.id]
    )

    const reviewDates = generateReviewDates(data.startDate)
    for (const rd of reviewDates) {
      dbRun(
        'INSERT INTO review_tasks (id, plan_id, day_number, review_date, subtask_id, completed) VALUES (?,?,?,?,?,0)',
        [randomUUID(), data.id, rd.dayNumber, rd.date, '']
      )
      const subtask = await todoist.createSubtask(token, plan.parent_task_id, {
        content: `Review: ${data.name} (Day ${rd.dayNumber})`,
        priority: subtaskPriority,
        due_date: rd.date,
        labels: tagsArray
      })
      dbRun(
        'UPDATE review_tasks SET subtask_id = ? WHERE plan_id = ? AND day_number = ?',
        [subtask.id, data.id, rd.dayNumber]
      )
    }

    return { success: true }
  })

  ipcMain.handle('plan:delete', async (_e, planId: string) => {
    const token = getToken()
    const plan = dbGet<{ parent_task_id: string }>('SELECT parent_task_id FROM plans WHERE id = ?', [planId])
    if (!plan) return { success: false, error: 'Plan not found' }

    const reviews = dbAll<{ subtask_id: string }>('SELECT subtask_id FROM review_tasks WHERE plan_id = ?', [planId])
    for (const r of reviews) {
      if (r.subtask_id) {
        try { await todoist.deleteTask(token, r.subtask_id) } catch { /* ignore */ }
      }
    }
    try { await todoist.deleteTask(token, plan.parent_task_id) } catch { /* ignore */ }

    dbRun('DELETE FROM review_tasks WHERE plan_id = ?', [planId])
    dbRun('DELETE FROM plans WHERE id = ?', [planId])
    return { success: true }
  })

  ipcMain.handle('plan:sync', async (_e, planId: string) => {
    const token = getToken()
    const reviews = dbAll<{ id: string; subtask_id: string; completed: number }>(
      'SELECT * FROM review_tasks WHERE plan_id = ?', [planId]
    )
    for (const r of reviews) {
      if (!r.subtask_id) continue
      try {
        const task = await todoist.getTask(token, r.subtask_id)
        const isCompleted = task.is_completed ? 1 : 0
        if (isCompleted !== r.completed) {
          dbRun('UPDATE review_tasks SET completed = ? WHERE id = ?', [isCompleted, r.id])
        }
      } catch { /* subtask may have been deleted */ }
    }
    return dbAll('SELECT * FROM review_tasks WHERE plan_id = ? ORDER BY day_number', [planId])
  })

  ipcMain.handle('plan:toggle-review', async (_e, reviewId: string) => {
    const token = getToken()
    const review = dbGet<{ subtask_id: string; completed: number }>(
      'SELECT subtask_id, completed FROM review_tasks WHERE id = ?', [reviewId]
    )
    if (!review || !review.subtask_id) return { success: false }

    if (review.completed) {
      await todoist.reopenTask(token, review.subtask_id)
      dbRun('UPDATE review_tasks SET completed = 0 WHERE id = ?', [reviewId])
    } else {
      await todoist.closeTask(token, review.subtask_id)
      dbRun('UPDATE review_tasks SET completed = 1 WHERE id = ?', [reviewId])
    }
    return { success: true }
  })

  ipcMain.handle('stats:get', () => {
    const total = dbGet<{ count: number }>('SELECT COUNT(*) AS count FROM review_tasks')
    const completed = dbGet<{ count: number }>('SELECT COUNT(*) AS count FROM review_tasks WHERE completed = 1')
    const upcoming = dbGet<{ count: number }>(
      "SELECT COUNT(*) AS count FROM review_tasks WHERE completed = 0 AND review_date <= date('now', '+7 days') AND review_date >= date('now')"
    )
    const plans = dbAll(`
      SELECT p.id, p.name, p.priority, p.tags, p.start_date,
        (SELECT COUNT(*) FROM review_tasks WHERE plan_id = p.id) AS total_reviews,
        (SELECT COUNT(*) FROM review_tasks WHERE plan_id = p.id AND completed = 1) AS completed_reviews
      FROM plans p ORDER BY p.created_at DESC
    `)
    return {
      totalReviews: total?.count ?? 0,
      completedReviews: completed?.count ?? 0,
      upcomingWeek: upcoming?.count ?? 0,
      plans
    }
  })
}
