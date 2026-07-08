const BASE_URL = 'https://api.todoist.com/rest/v2'

function headers(token: string): Record<string, string> {
  return {
    Authorization: `Bearer ${token}`,
    'Content-Type': 'application/json'
  }
}

async function request(token: string, method: string, path: string, body?: unknown): Promise<unknown> {
  const url = `${BASE_URL}${path}`
  const opts: RequestInit = { method, headers: headers(token) }
  if (body !== undefined) {
    opts.body = JSON.stringify(body)
  }
  const res = await fetch(url, opts)
  if (!res.ok) {
    const text = await res.text()
    throw new Error(`Todoist API ${method} ${path} failed (${res.status}): ${text}`)
  }
  if (res.status === 204) return null
  return res.json()
}

export async function getProjects(token: string): Promise<{ id: string; name: string }[]> {
  return (await request(token, 'GET', '/projects')) as { id: string; name: string }[]
}

export async function createTask(
  token: string,
  task: { content: string; description?: string; project_id?: string; priority?: number; due_date?: string; labels?: string[] }
): Promise<{ id: string }> {
  return (await request(token, 'POST', '/tasks', task)) as { id: string }
}

export async function createSubtask(
  token: string,
  parentTaskId: string,
  task: { content: string; description?: string; priority?: number; due_date?: string; labels?: string[] }
): Promise<{ id: string }> {
  const res = await fetch(`${BASE_URL}/tasks`, {
    method: 'POST',
    headers: headers(token),
    body: JSON.stringify({
      ...task,
      parent_id: parentTaskId
    })
  })
  if (!res.ok) {
    const text = await res.text()
    throw new Error(`Todoist API POST /tasks (subtask) failed (${res.status}): ${text}`)
  }
  return (await res.json()) as { id: string }
}

export async function updateTask(
  token: string,
  taskId: string,
  updates: { content?: string; description?: string; priority?: number; due_date?: string; labels?: string[] }
): Promise<void> {
  await request(token, 'POST', `/tasks/${taskId}`, updates)
}

export async function closeTask(token: string, taskId: string): Promise<void> {
  await request(token, 'POST', `/tasks/${taskId}/close`)
}

export async function reopenTask(token: string, taskId: string): Promise<void> {
  await request(token, 'POST', `/tasks/${taskId}/reopen`)
}

export async function deleteTask(token: string, taskId: string): Promise<void> {
  await request(token, 'DELETE', `/tasks/${taskId}`)
}

export async function getTask(token: string, taskId: string): Promise<{
  id: string; content: string; is_completed: boolean; priority: number; labels: string[]; due?: { date: string }
}> {
  return (await request(token, 'GET', `/tasks/${taskId}`)) as {
    id: string; content: string; is_completed: boolean; priority: number; labels: string[]; due?: { date: string }
  }
}

export async function getSubtasks(token: string, parentTaskId: string): Promise<
  { id: string; content: string; is_completed: boolean; due?: { date: string } }[]
> {
  const all = await fetch(`${BASE_URL}/tasks`, {
    headers: headers(token)
  })
  if (!all.ok) throw new Error(`Todoist API GET /tasks failed`)
  const tasks = (await all.json()) as {
    id: string; content: string; is_completed: boolean; parent_id?: string; due?: { date: string }
  }[]
  return tasks.filter(t => t.parent_id === parentTaskId)
}
