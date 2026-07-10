use crate::database::{get_setting, set_setting};
use crate::todoist;
use crate::DbState;
use serde::Serialize;
use tauri::State;

#[derive(Serialize)]
pub struct ValidateResult {
    pub success: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

#[tauri::command]
pub async fn validate_token(
    state: State<'_, DbState>,
    token: String,
) -> Result<ValidateResult, String> {
    let client = reqwest::Client::new();
    match todoist::get_projects(&client, &token).await {
        Ok(_) => {
            let db = state.db.lock().map_err(|e| e.to_string())?;
            set_setting(&db, "todoist_token", &token);
            Ok(ValidateResult {
                success: true,
                error: None,
            })
        }
        Err(e) => Ok(ValidateResult {
            success: false,
            error: Some(e),
        }),
    }
}

#[tauri::command]
pub async fn get_projects(state: State<'_, DbState>) -> Result<Vec<todoist::Project>, String> {
    let token = {
        let db = state.db.lock().map_err(|e| e.to_string())?;
        get_setting(&db, "todoist_token")
            .ok_or_else(|| "Todoist API token not configured".to_string())?
    };
    let client = reqwest::Client::new();
    todoist::get_projects(&client, &token).await
}

#[tauri::command]
pub fn get_token(state: State<'_, DbState>) -> Result<String, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    Ok(get_setting(&db, "todoist_token").unwrap_or_default())
}

#[tauri::command]
pub fn get_default_project(state: State<'_, DbState>) -> Result<String, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    Ok(get_setting(&db, "default_project_id").unwrap_or_default())
}

#[tauri::command]
pub fn set_default_project(
    state: State<'_, DbState>,
    project_id: String,
) -> Result<(), String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    set_setting(&db, "default_project_id", &project_id);
    Ok(())
}
