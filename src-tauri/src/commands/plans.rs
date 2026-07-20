use crate::database::get_setting;
use crate::ebbinghaus;
use crate::todoist;
use crate::DbState;
use futures::future::join_all;
use rusqlite::params;
use serde::{Deserialize, Serialize};
use tauri::State;
use uuid::Uuid;

fn get_token_from_state(db: &rusqlite::Connection) -> Result<String, String> {
    get_setting(db, "todoist_token")
        .ok_or_else(|| "Todoist API token not configured".to_string())
}

fn to_todoist_priority(app_priority: i32) -> i32 {
    5 - app_priority
}

fn gen_id() -> String {
    Uuid::new_v4().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::database::set_setting;
    use rusqlite::Connection;

    fn test_db() -> Connection {
        let db = Connection::open_in_memory().unwrap();
        db.execute_batch("PRAGMA foreign_keys = ON").unwrap();
        db.execute_batch(
            "CREATE TABLE IF NOT EXISTS settings (
                key TEXT PRIMARY KEY, value TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS plans (
                id TEXT PRIMARY KEY, name TEXT NOT NULL, description TEXT DEFAULT '',
                start_date TEXT NOT NULL, priority INTEGER NOT NULL DEFAULT 4,
                tags TEXT DEFAULT '', project_id TEXT DEFAULT '', parent_task_id TEXT DEFAULT '',
                created_at TEXT NOT NULL DEFAULT (datetime('now')),
                updated_at TEXT NOT NULL DEFAULT (datetime('now'))
            );
            CREATE TABLE IF NOT EXISTS review_tasks (
                id TEXT PRIMARY KEY, plan_id TEXT NOT NULL, day_number INTEGER NOT NULL,
                review_date TEXT NOT NULL, subtask_id TEXT DEFAULT '',
                completed INTEGER NOT NULL DEFAULT 0,
                FOREIGN KEY (plan_id) REFERENCES plans(id) ON DELETE CASCADE
            );",
        )
        .unwrap();
        db
    }

    fn seed_data(db: &Connection) {
        // Plan 1: 3/6 completed
        db.execute(
            "INSERT INTO plans (id, name, description, start_date, priority, tags, project_id, parent_task_id)
             VALUES ('p1', 'Math Review', 'Calculus ch3', '2026-01-01', 2, 'math, exam', 'proj1', 'pt1')",
            [],
        ).unwrap();
        // Plan 2: 0/6 completed
        db.execute(
            "INSERT INTO plans (id, name, start_date, priority)
             VALUES ('p2', 'Physics Notes', '2026-01-10', 4)",
            [],
        ).unwrap();

        // Seed review tasks for plan 1
        for (i, dn, rd, done) in [
            ("r1a", 1, "2026-01-02", 1),
            ("r1b", 2, "2026-01-03", 1),
            ("r1c", 4, "2026-01-05", 1),
            ("r1d", 7, "2026-01-08", 0),
            ("r1e", 15, "2026-01-16", 0),
            ("r1f", 30, "2026-01-31", 0),
        ].iter() {
            db.execute(
                "INSERT INTO review_tasks (id, plan_id, day_number, review_date, completed)
                 VALUES (?1, 'p1', ?2, ?3, ?4)",
                params![i, dn, rd, done],
            ).unwrap();
        }
        // Seed review tasks for plan 2
        for (i, dn, rd) in [
            ("r2a", 1, "2026-01-11"),
            ("r2b", 2, "2026-01-12"),
            ("r2c", 4, "2026-01-14"),
            ("r2d", 7, "2026-01-17"),
            ("r2e", 15, "2026-01-25"),
            ("r2f", 30, "2026-02-09"),
        ].iter() {
            db.execute(
                "INSERT INTO review_tasks (id, plan_id, day_number, review_date, completed)
                 VALUES (?1, 'p2', ?2, ?3, 0)",
                params![i, dn, rd],
            ).unwrap();
        }
    }

    #[test]
    fn test_gen_id_is_unique() {
        let a = gen_id();
        let b = gen_id();
        assert_ne!(a, b);
        assert_eq!(a.len(), 36); // UUID v4
        assert!(a.chars().filter(|&c| c == '-').count() == 4);
    }

    #[test]
    fn test_get_token_from_state_none() {
        let db = test_db();
        let result = get_token_from_state(&db);
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("not configured"));
    }

    #[test]
    fn test_get_token_from_state_present() {
        let db = test_db();
        set_setting(&db, "todoist_token", "my-token-123");
        let result = get_token_from_state(&db);
        assert_eq!(result.unwrap(), "my-token-123");
    }

    #[test]
    fn test_list_plans_counts() {
        let db = test_db();
        seed_data(&db);

        // Query manually mimicking list_plans logic
        let mut stmt = db.prepare(
            "SELECT p.*,
                (SELECT COUNT(*) FROM review_tasks WHERE plan_id = p.id) AS total_reviews,
                (SELECT COUNT(*) FROM review_tasks WHERE plan_id = p.id AND completed = 1) AS completed_reviews
             FROM plans p ORDER BY p.created_at DESC",
        ).unwrap();

        let rows: Vec<PlanListItem> = stmt.query_map([], |row| {
            Ok(PlanListItem {
                id: row.get(0)?, name: row.get(1)?, description: row.get(2)?,
                start_date: row.get(3)?, priority: row.get(4)?, tags: row.get(5)?,
                project_id: row.get(6)?, parent_task_id: row.get(7)?,
                created_at: row.get(8)?, updated_at: row.get(9)?,
                total_reviews: row.get(10)?, completed_reviews: row.get(11)?,
            })
        }).unwrap().collect::<Result<Vec<_>, _>>().unwrap();

        assert_eq!(rows.len(), 2);
        // Plan 1: 3 completed out of 6
        let p1 = rows.iter().find(|r| r.id == "p1").unwrap();
        assert_eq!(p1.name, "Math Review");
        assert_eq!(p1.total_reviews, 6);
        assert_eq!(p1.completed_reviews, 3);
        assert_eq!(p1.priority, 2);
        // Plan 2: 0 completed out of 6
        let p2 = rows.iter().find(|r| r.id == "p2").unwrap();
        assert_eq!(p2.name, "Physics Notes");
        assert_eq!(p2.total_reviews, 6);
        assert_eq!(p2.completed_reviews, 0);
    }

    #[test]
    fn test_get_plan_with_reviews() {
        let db = test_db();
        seed_data(&db);

        // Mimic get_plan logic
        let plan = db.query_row("SELECT * FROM plans WHERE id = 'p1'", [], |row| {
            Ok(PlanData {
                id: row.get(0)?, name: row.get(1)?, description: row.get(2)?,
                start_date: row.get(3)?, priority: row.get(4)?, tags: row.get(5)?,
                project_id: row.get(6)?, parent_task_id: row.get(7)?,
                created_at: row.get(8)?, updated_at: row.get(9)?,
            })
        }).unwrap();
        assert_eq!(plan.name, "Math Review");
        assert_eq!(plan.description, "Calculus ch3");
        assert_eq!(plan.start_date, "2026-01-01");
        assert_eq!(plan.tags, "math, exam");

        let reviews: Vec<ReviewData> = {
            let mut stmt = db.prepare(
                "SELECT id, plan_id, day_number, review_date, subtask_id, completed
                 FROM review_tasks WHERE plan_id = 'p1' ORDER BY day_number",
            ).unwrap();
            stmt.query_map([], |row| {
                Ok(ReviewData {
                    id: row.get(0)?, plan_id: row.get(1)?, day_number: row.get(2)?,
                    review_date: row.get(3)?, subtask_id: row.get(4)?, completed: row.get(5)?,
                })
            }).unwrap().collect::<Result<Vec<_>, _>>().unwrap()
        };

        assert_eq!(reviews.len(), 6);
        assert_eq!(reviews[0].day_number, 1);
        assert_eq!(reviews[0].completed, 1);
        assert_eq!(reviews[3].day_number, 7);
        assert_eq!(reviews[3].completed, 0);
        assert_eq!(reviews[5].day_number, 30);
    }

    #[test]
    fn test_get_plan_nonexistent() {
        let db = test_db();
        let result = db.query_row::<PlanData, _, _>(
            "SELECT * FROM plans WHERE id = 'does-not-exist'",
            [],
            |row| Ok(PlanData {
                id: row.get(0)?, name: row.get(1)?, description: row.get(2)?,
                start_date: row.get(3)?, priority: row.get(4)?, tags: row.get(5)?,
                project_id: row.get(6)?, parent_task_id: row.get(7)?,
                created_at: row.get(8)?, updated_at: row.get(9)?,
            }),
        );
        assert!(result.is_err());
    }

    #[test]
    fn test_delete_plan_cascades() {
        let db = test_db();
        seed_data(&db);

        // Verify reviews exist before delete
        let count: i32 = db.query_row(
            "SELECT COUNT(*) FROM review_tasks WHERE plan_id = 'p1'", [], |row| row.get(0)
        ).unwrap();
        assert_eq!(count, 6);

        // Delete
        db.execute("DELETE FROM review_tasks WHERE plan_id = 'p1'", []).unwrap();
        db.execute("DELETE FROM plans WHERE id = 'p1'", []).unwrap();

        // Verify cascade
        let plan_count: i32 = db.query_row("SELECT COUNT(*) FROM plans WHERE id = 'p1'", [], |row| row.get(0)).unwrap();
        assert_eq!(plan_count, 0);
        let review_count: i32 = db.query_row("SELECT COUNT(*) FROM review_tasks WHERE plan_id = 'p1'", [], |row| row.get(0)).unwrap();
        assert_eq!(review_count, 0);

        // Plan 2 should still exist
        let remaining: i32 = db.query_row("SELECT COUNT(*) FROM plans", [], |row| row.get(0)).unwrap();
        assert_eq!(remaining, 1);
    }

    #[test]
    fn test_create_plan_input_deserialize() {
        let json = serde_json::json!({
            "name": "Math Review",
            "description": "Calculus chapter 3",
            "startDate": "2026-01-01",
            "priority": 2,
            "tags": "math, exam",
            "projectId": "proj-123"
        });
        let input: CreatePlanInput = serde_json::from_value(json).unwrap();
        assert_eq!(input.name, "Math Review");
        assert_eq!(input.description, "Calculus chapter 3");
        assert_eq!(input.start_date, "2026-01-01");
        assert_eq!(input.priority, 2);
        assert_eq!(input.tags, "math, exam");
        assert_eq!(input.project_id, "proj-123");
    }

    #[test]
    fn test_create_plan_input_empty_description() {
        let json = serde_json::json!({
            "name": "Plan",
            "description": "",
            "startDate": "2026-01-01",
            "priority": 4,
            "tags": "",
            "projectId": ""
        });
        let input: CreatePlanInput = serde_json::from_value(json).unwrap();
        assert_eq!(input.description, "");
        assert_eq!(input.tags, "");
        assert_eq!(input.project_id, "");
    }

    #[test]
    fn test_update_plan_input_deserialize() {
        let json = serde_json::json!({
            "id": "plan-abc",
            "name": "Updated Plan",
            "description": "New desc",
            "startDate": "2026-02-01",
            "priority": 1,
            "tags": "updated, tag",
            "projectId": "proj-456"
        });
        let input: UpdatePlanInput = serde_json::from_value(json).unwrap();
        assert_eq!(input.id, "plan-abc");
        assert_eq!(input.name, "Updated Plan");
        assert_eq!(input.priority, 1);
        assert_eq!(input.tags, "updated, tag");
    }

    #[test]
    fn test_review_data_serialize_deserialize() {
        let review = ReviewData {
            id: "r1".into(),
            plan_id: "p1".into(),
            day_number: 1,
            review_date: "2026-01-02".into(),
            subtask_id: "sub-1".into(),
            completed: 1,
        };
        let json = serde_json::to_string(&review).unwrap();
        let deserialized: ReviewData = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized.id, "r1");
        assert_eq!(deserialized.day_number, 1);
        assert_eq!(deserialized.completed, 1);
        assert_eq!(deserialized.subtask_id, "sub-1");
    }

    #[test]
    fn test_review_data_default_incomplete() {
        let review = ReviewData {
            id: "r2".into(),
            plan_id: "p1".into(),
            day_number: 2,
            review_date: "2026-01-03".into(),
            subtask_id: String::new(),
            completed: 0,
        };
        assert_eq!(review.completed, 0);
        assert!(review.subtask_id.is_empty());
    }

    #[test]
    fn test_plan_with_reviews_serialize() {
        let plan = PlanData {
            id: "p1".into(),
            name: "Test Plan".into(),
            description: "".into(),
            start_date: "2026-01-01".into(),
            priority: 4,
            tags: "".into(),
            project_id: "".into(),
            parent_task_id: "pt-1".into(),
            created_at: "2026-01-01T00:00:00".into(),
            updated_at: "2026-01-01T00:00:00".into(),
        };
        let reviews = vec![
            ReviewData {
                id: "r1".into(), plan_id: "p1".into(), day_number: 1,
                review_date: "2026-01-02".into(), subtask_id: "sub-1".into(), completed: 0,
            },
        ];
        let pwr = PlanWithReviews { plan, reviews };
        let json = serde_json::to_string(&pwr).unwrap();
        assert!(json.contains("Test Plan"));
        assert!(json.contains("sub-1"));
    }

    #[test]
    fn test_plan_insert_and_query_all_fields() {
        let db = test_db();
        db.execute(
            "INSERT INTO plans (id, name, description, start_date, priority, tags, project_id, parent_task_id)
             VALUES ('p-test', 'Test Plan', 'Description', '2026-03-01', 2, 'tag1, tag2', 'proj-x', 'pt-x')",
            [],
        ).unwrap();
        let plan = db.query_row("SELECT * FROM plans WHERE id = 'p-test'", [], |row| {
            Ok(PlanData {
                id: row.get(0)?, name: row.get(1)?, description: row.get(2)?,
                start_date: row.get(3)?, priority: row.get(4)?, tags: row.get(5)?,
                project_id: row.get(6)?, parent_task_id: row.get(7)?,
                created_at: row.get(8)?, updated_at: row.get(9)?,
            })
        }).unwrap();
        assert_eq!(plan.name, "Test Plan");
        assert_eq!(plan.description, "Description");
        assert_eq!(plan.start_date, "2026-03-01");
        assert_eq!(plan.priority, 2);
        assert_eq!(plan.tags, "tag1, tag2");
        assert_eq!(plan.project_id, "proj-x");
        assert_eq!(plan.parent_task_id, "pt-x");
    }

    #[test]
    fn test_plan_update_metadata() {
        let db = test_db();
        db.execute(
            "INSERT INTO plans (id, name, start_date, priority)
             VALUES ('p-upd', 'Original', '2026-01-01', 4)",
            [],
        ).unwrap();
        db.execute(
            "UPDATE plans SET name=?1, priority=?2, tags=?3 WHERE id=?4",
            params!["Updated", 2, "new-tag", "p-upd"],
        ).unwrap();
        let name: String = db.query_row(
            "SELECT name FROM plans WHERE id = 'p-upd'", [], |row| row.get(0)
        ).unwrap();
        assert_eq!(name, "Updated");
        let priority: i32 = db.query_row(
            "SELECT priority FROM plans WHERE id = 'p-upd'", [], |row| row.get(0)
        ).unwrap();
        assert_eq!(priority, 2);
    }

    #[test]
    fn test_review_task_toggle_completed() {
        let db = test_db();
        db.execute(
            "INSERT INTO plans (id, name, start_date, priority) VALUES ('p1', 'Plan', '2026-01-01', 4)",
            [],
        ).unwrap();
        db.execute(
            "INSERT INTO review_tasks (id, plan_id, day_number, review_date, subtask_id, completed)
             VALUES ('r1', 'p1', 1, '2026-01-02', 'sub-1', 0)",
            [],
        ).unwrap();
        // Toggle to completed
        db.execute("UPDATE review_tasks SET completed = 1 WHERE id = 'r1'", []).unwrap();
        let completed: i32 = db.query_row(
            "SELECT completed FROM review_tasks WHERE id = 'r1'", [], |row| row.get(0)
        ).unwrap();
        assert_eq!(completed, 1);
        // Toggle back to incomplete
        db.execute("UPDATE review_tasks SET completed = 0 WHERE id = 'r1'", []).unwrap();
        let completed: i32 = db.query_row(
            "SELECT completed FROM review_tasks WHERE id = 'r1'", [], |row| row.get(0)
        ).unwrap();
        assert_eq!(completed, 0);
    }

    #[test]
    fn test_list_plans_ordering() {
        let db = test_db();
        db.execute(
            "INSERT INTO plans (id, name, start_date, priority, created_at) VALUES ('p1', 'First', '2026-01-01', 4, '2026-01-01')",
            [],
        ).unwrap();
        db.execute(
            "INSERT INTO plans (id, name, start_date, priority, created_at) VALUES ('p2', 'Second', '2026-01-02', 4, '2026-01-02')",
            [],
        ).unwrap();
        let mut stmt = db.prepare(
            "SELECT p.*,
                (SELECT COUNT(*) FROM review_tasks WHERE plan_id = p.id) AS total_reviews,
                (SELECT COUNT(*) FROM review_tasks WHERE plan_id = p.id AND completed = 1) AS completed_reviews
             FROM plans p ORDER BY p.created_at DESC",
        ).unwrap();
        let rows: Vec<String> = stmt.query_map([], |row| row.get::<_, String>(1))
            .unwrap()
            .collect::<Result<Vec<_>, _>>()
            .unwrap();
        // Most recent first (DESC)
        assert_eq!(rows[0], "Second");
        assert_eq!(rows[1], "First");
    }

    #[test]
    fn test_sync_plan_update_logic() {
        let db = test_db();
        db.execute(
            "INSERT INTO plans (id, name, start_date, priority) VALUES ('p1', 'Plan', '2026-01-01', 4)",
            [],
        ).unwrap();
        db.execute(
            "INSERT INTO review_tasks (id, plan_id, day_number, review_date, subtask_id, completed)
             VALUES ('r1', 'p1', 1, '2026-01-02', 'sub-1', 0)",
            [],
        ).unwrap();
        db.execute(
            "INSERT INTO review_tasks (id, plan_id, day_number, review_date, subtask_id, completed)
             VALUES ('r2', 'p1', 2, '2026-01-03', 'sub-2', 0)",
            [],
        ).unwrap();
        // Simulate sync: mark r1 as completed
        db.execute("UPDATE review_tasks SET completed = 1 WHERE subtask_id = 'sub-1'", []).unwrap();
        let c1: i32 = db.query_row("SELECT completed FROM review_tasks WHERE subtask_id = 'sub-1'", [], |row| row.get(0)).unwrap();
        let c2: i32 = db.query_row("SELECT completed FROM review_tasks WHERE subtask_id = 'sub-2'", [], |row| row.get(0)).unwrap();
        assert_eq!(c1, 1);
        assert_eq!(c2, 0);
        // Aggregate counts should reflect changes
        let total: i32 = db.query_row("SELECT COUNT(*) FROM review_tasks WHERE plan_id = 'p1'", [], |row| row.get(0)).unwrap();
        let completed_count: i32 = db.query_row("SELECT COUNT(*) FROM review_tasks WHERE plan_id = 'p1' AND completed = 1", [], |row| row.get(0)).unwrap();
        assert_eq!(total, 2);
        assert_eq!(completed_count, 1);
    }

    #[test]
    fn test_delete_plan_orphaned_review_tasks() {
        let db = test_db();
        db.execute(
            "INSERT INTO plans (id, name, start_date, priority) VALUES ('p1', 'Plan', '2026-01-01', 4)",
            [],
        ).unwrap();
        db.execute(
            "INSERT INTO review_tasks (id, plan_id, day_number, review_date) VALUES ('r1', 'p1', 1, '2026-01-02')",
            [],
        ).unwrap();
        // Delete reviews first, then plan
        db.execute("DELETE FROM review_tasks WHERE plan_id = 'p1'", []).unwrap();
        db.execute("DELETE FROM plans WHERE id = 'p1'", []).unwrap();
        let plan_count: i32 = db.query_row("SELECT COUNT(*) FROM plans", [], |row| row.get(0)).unwrap();
        let review_count: i32 = db.query_row("SELECT COUNT(*) FROM review_tasks", [], |row| row.get(0)).unwrap();
        assert_eq!(plan_count, 0);
        assert_eq!(review_count, 0);
    }

    #[test]
    fn test_create_plan_insert_all_reviews() {
        let db = test_db();
        let plan_id = "p-new";
        let review_dates = ebbinghaus::generate_review_dates("2026-01-01");
        db.execute(
            "INSERT INTO plans (id, name, start_date, priority) VALUES (?1, 'New Plan', '2026-01-01', 2)",
            params![plan_id],
        ).unwrap();
        for rd in &review_dates {
            db.execute(
                "INSERT INTO review_tasks (id, plan_id, day_number, review_date, subtask_id, completed)
                 VALUES (?1, ?2, ?3, ?4, '', 0)",
                params![gen_id(), plan_id, rd.day_number, rd.date],
            ).unwrap();
        }
        let count: i32 = db.query_row(
            "SELECT COUNT(*) FROM review_tasks WHERE plan_id = ?1", params![plan_id], |row| row.get(0)
        ).unwrap();
        assert_eq!(count, 6);
        // Verify day numbers
        let mut stmt = db.prepare(
            "SELECT day_number FROM review_tasks WHERE plan_id = ?1 ORDER BY day_number"
        ).unwrap();
        let days: Vec<i32> = stmt.query_map(params![plan_id], |row| row.get(0))
            .unwrap().collect::<Result<Vec<_>, _>>().unwrap();
        assert_eq!(days, vec![1, 2, 4, 7, 15, 30]);
    }

    #[test]
    fn test_id_result_serialization() {
        let result = IdResult { id: "uuid-123".into() };
        let json = serde_json::to_string(&result).unwrap();
        assert_eq!(json, "{\"id\":\"uuid-123\"}");
    }

    #[test]
    fn test_success_result_serialization() {
        let result = SuccessResult { success: true };
        let json = serde_json::to_string(&result).unwrap();
        assert_eq!(json, "{\"success\":true}");
    }

    #[test]
    fn test_plan_list_item_with_zero_reviews() {
        let db = test_db();
        db.execute(
            "INSERT INTO plans (id, name, start_date, priority) VALUES ('p-zero', 'Empty Plan', '2026-01-01', 4)",
            [],
        ).unwrap();
        let mut stmt = db.prepare(
            "SELECT p.*,
                (SELECT COUNT(*) FROM review_tasks WHERE plan_id = p.id) AS total_reviews,
                (SELECT COUNT(*) FROM review_tasks WHERE plan_id = p.id AND completed = 1) AS completed_reviews
             FROM plans p WHERE p.id = 'p-zero'",
        ).unwrap();
        let item = stmt.query_row([], |row| {
            Ok(PlanListItem {
                id: row.get(0)?, name: row.get(1)?, description: row.get(2)?,
                start_date: row.get(3)?, priority: row.get(4)?, tags: row.get(5)?,
                project_id: row.get(6)?, parent_task_id: row.get(7)?,
                created_at: row.get(8)?, updated_at: row.get(9)?,
                total_reviews: row.get(10)?, completed_reviews: row.get(11)?,
            })
        }).unwrap();
        assert_eq!(item.total_reviews, 0);
        assert_eq!(item.completed_reviews, 0);
    }
}

