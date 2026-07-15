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

#[cfg(test)]
mod tests {
    use super::*;
    use rusqlite::Connection;

    fn test_db() -> Connection {
        let db = Connection::open_in_memory().unwrap();
        db.execute_batch(
            "CREATE TABLE IF NOT EXISTS settings (
                key TEXT PRIMARY KEY, value TEXT NOT NULL
            );",
        )
        .unwrap();
        db
    }

    #[test]
    fn test_validate_result_success_serialization() {
        let result = ValidateResult {
            success: true,
            error: None,
        };
        let json = serde_json::to_string(&result).unwrap();
        assert!(json.contains("\"success\":true"));
        assert!(!json.contains("error"));
    }

    #[test]
    fn test_validate_result_failure_serialization() {
        let result = ValidateResult {
            success: false,
            error: Some("Invalid token".to_string()),
        };
        let json = serde_json::to_string(&result).unwrap();
        assert!(json.contains("\"success\":false"));
        assert!(json.contains("\"error\":\"Invalid token\""));
    }

    #[test]
    fn test_get_token_returns_default_when_not_set() {
        let db = test_db();
        let token = get_setting(&db, "todoist_token").unwrap_or_default();
        assert!(token.is_empty());
    }

    #[test]
    fn test_get_token_returns_value_when_set() {
        let db = test_db();
        set_setting(&db, "todoist_token", "my-api-token");
        let token = get_setting(&db, "todoist_token").unwrap();
        assert_eq!(token, "my-api-token");
    }

    #[test]
    fn test_get_default_project_returns_default_when_not_set() {
        let db = test_db();
        let project = get_setting(&db, "default_project_id").unwrap_or_default();
        assert!(project.is_empty());
    }

    #[test]
    fn test_get_default_project_returns_value_when_set() {
        let db = test_db();
        set_setting(&db, "default_project_id", "proj-456");
        let project = get_setting(&db, "default_project_id").unwrap();
        assert_eq!(project, "proj-456");
    }

    #[test]
    fn test_set_default_project_overwrites() {
        let db = test_db();
        set_setting(&db, "default_project_id", "old-project");
        set_setting(&db, "default_project_id", "new-project");
        let project = get_setting(&db, "default_project_id").unwrap();
        assert_eq!(project, "new-project");
    }

    #[test]
    fn test_setting_value_with_special_characters() {
        let db = test_db();
        set_setting(&db, "todoist_token", "abc/+=!@#$%^&*()");
        let token = get_setting(&db, "todoist_token").unwrap();
        assert_eq!(token, "abc/+=!@#$%^&*()");
    }

    #[test]
    fn test_settings_independent_keys() {
        let db = test_db();
        set_setting(&db, "todoist_token", "token-1");
        set_setting(&db, "default_project_id", "proj-1");
        assert_eq!(get_setting(&db, "todoist_token").unwrap(), "token-1");
        assert_eq!(get_setting(&db, "default_project_id").unwrap(), "proj-1");
    }
}
