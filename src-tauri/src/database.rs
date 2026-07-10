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

#[cfg(test)]
mod tests {
    use super::*;
    use rusqlite::Connection;

    fn in_memory_db() -> Connection {
        let db = Connection::open_in_memory().unwrap();
        db.execute_batch("PRAGMA foreign_keys = ON").unwrap();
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
        .unwrap();
        db
    }

    #[test]
    fn test_settings_round_trip() {
        let db = in_memory_db();
        assert_eq!(get_setting(&db, "nonexistent"), None);
        set_setting(&db, "foo", "bar");
        assert_eq!(get_setting(&db, "foo"), Some("bar".to_string()));
        // Overwrite
        set_setting(&db, "foo", "baz");
        assert_eq!(get_setting(&db, "foo"), Some("baz".to_string()));
    }

    #[test]
    fn test_settings_multiple_keys() {
        let db = in_memory_db();
        set_setting(&db, "a", "1");
        set_setting(&db, "b", "2");
        set_setting(&db, "c", "3");
        assert_eq!(get_setting(&db, "a"), Some("1".to_string()));
        assert_eq!(get_setting(&db, "b"), Some("2".to_string()));
        assert_eq!(get_setting(&db, "c"), Some("3".to_string()));
    }

    #[test]
    fn test_plan_insert_and_query() {
        let db = in_memory_db();
        db.execute(
            "INSERT INTO plans (id, name, description, start_date, priority, tags, project_id, parent_task_id)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params!["p1", "Test Plan", "desc", "2026-01-01", 2, "tag1, tag2", "proj1", "pt1"],
        )
        .unwrap();

        let (name, priority): (String, i32) = db
            .query_row("SELECT name, priority FROM plans WHERE id = ?1", params!["p1"], |row| {
                Ok((row.get(0)?, row.get(1)?))
            })
            .unwrap();
        assert_eq!(name, "Test Plan");
        assert_eq!(priority, 2);
    }

    #[test]
    fn test_review_task_fk() {
        let db = in_memory_db();
        db.execute(
            "INSERT INTO plans (id, name, start_date) VALUES (?1, ?2, ?3)",
            params!["p1", "Plan", "2026-01-01"],
        )
        .unwrap();

        // Valid FK
        db.execute(
            "INSERT INTO review_tasks (id, plan_id, day_number, review_date) VALUES (?1, ?2, ?3, ?4)",
            params!["r1", "p1", 1, "2026-01-02"],
        )
        .unwrap();

        // Invalid FK should fail
        let result = db.execute(
            "INSERT INTO review_tasks (id, plan_id, day_number, review_date) VALUES (?1, ?2, ?3, ?4)",
            params!["r2", "nonexistent", 1, "2026-01-02"],
        );
        assert!(result.is_err());
    }

    #[test]
    fn test_cascade_delete() {
        let db = in_memory_db();
        db.execute_batch("PRAGMA foreign_keys = ON").unwrap();
        db.execute(
            "INSERT INTO plans (id, name, start_date) VALUES (?1, ?2, ?3)",
            params!["p1", "Plan", "2026-01-01"],
        )
        .unwrap();
        db.execute(
            "INSERT INTO review_tasks (id, plan_id, day_number, review_date) VALUES (?1, ?2, ?3, ?4)",
            params!["r1", "p1", 1, "2026-01-02"],
        )
        .unwrap();
        db.execute(
            "INSERT INTO review_tasks (id, plan_id, day_number, review_date) VALUES (?1, ?2, ?3, ?4)",
            params!["r2", "p1", 2, "2026-01-03"],
        )
        .unwrap();

        // Verify two review tasks exist
        let count: i32 = db
            .query_row("SELECT COUNT(*) FROM review_tasks WHERE plan_id = ?1", params!["p1"], |row| row.get(0))
            .unwrap();
        assert_eq!(count, 2);

        // Delete plan -- review tasks should cascade
        db.execute("DELETE FROM plans WHERE id = ?1", params!["p1"]).unwrap();
        let count: i32 = db
            .query_row("SELECT COUNT(*) FROM review_tasks", [], |row| row.get(0))
            .unwrap();
        assert_eq!(count, 0);
    }
}
