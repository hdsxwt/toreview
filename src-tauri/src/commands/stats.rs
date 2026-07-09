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
