import initSqlJs, { type Database as SqlJsDatabase } from 'sql.js'
import path from 'path'
import { app } from 'electron'
import fs from 'fs'

let db: SqlJsDatabase
let dbPath: string

export async function initDb(): Promise<void> {
  dbPath = path.join(app.getPath('userData'), 'toreview.db')
  const SQL = await initSqlJs()
  if (fs.existsSync(dbPath)) {
    const buffer = fs.readFileSync(dbPath)
    db = new SQL.Database(buffer)
  } else {
    db = new SQL.Database()
  }
  db.run('PRAGMA foreign_keys = ON')
  db.run("CREATE TABLE IF NOT EXISTS settings (key TEXT PRIMARY KEY, value TEXT NOT NULL)")
  db.run("CREATE TABLE IF NOT EXISTS plans (id TEXT PRIMARY KEY, name TEXT NOT NULL, description TEXT DEFAULT '', start_date TEXT NOT NULL, priority INTEGER NOT NULL DEFAULT 4, tags TEXT DEFAULT '', project_id TEXT DEFAULT '', parent_task_id TEXT DEFAULT '', created_at TEXT NOT NULL DEFAULT (datetime('now')), updated_at TEXT NOT NULL DEFAULT (datetime('now')))")
  db.run("CREATE TABLE IF NOT EXISTS review_tasks (id TEXT PRIMARY KEY, plan_id TEXT NOT NULL, day_number INTEGER NOT NULL, review_date TEXT NOT NULL, subtask_id TEXT DEFAULT '', completed INTEGER NOT NULL DEFAULT 0, FOREIGN KEY (plan_id) REFERENCES plans(id) ON DELETE CASCADE)")
  saveDb()
}

function saveDb(): void {
  const data = db.export()
  const buffer = Buffer.from(data)
  fs.writeFileSync(dbPath, buffer)
}

export function getDb(): SqlJsDatabase {
  return db
}

export function dbRun(sql: string, params: any[] = []): void {
  db.run(sql, params)
  saveDb()
}

export function dbGet<T = any>(sql: string, params: any[] = []): T | undefined {
  const stmt = db.prepare(sql)
  stmt.bind(params)
  if (stmt.step()) {
    const row = stmt.getAsObject() as T
    stmt.free()
    return row
  }
  stmt.free()
  return undefined
}

export function dbAll<T = any>(sql: string, params: any[] = []): T[] {
  const stmt = db.prepare(sql)
  stmt.bind(params)
  const rows: T[] = []
  while (stmt.step()) {
    rows.push(stmt.getAsObject() as T)
  }
  stmt.free()
  return rows
}

export function getSetting(key: string): string | undefined {
  const row = dbGet<{ value: string }>('SELECT value FROM settings WHERE key = ?', [key])
  return row?.value
}

export function setSetting(key: string, value: string): void {
  dbRun('INSERT OR REPLACE INTO settings (key, value) VALUES (?, ?)', [key, value])
}
