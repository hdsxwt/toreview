use rusqlite::{Connection, params};
use std::fs;
use std::path::PathBuf;
use std::sync::Mutex;

pub struct DbState {
    pub db: Mutex<Connection>,
}

pub fn init_db(app_data_dir: PathBuf) -> Connection {
    fs::create_dir_all(&app_data_dir).expect("Failed to create app data dir");
    let db_path = app_data_dir.join("toreview.db");
    let db = Connection::open(&db_path).expect("Failed to open database");
    db.execute_batch("PRAGMA foreign_keys = ON").expect("Failed to set pragma");

    db.execute_batch(
        "CREATE TABLE IF NOT EXISTS settings (
            key TEXT PRIMARY KEY,
            value TEXT NOT NULL
        );
        CREATE TABLE IF NOT EXISTS plans (
            id TEXT PRIMARY KEY,
            name TEXT NOT NULL,
            description TEXT DEFAULT '',
            start_date TEXT NOT NULL,
            priority INTEGER NOT NULL DEFAULT 4,
            tags TEXT DEFAULT '',
            project_id TEXT DEFAULT '',
            parent_task_id TEXT DEFAULT '',
            created_at TEXT NOT NULL DEFAULT (datetime('now')),
            updated_at TEXT NOT NULL DEFAULT (datetime('now'))
        );
        CREATE TABLE IF NOT EXISTS review_tasks (
            id TEXT PRIMARY KEY,
            plan_id TEXT NOT NULL,
            day_number INTEGER NOT NULL,
            review_date TEXT NOT NULL,
            subtask_id TEXT DEFAULT '',
            completed INTEGER NOT NULL DEFAULT 0,
            FOREIGN KEY (plan_id) REFERENCES plans(id) ON DELETE CASCADE
        );",
    )
    .expect("Failed to create tables");

    db
}

pub fn get_setting(db: &Connection, key: &str) -> Option<String> {
    db.query_row(
        "SELECT value FROM settings WHERE key = ?1",
        params![key],
        |row| row.get(0),
    )
    .ok()
}

pub fn set_setting(db: &Connection, key: &str, value: &str) {
    db.execute(
        "INSERT OR REPLACE INTO settings (key, value) VALUES (?1, ?2)",
        params![key, value],
    )
    .expect("Failed to set setting");
}
