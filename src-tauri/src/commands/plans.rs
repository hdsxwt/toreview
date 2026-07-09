use crate::database::{get_setting, set_setting};
use crate::ebbinghaus;
use crate::todoist;
use crate::DbState;
use rusqlite::params;
use serde::{Deserialize, Serialize};
use tauri::State;
use uuid::Uuid;

fn get_token_from_state(db: &rusqlite::Connection) -> Result<String, String> {
    get_setting(db, "todoist_token")
        .ok_or_else(|| "Todoist API token not configured".to_string())
}

fn gen_id() -> String {
    Uuid::new_v4().to_string()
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
    let db = state.db.lock().map_err(|e| e.to_string())?;
    let token = get_token_from_state(&db)?;

    let plan_id = gen_id();
    let review_dates = ebbinghaus::generate_review_dates(&data.start_date);
    let tags_array: Vec<String> = data
        .tags
        .split(',')
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();
    let subtask_priority = ebbinghaus::inherit_priority(data.priority);

    let mut parent_body = serde_json::json!({
        "content": data.name,
        "description": data.description,
        "priority": data.priority,
        "labels": tags_array,
    });
    if !data.project_id.is_empty() {
        parent_body["project_id"] = serde_json::json!(data.project_id);
    }

    let parent_task = todoist::create_task(&client, &token, &parent_body).await?;

    drop(db);
    {
        let db = state.db.lock().map_err(|e| e.to_string())?;
        db.execute(
            "INSERT INTO plans (id, name, description, start_date, priority, tags, project_id, parent_task_id)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                plan_id,
                data.name,
                data.description,
                data.start_date,
                data.priority,
                tags_array.join(", "),
                data.project_id,
                parent_task.id,
            ],
        )
        .map_err(|e| e.to_string())?;

        for rd in &review_dates {
            db.execute(
                "INSERT INTO review_tasks (id, plan_id, day_number, review_date, subtask_id, completed)
                 VALUES (?1, ?2, ?3, ?4, '', 0)",
                params![gen_id(), plan_id, rd.day_number, rd.date],
            )
            .map_err(|e| e.to_string())?;

            let subtask_body = serde_json::json!({
                "content": format!("Review: {} (Day {})", data.name, rd.day_number),
                "priority": subtask_priority,
                "due_date": rd.date,
                "labels": tags_array,
                "parent_id": parent_task.id,
            });
            let subtask = todoist::create_task(&client, &token, &subtask_body).await?;

            db.execute(
                "UPDATE review_tasks SET subtask_id = ?1 WHERE plan_id = ?2 AND day_number = ?3",
                params![subtask.id, plan_id, rd.day_number],
            )
            .map_err(|e| e.to_string())?;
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
    let db = state.db.lock().map_err(|e| e.to_string())?;
    let token = get_token_from_state(&db)?;

    let tags_array: Vec<String> = data
        .tags
        .split(',')
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();
    let subtask_priority = ebbinghaus::inherit_priority(data.priority);

    // Get parent_task_id
    let parent_task_id: String = db
        .query_row(
            "SELECT parent_task_id FROM plans WHERE id = ?1",
            params![data.id],
            |row| row.get(0),
        )
        .map_err(|e| e.to_string())?;

    // Update parent task in Todoist
    let update_body = serde_json::json!({
        "content": data.name,
        "description": data.description,
        "priority": data.priority,
        "labels": tags_array,
    });
    todoist::update_task(&client, &token, &parent_task_id, &update_body).await?;

    // Delete old subtasks from Todoist
    let old_subtask_ids: Vec<String> = {
        let mut stmt = db
            .prepare("SELECT subtask_id FROM review_tasks WHERE plan_id = ?1")
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map(params![data.id], |row| row.get::<_, String>(0))
            .map_err(|e| e.to_string())?;
        rows.filter_map(|r| r.ok()).filter(|s| !s.is_empty()).collect()
    };
    for sid in &old_subtask_ids {
        let _ = todoist::delete_task(&client, &token, sid).await;
    }

    // Delete and recreate review tasks
    db.execute("DELETE FROM review_tasks WHERE plan_id = ?1", params![data.id])
        .map_err(|e| e.to_string())?;

    db.execute(
        "UPDATE plans SET name=?1, description=?2, start_date=?3, priority=?4, tags=?5, project_id=?6,
         updated_at=datetime('now') WHERE id=?7",
        params![
            data.name,
            data.description,
            data.start_date,
            data.priority,
            tags_array.join(", "),
            data.project_id,
            data.id,
        ],
    )
    .map_err(|e| e.to_string())?;

    let review_dates = ebbinghaus::generate_review_dates(&data.start_date);
    for rd in &review_dates {
        db.execute(
            "INSERT INTO review_tasks (id, plan_id, day_number, review_date, subtask_id, completed)
             VALUES (?1, ?2, ?3, ?4, '', 0)",
            params![gen_id(), data.id, rd.day_number, rd.date],
        )
        .map_err(|e| e.to_string())?;

        let subtask_body = serde_json::json!({
            "content": format!("Review: {} (Day {})", data.name, rd.day_number),
            "priority": subtask_priority,
            "due_date": rd.date,
            "labels": tags_array,
            "parent_id": parent_task_id,
        });
        let subtask = todoist::create_task(&client, &token, &subtask_body).await?;

        db.execute(
            "UPDATE review_tasks SET subtask_id = ?1 WHERE plan_id = ?2 AND day_number = ?3",
            params![subtask.id, data.id, rd.day_number],
        )
        .map_err(|e| e.to_string())?;
    }

    Ok(SuccessResult { success: true })
}

#[tauri::command]
pub async fn delete_plan(
    state: State<'_, DbState>,
    plan_id: String,
) -> Result<SuccessResult, String> {
    let client = reqwest::Client::new();
    let db = state.db.lock().map_err(|e| e.to_string())?;
    let token = get_token_from_state(&db)?;

    let parent_task_id: Option<String> = db
        .query_row(
            "SELECT parent_task_id FROM plans WHERE id = ?1",
            params![plan_id],
            |row| row.get(0),
        )
        .ok();

    // Delete subtasks from Todoist
    let subtask_ids: Vec<String> = {
        let mut stmt = db
            .prepare("SELECT subtask_id FROM review_tasks WHERE plan_id = ?1")
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map(params![plan_id], |row| row.get::<_, String>(0))
            .map_err(|e| e.to_string())?;
        rows.filter_map(|r| r.ok()).filter(|s| !s.is_empty()).collect()
    };
    for sid in &subtask_ids {
        let _ = todoist::delete_task(&client, &token, sid).await;
    }
    if let Some(ptid) = &parent_task_id {
        if !ptid.is_empty() {
            let _ = todoist::delete_task(&client, &token, ptid).await;
        }
    }

    db.execute("DELETE FROM review_tasks WHERE plan_id = ?1", params![plan_id])
        .map_err(|e| e.to_string())?;
    db.execute("DELETE FROM plans WHERE id = ?1", params![plan_id])
        .map_err(|e| e.to_string())?;

    Ok(SuccessResult { success: true })
}

#[tauri::command]
pub async fn sync_plan(
    state: State<'_, DbState>,
    plan_id: String,
) -> Result<Vec<ReviewData>, String> {
    let client = reqwest::Client::new();
    let db = state.db.lock().map_err(|e| e.to_string())?;
    let token = get_token_from_state(&db)?;

    let reviews: Vec<ReviewData> = {
        let mut stmt = db
            .prepare("SELECT id, plan_id, day_number, review_date, subtask_id, completed FROM review_tasks WHERE plan_id = ?1")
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
    drop(db);

    for r in &reviews {
        if r.subtask_id.is_empty() {
            continue;
        }
        if let Ok(task) = todoist::get_task(&client, &token, &r.subtask_id).await {
            let is_completed = if task.is_completed { 1 } else { 0 };
            if is_completed != r.completed {
                let db = state.db.lock().map_err(|e| e.to_string())?;
                db.execute(
                    "UPDATE review_tasks SET completed = ?1 WHERE id = ?2",
                    params![is_completed, r.id],
                )
                .map_err(|e| e.to_string())?;
            }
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
pub async fn toggle_review(
    state: State<'_, DbState>,
    review_id: String,
) -> Result<SuccessResult, String> {
    let client = reqwest::Client::new();
    let db = state.db.lock().map_err(|e| e.to_string())?;
    let token = get_token_from_state(&db)?;

    let (subtask_id, completed): (String, i32) = db
        .query_row(
            "SELECT subtask_id, completed FROM review_tasks WHERE id = ?1",
            params![review_id],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .map_err(|e| e.to_string())?;

    if subtask_id.is_empty() {
        return Err("No subtask_id".into());
    }

    if completed == 1 {
        todoist::reopen_task(&client, &token, &subtask_id).await?;
        db.execute(
            "UPDATE review_tasks SET completed = 0 WHERE id = ?1",
            params![review_id],
        )
        .map_err(|e| e.to_string())?;
    } else {
        todoist::close_task(&client, &token, &subtask_id).await?;
        db.execute(
            "UPDATE review_tasks SET completed = 1 WHERE id = ?1",
            params![review_id],
        )
        .map_err(|e| e.to_string())?;
    }

    Ok(SuccessResult { success: true })
}