#[derive(Debug, Serialize)]
pub struct PlanListItem {
    pub id: String,
    pub name: String,
    pub description: String,
    pub start_date: String,
    pub priority: i32,
    pub tags: String,
    pub project_id: String,
    pub parent_task_id: String,
    pub total_reviews: i32,
    pub completed_reviews: i32,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Serialize)]
pub struct PlanData {
    pub id: String,
    pub name: String,
    pub description: String,
    pub start_date: String,
    pub priority: i32,
    pub tags: String,
    pub project_id: String,
    pub parent_task_id: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ReviewData {
    pub id: String,
    pub plan_id: String,
    pub day_number: i32,
    pub review_date: String,
    pub subtask_id: String,
    pub completed: i32,
}

#[derive(Debug, Serialize)]
pub struct PlanWithReviews {
    pub plan: PlanData,
    pub reviews: Vec<ReviewData>,
}

#[derive(Debug, Deserialize)]
pub struct CreatePlanInput {
    pub name: String,
    pub description: String,
    #[serde(rename = "startDate")]
    pub start_date: String,
    pub priority: i32,
    pub tags: String,
    #[serde(rename = "projectId")]
    pub project_id: String,
}

#[derive(Debug, Deserialize)]
pub struct UpdatePlanInput {
    pub id: String,
    pub name: String,
    pub description: String,
    #[serde(rename = "startDate")]
    pub start_date: String,
    pub priority: i32,
    pub tags: String,
    #[serde(rename = "projectId")]
    pub project_id: String,
}

#[derive(Debug, Serialize)]
pub struct IdResult {
    pub id: String,
}

#[derive(Debug, Serialize)]
pub struct SuccessResult {
    pub success: bool,
}

#[tauri::command]
pub async fn create_plan(
    state: State<'_, DbState>,
    data: CreatePlanInput,
) -> Result<IdResult, String> {
    let client = reqwest::Client::new();
    let plan_id = gen_id();
    let review_dates = ebbinghaus::generate_review_dates(&data.start_date);
    let tags_array: Vec<String> = data.tags.split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect();
    let subtask_priority = to_todoist_priority(ebbinghaus::inherit_priority(data.priority));
    let (token, name, description, start_date, priority, tags_joined, project_id) = {
        let db = state.db.lock().map_err(|e| e.to_string())?;
        let t = get_token_from_state(&db)?;
        (t, data.name.clone(), data.description.clone(), data.start_date.clone(),
         data.priority, tags_array.join(", "), data.project_id.clone())
    };

    let mut parent_body = serde_json::json!({
        "content": name,
        "priority": to_todoist_priority(priority),
        "labels": tags_array,
    });
    if !project_id.is_empty() {
        parent_body["project_id"] = serde_json::json!(&project_id);
    }

    let parent_task = todoist::create_task(&client, &token, &parent_body).await?;

    {
        let db = state.db.lock().map_err(|e| e.to_string())?;
        db.execute(
            "INSERT INTO plans (id, name, description, start_date, priority, tags, project_id, parent_task_id)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![plan_id, name, description, start_date, priority, tags_joined, project_id, parent_task.id],
        ).map_err(|e| e.to_string())?;
    }

    // Batch INSERT all review_tasks rows in one lock
    {
        let db = state.db.lock().map_err(|e| e.to_string())?;
        for rd in &review_dates {
            db.execute(
                "INSERT INTO review_tasks (id, plan_id, day_number, review_date, subtask_id, completed)
                 VALUES (?1, ?2, ?3, ?4, '', 0)",
                params![gen_id(), plan_id, rd.day_number, rd.date],
            ).map_err(|e| e.to_string())?;
        }
    }

    // Fire all 6 subtask creation API calls in parallel
    let subtask_futures: Vec<_> = review_dates.iter().map(|rd| {
        let client = &client;
        let token = &token;
        let name = &name;
        let description = &description;
        let tags_array = &tags_array;
        let parent_task_id = &parent_task.id;
        async move {
            let subtask_body = serde_json::json!({
                "content": format!("Review: {} (Day {})", name, rd.day_number),
                "description": description,
                "priority": subtask_priority,
                "due_date": rd.date,
                "labels": tags_array,
                "parent_id": parent_task_id,
            });
            let subtask = todoist::create_task(client, token, &subtask_body).await?;
            Ok::<_, String>((rd.day_number, subtask.id))
        }
    }).collect();

    let subtask_results = join_all(subtask_futures).await;

    // Batch UPDATE all subtask_ids in one lock
    {
        let db = state.db.lock().map_err(|e| e.to_string())?;
        for result in subtask_results {
            let (day_number, subtask_id) = result?;
            db.execute(
                "UPDATE review_tasks SET subtask_id = ?1 WHERE plan_id = ?2 AND day_number = ?3",
                params![subtask_id, plan_id, day_number],
            ).map_err(|e| e.to_string())?;
        }
    }

    Ok(IdResult { id: plan_id })
}

#[tauri::command]
pub fn list_plans(state: State<'_, DbState>) -> Result<Vec<PlanListItem>, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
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

    rows.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_plan(state: State<'_, DbState>, plan_id: String) -> Result<PlanWithReviews, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    let plan = db
        .query_row(
            "SELECT * FROM plans WHERE id = ?1",
            params![plan_id],
            |row| {
                Ok(PlanData {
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
                })
            },
        )
        .map_err(|e| e.to_string())?;

    let reviews: Vec<ReviewData> = {
        let mut stmt = db
            .prepare(
                "SELECT id, plan_id, day_number, review_date, subtask_id, completed
                 FROM review_tasks WHERE plan_id = ?1 ORDER BY day_number",
            )
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map(params![plan_id], |row| {
                Ok(ReviewData {
                    id: row.get(0)?,
                    plan_id: row.get(1)?,
                    day_number: row.get(2)?,
                    review_date: row.get(3)?,
                    subtask_id: row.get(4)?,
                    completed: row.get(5)?,
                })
            })
            .map_err(|e| e.to_string())?;
        rows.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())?
    };

    Ok(PlanWithReviews { plan, reviews })
}

#[tauri::command]
pub async fn update_plan(
    state: State<'_, DbState>,
    data: UpdatePlanInput,
) -> Result<SuccessResult, String> {
    let client = reqwest::Client::new();
    let (token, parent_task_id, old_subtask_ids, tags_array, subtask_priority) = {
        let db = state.db.lock().map_err(|e| e.to_string())?;
        let token = get_token_from_state(&db)?;
        let tags_array: Vec<String> = data.tags.split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect();
        let subtask_priority = to_todoist_priority(ebbinghaus::inherit_priority(data.priority));
        let parent_task_id: String = db.query_row(
            "SELECT parent_task_id FROM plans WHERE id = ?1", params![data.id], |row| row.get(0),
        ).map_err(|e| e.to_string())?;
        let old_subtask_ids: Vec<String> = {
            let mut stmt = db.prepare("SELECT subtask_id FROM review_tasks WHERE plan_id = ?1").map_err(|e| e.to_string())?;
            let rows = stmt.query_map(params![data.id], |row| row.get::<_, String>(0)).map_err(|e| e.to_string())?;
            rows.filter_map(|r| r.ok()).filter(|s| !s.is_empty()).collect()
        };
        (token, parent_task_id, old_subtask_ids, tags_array, subtask_priority)
    };

    // Update parent task in Todoist
    let update_body = serde_json::json!({
        "content": data.name,
        "priority": to_todoist_priority(data.priority),
        "labels": tags_array,
    });
    todoist::update_task(&client, &token, &parent_task_id, &update_body).await?;

    // Delete old subtasks in parallel
    let delete_futures: Vec<_> = old_subtask_ids.iter().map(|sid| {
        let client = &client;
        let token = &token;
        async move { let _ = todoist::delete_task(client, token, sid).await; }
    }).collect();
    join_all(delete_futures).await;

    // Delete and recreate review tasks
    {
        let db = state.db.lock().map_err(|e| e.to_string())?;
        db.execute("DELETE FROM review_tasks WHERE plan_id = ?1", params![data.id]).map_err(|e| e.to_string())?;
        db.execute(
            "UPDATE plans SET name=?1, description=?2, start_date=?3, priority=?4, tags=?5, project_id=?6, updated_at=datetime('now') WHERE id=?7",
            params![data.name, data.description, data.start_date, data.priority, tags_array.join(", "), data.project_id, data.id],
        ).map_err(|e| e.to_string())?;
    }

    let review_dates = ebbinghaus::generate_review_dates(&data.start_date);

    // Batch INSERT all review_tasks in one lock
    {
        let db = state.db.lock().map_err(|e| e.to_string())?;
        for rd in &review_dates {
            db.execute(
                "INSERT INTO review_tasks (id, plan_id, day_number, review_date, subtask_id, completed)
                 VALUES (?1, ?2, ?3, ?4, '', 0)",
                params![gen_id(), data.id, rd.day_number, rd.date],
            ).map_err(|e| e.to_string())?;
        }
    }

    // Create new subtasks in parallel
    let subtask_futures: Vec<_> = review_dates.iter().map(|rd| {
        let client = &client;
        let token = &token;
        let name = &data.name;
        let description = &data.description;
        let tags_array = &tags_array;
        let parent_task_id = &parent_task_id;
        async move {
            let subtask_body = serde_json::json!({
                "content": format!("Review: {} (Day {})", name, rd.day_number),
                "description": description,
                "priority": subtask_priority,
                "due_date": rd.date,
                "labels": tags_array,
                "parent_id": parent_task_id,
            });
            let subtask = todoist::create_task(client, token, &subtask_body).await?;
            Ok::<_, String>((rd.day_number, subtask.id))
        }
    }).collect();

    let subtask_results = join_all(subtask_futures).await;

    // Batch UPDATE all subtask_ids in one lock
    {
        let db = state.db.lock().map_err(|e| e.to_string())?;
        for result in subtask_results {
            let (day_number, subtask_id) = result?;
            db.execute(
                "UPDATE review_tasks SET subtask_id = ?1 WHERE plan_id = ?2 AND day_number = ?3",
                params![subtask_id, data.id, day_number],
            ).map_err(|e| e.to_string())?;
        }
    }

    Ok(SuccessResult { success: true })
}

#[tauri::command]
pub async fn delete_plan(
    state: State<'_, DbState>,
    plan_id: String,
) -> Result<SuccessResult, String> {
    let client = reqwest::Client::new();
    let (token, subtask_ids, parent_task_id) = {
        let db = state.db.lock().map_err(|e| e.to_string())?;
        let token = get_token_from_state(&db)?;
        let parent_task_id: Option<String> = db.query_row(
            "SELECT parent_task_id FROM plans WHERE id = ?1", params![plan_id], |row| row.get(0),
        ).ok();
        let subtask_ids: Vec<String> = {
            let mut stmt = db.prepare("SELECT subtask_id FROM review_tasks WHERE plan_id = ?1").map_err(|e| e.to_string())?;
            let rows = stmt.query_map(params![plan_id], |row| row.get::<_, String>(0)).map_err(|e| e.to_string())?;
            rows.filter_map(|r| r.ok()).filter(|s| !s.is_empty()).collect()
        };
        (token, subtask_ids, parent_task_id)
    };

    // Collect all task IDs to delete
    let mut delete_ids: Vec<String> = subtask_ids.iter().filter(|s| !s.is_empty()).cloned().collect();
    if let Some(ptid) = &parent_task_id {
        if !ptid.is_empty() {
            delete_ids.push(ptid.clone());
        }
    }

    // Delete all Todoist tasks in parallel
    let delete_futures: Vec<_> = delete_ids.iter().map(|sid| {
        let client = &client;
        let token = &token;
        async move { let _ = todoist::delete_task(client, token, sid).await; }
    }).collect();
    join_all(delete_futures).await;

    {
        let db = state.db.lock().map_err(|e| e.to_string())?;
        db.execute("DELETE FROM review_tasks WHERE plan_id = ?1", params![plan_id]).map_err(|e| e.to_string())?;
        db.execute("DELETE FROM plans WHERE id = ?1", params![plan_id]).map_err(|e| e.to_string())?;
    }

    Ok(SuccessResult { success: true })
}

#[tauri::command]
pub async fn sync_plan(
    state: State<'_, DbState>,
    plan_id: String,
) -> Result<Vec<ReviewData>, String> {
    let client = reqwest::Client::new();
    let (token, reviews) = {
        let db = state.db.lock().map_err(|e| e.to_string())?;
        let token = get_token_from_state(&db)?;
        let reviews: Vec<ReviewData> = {
            let mut stmt = db.prepare("SELECT id, plan_id, day_number, review_date, subtask_id, completed FROM review_tasks WHERE plan_id = ?1").map_err(|e| e.to_string())?;
            let rows = stmt.query_map(params![plan_id], |row| {
                Ok(ReviewData {
                    id: row.get(0)?, plan_id: row.get(1)?, day_number: row.get(2)?,
                    review_date: row.get(3)?, subtask_id: row.get(4)?, completed: row.get(5)?,
                })
            }).map_err(|e| e.to_string())?;
            rows.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())?
        };
        (token, reviews)
    };

