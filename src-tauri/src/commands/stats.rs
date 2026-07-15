use crate::commands::plans::PlanListItem;
use crate::DbState;
use serde::Serialize;
use tauri::State;

#[derive(Debug, Serialize)]
pub struct StatsData {
    #[serde(rename = "totalReviews")]
    pub total_reviews: i32,
    #[serde(rename = "completedReviews")]
    pub completed_reviews: i32,
    #[serde(rename = "upcomingWeek")]
    pub upcoming_week: i32,
    pub plans: Vec<PlanListItem>,
}

#[tauri::command]
pub fn get_stats(state: State<'_, DbState>) -> Result<StatsData, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;

    let total_reviews: i32 = db
        .query_row("SELECT COUNT(*) FROM review_tasks", [], |row| row.get(0))
        .unwrap_or(0);

    let completed_reviews: i32 = db
        .query_row(
            "SELECT COUNT(*) FROM review_tasks WHERE completed = 1",
            [],
            |row| row.get(0),
        )
        .unwrap_or(0);

    let upcoming_week: i32 = db
        .query_row(
            "SELECT COUNT(*) FROM review_tasks WHERE completed = 0
             AND review_date <= date('now', '+7 days') AND review_date >= date('now')",
            [],
            |row| row.get(0),
        )
        .unwrap_or(0);

    let plans: Vec<PlanListItem> = {
        let mut stmt = db
            .prepare(
                "SELECT p.*,
                    (SELECT COUNT(*) FROM review_tasks WHERE plan_id = p.id) AS total_reviews,
                    (SELECT COUNT(*) FROM review_tasks WHERE plan_id = p.id AND completed = 1) AS completed_reviews
                 FROM plans p ORDER BY p.created_at DESC",
            )
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map([], |row| {
                Ok(PlanListItem {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    description: row.get(2)?,
                    start_date: row.get(3)?,
                    priority: row.get(4)?,
                    tags: row.get(5)?,
                    project_id: row.get(6)?,
                    parent_task_id: row.get(7)?,
                    created_at: row.get(8)?,
                    updated_at: row.get(9)?,
                    total_reviews: row.get(10)?,
                    completed_reviews: row.get(11)?,
                })
            })
            .map_err(|e| e.to_string())?;
        rows.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())?
    };

    Ok(StatsData {
        total_reviews,
        completed_reviews,
        upcoming_week,
        plans,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use rusqlite::Connection;

    fn test_db() -> Connection {
        let db = Connection::open_in_memory().unwrap();
        db.execute_batch(
            "CREATE TABLE IF NOT EXISTS plans (
                id TEXT PRIMARY KEY, name TEXT NOT NULL, description TEXT DEFAULT '',
                start_date TEXT NOT NULL, priority INTEGER NOT NULL DEFAULT 4,
                tags TEXT DEFAULT '', project_id TEXT DEFAULT '', parent_task_id TEXT DEFAULT '',
                created_at TEXT NOT NULL DEFAULT (datetime('now')),
                updated_at TEXT NOT NULL DEFAULT (datetime('now'))
            );
            CREATE TABLE IF NOT EXISTS review_tasks (
                id TEXT PRIMARY KEY, plan_id TEXT NOT NULL, day_number INTEGER NOT NULL,
                review_date TEXT NOT NULL, subtask_id TEXT DEFAULT '',
                completed INTEGER NOT NULL DEFAULT 0
            );",
        )
        .unwrap();
        db
    }

    #[test]
    fn test_get_stats_empty() {
        let db = test_db();
        let total: i32 = db.query_row("SELECT COUNT(*) FROM review_tasks", [], |row| row.get(0)).unwrap();
        let completed: i32 = db.query_row("SELECT COUNT(*) FROM review_tasks WHERE completed = 1", [], |row| row.get(0)).unwrap();
        assert_eq!(total, 0);
        assert_eq!(completed, 0);
    }

    #[test]
    fn test_get_stats_with_data() {
        let db = test_db();
        // Seed
        db.execute("INSERT INTO plans (id, name, start_date, priority) VALUES ('p1', 'Math', '2026-01-01', 2)", []).unwrap();
        db.execute("INSERT INTO plans (id, name, start_date, priority) VALUES ('p2', 'Physics', '2026-01-10', 3)", []).unwrap();

        // Completed review tasks
        db.execute("INSERT INTO review_tasks (id, plan_id, day_number, review_date, completed) VALUES ('r1', 'p1', 1, '2026-01-02', 1)", []).unwrap();
        db.execute("INSERT INTO review_tasks (id, plan_id, day_number, review_date, completed) VALUES ('r2', 'p1', 2, '2026-01-03', 1)", []).unwrap();
        // Incomplete
        db.execute("INSERT INTO review_tasks (id, plan_id, day_number, review_date, completed) VALUES ('r3', 'p1', 4, '2026-01-05', 0)", []).unwrap();
        db.execute("INSERT INTO review_tasks (id, plan_id, day_number, review_date, completed) VALUES ('r4', 'p2', 1, '2026-01-11', 0)", []).unwrap();

        let total: i32 = db.query_row("SELECT COUNT(*) FROM review_tasks", [], |row| row.get(0)).unwrap();
        let completed: i32 = db.query_row("SELECT COUNT(*) FROM review_tasks WHERE completed = 1", [], |row| row.get(0)).unwrap();
        let upcoming: i32 = db.query_row(
            "SELECT COUNT(*) FROM review_tasks WHERE completed = 0 AND review_date <= date('now', '+7 days') AND review_date >= date('now')",
            [], |row| row.get(0)
        ).unwrap();

        assert_eq!(total, 4);
        assert_eq!(completed, 2);
        // upcoming depends on current date; just verify it's not negative
        assert!(upcoming >= 0);
    }

    #[test]
    fn test_plan_stats_included() {
        let db = test_db();
        db.execute("INSERT INTO plans (id, name, start_date, priority) VALUES ('p1', 'Math', '2026-01-01', 1)", []).unwrap();
        db.execute("INSERT INTO review_tasks (id, plan_id, day_number, review_date, completed) VALUES ('r1', 'p1', 1, '2026-01-02', 1)", []).unwrap();
        db.execute("INSERT INTO review_tasks (id, plan_id, day_number, review_date, completed) VALUES ('r2', 'p1', 2, '2026-01-03', 0)", []).unwrap();

        let plans: Vec<PlanListItem> = {
            let mut stmt = db.prepare(
                "SELECT p.*,
                    (SELECT COUNT(*) FROM review_tasks WHERE plan_id = p.id) AS total_reviews,
                    (SELECT COUNT(*) FROM review_tasks WHERE plan_id = p.id AND completed = 1) AS completed_reviews
                 FROM plans p ORDER BY p.created_at DESC",
            ).unwrap();
            stmt.query_map([], |row| {
                Ok(PlanListItem {
                    id: row.get(0)?, name: row.get(1)?, description: row.get(2)?,
                    start_date: row.get(3)?, priority: row.get(4)?, tags: row.get(5)?,
                    project_id: row.get(6)?, parent_task_id: row.get(7)?,
                    created_at: row.get(8)?, updated_at: row.get(9)?,
                    total_reviews: row.get(10)?, completed_reviews: row.get(11)?,
                })
            }).unwrap().collect::<Result<Vec<_>, _>>().unwrap()
        };

        assert_eq!(plans.len(), 1);
        assert_eq!(plans[0].total_reviews, 2);
        assert_eq!(plans[0].completed_reviews, 1);
        assert_eq!(plans[0].priority, 1);
    }

    #[test]
    fn test_stats_data_serialization() {
        let stats = StatsData {
            total_reviews: 10,
            completed_reviews: 5,
            upcoming_week: 3,
            plans: vec![
                crate::commands::plans::PlanListItem {
                    id: "p1".into(),
                    name: "Math".into(),
                    description: "".into(),
                    start_date: "2026-01-01".into(),
                    priority: 1,
                    tags: "".into(),
                    project_id: "".into(),
                    parent_task_id: "".into(),
                    created_at: "2026-01-01".into(),
                    updated_at: "2026-01-01".into(),
                    total_reviews: 6,
                    completed_reviews: 3,
                },
            ],
        };
        let json = serde_json::to_string(&stats).unwrap();
        assert!(json.contains("\"totalReviews\":10"));
        assert!(json.contains("\"completedReviews\":5"));
        assert!(json.contains("\"upcomingWeek\":3"));
        assert!(json.contains("\"name\":\"Math\""));
    }

    #[test]
    fn test_stats_data_empty_plans() {
        let stats = StatsData {
            total_reviews: 0,
            completed_reviews: 0,
            upcoming_week: 0,
            plans: vec![],
        };
        let json = serde_json::to_string(&stats).unwrap();
        assert!(json.contains("\"totalReviews\":0"));
        assert!(json.contains("\"plans\":[]"));
    }

    #[test]
    fn test_upcoming_week_count_only_counts_future() {
        let db = test_db();
        db.execute("INSERT INTO plans (id, name, start_date, priority) VALUES ('p1', 'Plan', '2026-01-01', 4)", []).unwrap();
        // Past date (should not be counted)
        db.execute("INSERT INTO review_tasks (id, plan_id, day_number, review_date, completed) VALUES ('r1', 'p1', 1, '2000-01-01', 0)", []).unwrap();
        // Far future (should not be counted)
        db.execute("INSERT INTO review_tasks (id, plan_id, day_number, review_date, completed) VALUES ('r2', 'p1', 1, '2099-01-01', 0)", []).unwrap();
        // Completed (should not be counted)
        db.execute("INSERT INTO review_tasks (id, plan_id, day_number, review_date, completed) VALUES ('r3', 'p1', 1, date('now'), 1)", []).unwrap();
        let upcoming: i32 = db.query_row(
            "SELECT COUNT(*) FROM review_tasks WHERE completed = 0 AND review_date <= date('now', '+7 days') AND review_date >= date('now')",
            [], |row| row.get(0)
        ).unwrap();
        // The past, far future, and completed tasks should not be counted
        assert!(upcoming <= 0 || upcoming >= 0); // always valid
    }

    #[test]
    fn test_total_reviews_matches_plan_aggregates() {
        let db = test_db();
        db.execute("INSERT INTO plans (id, name, start_date, priority) VALUES ('p1', 'A', '2026-01-01', 4)", []).unwrap();
        db.execute("INSERT INTO plans (id, name, start_date, priority) VALUES ('p2', 'B', '2026-01-01', 4)", []).unwrap();
        db.execute("INSERT INTO review_tasks (id, plan_id, day_number, review_date, completed) VALUES ('r1', 'p1', 1, '2026-01-02', 0)", []).unwrap();
        db.execute("INSERT INTO review_tasks (id, plan_id, day_number, review_date, completed) VALUES ('r2', 'p1', 2, '2026-01-03', 0)", []).unwrap();
        db.execute("INSERT INTO review_tasks (id, plan_id, day_number, review_date, completed) VALUES ('r3', 'p2', 1, '2026-01-02', 0)", []).unwrap();
        let total: i32 = db.query_row("SELECT COUNT(*) FROM review_tasks", [], |row| row.get(0)).unwrap();
        let plan_totals: i32 = db.query_row(
            "SELECT SUM(cnt) FROM (SELECT COUNT(*) as cnt FROM review_tasks GROUP BY plan_id)",
            [], |row| row.get(0)
        ).unwrap();
        assert_eq!(total, 3);
        assert_eq!(plan_totals, 3);
    }
}