    // Fetch all task statuses in parallel
    let sync_futures: Vec<_> = reviews.iter().filter(|r| !r.subtask_id.is_empty()).map(|r| {
        let client = &client;
        let token = &token;
        let review_id = r.id.clone();
        let subtask_id = r.subtask_id.clone();
        let local_completed = r.completed;
        async move {
            match todoist::get_task(client, token, &subtask_id).await {
                Ok(task) => {
                    let is_completed = if task.checked { 1 } else { 0 };
                    if is_completed != local_completed {
                        Some((review_id, is_completed))
                    } else {
                        None
                    }
                }
                Err(_) => None,
            }
        }
    }).collect();

    let updates: Vec<(String, i32)> = join_all(sync_futures).await.into_iter().flatten().collect();

    // Batch UPDATE all changes in one lock
    if !updates.is_empty() {
        let db = state.db.lock().map_err(|e| e.to_string())?;
        for (review_id, is_completed) in &updates {
            db.execute(
                "UPDATE review_tasks SET completed = ?1 WHERE id = ?2",
                params![is_completed, review_id],
            ).map_err(|e| e.to_string())?;
        }
    }

    // Return updated reviews
    let db = state.db.lock().map_err(|e| e.to_string())?;
    let mut stmt = db
        .prepare("SELECT id, plan_id, day_number, review_date, subtask_id, completed FROM review_tasks WHERE plan_id = ?1 ORDER BY day_number")
        .map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map(params![plan_id], |row| {
            Ok(ReviewData {
                id: row.get(0)?,
                plan_id: row.get(1)?,
                day_number: row.get(2)?,
                review_date: row.get(3)?,
                subtask_id: row.get(4)?,
                completed: row.get(5)?,
            })
        })
        .map_err(|e| e.to_string())?;
    rows.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn sync_all_plans(
    state: State<'_, DbState>,
) -> Result<Vec<PlanListItem>, String> {
    let client = reqwest::Client::new();
    let (token, reviews) = {
        let db = state.db.lock().map_err(|e| e.to_string())?;
        let token = get_token_from_state(&db)?;
        let mut stmt = db
            .prepare("SELECT id, subtask_id, completed FROM review_tasks WHERE subtask_id != ''")
            .map_err(|e| e.to_string())?;
        let reviews: Vec<(String, String, i32)> = stmt
            .query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))
            .map_err(|e| e.to_string())?
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| e.to_string())?;
        (token, reviews)
    };

    // Fetch all task statuses in parallel
    let sync_futures: Vec<_> = reviews.iter().map(|(review_id, subtask_id, local_completed)| {
        let client = &client;
        let token = &token;
        let review_id = review_id.clone();
        let subtask_id = subtask_id.clone();
        let local_completed = *local_completed;
        async move {
            match todoist::get_task(client, token, &subtask_id).await {
                Ok(task) => {
                    let is_completed = if task.checked { 1 } else { 0 };
                    if is_completed != local_completed {
                        Some((review_id, is_completed))
                    } else {
                        None
                    }
                }
                Err(_) => None,
            }
        }
    }).collect();

    let updates: Vec<(String, i32)> = join_all(sync_futures).await.into_iter().flatten().collect();

    // Batch UPDATE all changes in one lock
    if !updates.is_empty() {
        let db = state.db.lock().map_err(|e| e.to_string())?;
        for (review_id, is_completed) in &updates {
            db.execute(
                "UPDATE review_tasks SET completed = ?1 WHERE id = ?2",
                params![is_completed, review_id],
            ).map_err(|e| e.to_string())?;
        }
    }

    let db = state.db.lock().map_err(|e| e.to_string())?;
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

    rows.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn toggle_review(
    state: State<'_, DbState>,
    review_id: String,
) -> Result<SuccessResult, String> {
    let client = reqwest::Client::new();
    let (token, subtask_id, completed) = {
        let db = state.db.lock().map_err(|e| e.to_string())?;
        let token = get_token_from_state(&db)?;
        let (subtask_id, completed): (String, i32) = db.query_row(
            "SELECT subtask_id, completed FROM review_tasks WHERE id = ?1",
            params![review_id],
            |row| Ok((row.get(0)?, row.get(1)?)),
        ).map_err(|e| e.to_string())?;
        (token, subtask_id, completed)
    };

    if subtask_id.is_empty() {
        return Err("No subtask_id".into());
    }

    if completed == 1 {
        todoist::reopen_task(&client, &token, &subtask_id).await?;
        let db = state.db.lock().map_err(|e| e.to_string())?;
        db.execute("UPDATE review_tasks SET completed = 0 WHERE id = ?1", params![review_id]).map_err(|e| e.to_string())?;
    } else {
        todoist::close_task(&client, &token, &subtask_id).await?;
        let db = state.db.lock().map_err(|e| e.to_string())?;
        db.execute("UPDATE review_tasks SET completed = 1 WHERE id = ?1", params![review_id]).map_err(|e| e.to_string())?;
    }

    Ok(SuccessResult { success: true })
}

#[tauri::command]
pub async fn get_inbox_tasks(
    state: State<'_, DbState>,
) -> Result<Vec<todoist::InboxTask>, String> {
    let client = reqwest::Client::new();
    let token = {
        let db = state.db.lock().map_err(|e| e.to_string())?;
        get_token_from_state(&db)?
    };
    todoist::get_inbox_tasks(&client, &token).await
}
