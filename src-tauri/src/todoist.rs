use serde::{Deserialize, Serialize};
use std::collections::HashMap;

const BASE_URL: &str = "https://api.todoist.com/api/v1";

fn headers(token: &str) -> HashMap<String, String> {
    let mut m = HashMap::new();
    m.insert("Authorization".into(), format!("Bearer {}", token));
    m.insert("Content-Type".into(), "application/json".into());
    m
}

async fn request(
    client: &reqwest::Client,
    token: &str,
    method: reqwest::Method,
    path: &str,
) -> Result<serde_json::Value, String> {
    let url = format!("{}{}", BASE_URL, path);
    let res = client
        .request(method.clone(), &url)
        .header("Authorization", format!("Bearer {}", token))
        .send()
        .await
        .map_err(|e| format!("Request failed: {}", e))?;

    let status = res.status();
    if !status.is_success() {
        let text = res.text().await.unwrap_or_default();
        return Err(format!(
            "Todoist API {} {} failed ({}): {}",
            method, path, status.as_u16(), text
        ));
    }
    if status == reqwest::StatusCode::NO_CONTENT {
        return Ok(serde_json::Value::Null);
    }
    res.json().await.map_err(|e| format!("JSON parse error: {}", e))
}

async fn request_json(
    client: &reqwest::Client,
    token: &str,
    method: reqwest::Method,
    path: &str,
    body: Option<&serde_json::Value>,
) -> Result<serde_json::Value, String> {
    let url = format!("{}{}", BASE_URL, path);
    let mut req = client
        .request(method.clone(), &url)
        .header("Authorization", format!("Bearer {}", token))
        .header("Content-Type", "application/json");
    if let Some(b) = body {
        req = req.json(b);
    }
    let res = req.send().await.map_err(|e| format!("Request failed: {}", e))?;
    let status = res.status();
    if !status.is_success() {
        let text = res.text().await.unwrap_or_default();
        return Err(format!(
            "Todoist API {} {} failed ({}): {}",
            method, path, status.as_u16(), text
        ));
    }
    if status == reqwest::StatusCode::NO_CONTENT {
        return Ok(serde_json::Value::Null);
    }
    res.json().await.map_err(|e| format!("JSON parse error: {}", e))
}

#[derive(Debug, Deserialize)]
struct PaginatedResponse<T> {
    results: Vec<T>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Project {
    pub id: String,
    pub name: String,
}

pub async fn get_projects(
    client: &reqwest::Client,
    token: &str,
) -> Result<Vec<Project>, String> {
    let val = request(client, token, reqwest::Method::GET, "/projects").await?;
    let paginated: PaginatedResponse<Project> =
        serde_json::from_value(val).map_err(|e| format!("Parse error: {}", e))?;
    Ok(paginated.results)
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CreateTaskResponse {
    pub id: String,
}

pub async fn create_task(
    client: &reqwest::Client,
    token: &str,
    body: &serde_json::Value,
) -> Result<CreateTaskResponse, String> {
    let val = request_json(client, token, reqwest::Method::POST, "/tasks", Some(body)).await?;
    serde_json::from_value(val).map_err(|e| format!("Parse error: {}", e))
}

pub async fn update_task(
    client: &reqwest::Client,
    token: &str,
    task_id: &str,
    body: &serde_json::Value,
) -> Result<(), String> {
    request_json(
        client,
        token,
        reqwest::Method::POST,
        &format!("/tasks/{}", task_id),
        Some(body),
    )
    .await?;
    Ok(())
}

pub async fn close_task(
    client: &reqwest::Client,
    token: &str,
    task_id: &str,
) -> Result<(), String> {
    request(client, token, reqwest::Method::POST, &format!("/tasks/{}/close", task_id)).await?;
    Ok(())
}

pub async fn reopen_task(
    client: &reqwest::Client,
    token: &str,
    task_id: &str,
) -> Result<(), String> {
    request(
        client,
        token,
        reqwest::Method::POST,
        &format!("/tasks/{}/reopen", task_id),
    )
    .await?;
    Ok(())
}

pub async fn delete_task(
    client: &reqwest::Client,
    token: &str,
    task_id: &str,
) -> Result<(), String> {
    request(
        client,
        token,
        reqwest::Method::DELETE,
        &format!("/tasks/{}", task_id),
    )
    .await?;
    Ok(())
}

#[derive(Debug, Serialize, Deserialize)]
#[allow(dead_code)]
pub struct TaskDetail {
    pub id: String,
    pub content: String,
    pub checked: bool,
    pub priority: i32,
    pub labels: Vec<String>,
    pub due: Option<DueDate>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct DueDate {
    pub date: String,
}

pub async fn get_task(
    client: &reqwest::Client,
    token: &str,
    task_id: &str,
) -> Result<TaskDetail, String> {
    let val = request(
        client,
        token,
        reqwest::Method::GET,
        &format!("/tasks/{}", task_id),
    )
    .await?;
    serde_json::from_value(val).map_err(|e| format!("Parse error: {}", e))
}

#[derive(Debug, Serialize, Deserialize)]
pub struct SubTaskInfo {
    pub id: String,
    pub content: String,
    pub checked: bool,
    pub parent_id: Option<String>,
    pub due: Option<DueDate>,
    #[serde(default)]
    pub project_id: Option<String>,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub priority: i32,
    #[serde(default)]
    pub labels: Vec<String>,
}

pub async fn get_all_tasks(
    client: &reqwest::Client,
    token: &str,
) -> Result<Vec<SubTaskInfo>, String> {
    let val = request(client, token, reqwest::Method::GET, "/tasks").await?;
    let paginated: PaginatedResponse<SubTaskInfo> =
        serde_json::from_value(val).map_err(|e| format!("Parse error: {}", e))?;
    Ok(paginated.results)
}

pub async fn get_inbox_tasks(
    client: &reqwest::Client,
    token: &str,
) -> Result<Vec<InboxTask>, String> {
    let projects = get_projects(client, token).await?;
    let inbox_id = projects.iter().find(|p| p.name == "Inbox").map(|p| p.id.clone());
    let all = get_all_tasks(client, token).await?;
    Ok(all.into_iter()
        .filter(|t| t.parent_id.is_none())
        .filter(|t| {
            if let Some(ref iid) = inbox_id {
                t.project_id.as_deref() == Some(iid.as_str())
            } else {
                t.project_id.is_none() || t.project_id.as_deref() == Some("")
            }
        })
        .map(|t| InboxTask {
            id: t.id,
            content: t.content,
            description: t.description,
            priority: if t.priority > 0 && t.priority <= 4 { 5 - t.priority } else { 4 },
            tags: t.labels.join(", "),
        })
        .collect())
}

#[derive(Debug, Serialize, Deserialize)]
pub struct InboxTask {
    pub id: String,
    pub content: String,
    pub description: String,
    pub priority: i32,
    pub tags: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_base_url_correct() {
        assert_eq!(BASE_URL, "https://api.todoist.com/api/v1");
    }

    #[test]
    fn test_headers_contains_auth() {
        let h = headers("test-token-123");
        assert_eq!(h.get("Authorization").unwrap(), "Bearer test-token-123");
        assert_eq!(h.get("Content-Type").unwrap(), "application/json");
    }

    #[test]
    fn test_deserialize_create_task_response() {
        let json = serde_json::json!({"id": "task-abc-123", "content": "Buy milk", "priority": 4});
        let resp: CreateTaskResponse = serde_json::from_value(json).unwrap();
        assert_eq!(resp.id, "task-abc-123");
    }

    #[test]
    fn test_deserialize_project() {
        let json = serde_json::json!({"id": "proj-1", "name": "My Project", "color": "red"});
        let proj: Project = serde_json::from_value(json).unwrap();
        assert_eq!(proj.id, "proj-1");
        assert_eq!(proj.name, "My Project");
    }

    #[test]
    fn test_deserialize_paginated_projects() {
        let json = serde_json::json!({
            "results": [
                {"id": "p1", "name": "Project 1"},
                {"id": "p2", "name": "Project 2"}
            ],
            "next_cursor": null
        });
        let paginated: PaginatedResponse<Project> = serde_json::from_value(json).unwrap();
        assert_eq!(paginated.results.len(), 2);
        assert_eq!(paginated.results[0].id, "p1");
        assert_eq!(paginated.results[1].name, "Project 2");
    }

    #[test]
    fn test_deserialize_paginated_empty() {
        let json = serde_json::json!({"results": [], "next_cursor": null});
        let paginated: PaginatedResponse<Project> = serde_json::from_value(json).unwrap();
        assert!(paginated.results.is_empty());
    }

    #[test]
    fn test_deserialize_task_detail_checked_true() {
        let json = serde_json::json!({
            "id": "task-1",
            "content": "Review Math",
            "checked": true,
            "priority": 2,
            "labels": ["math", "exam"],
            "due": {"date": "2026-01-02", "string": "Jan 2", "datetime": null, "timezone": null}
        });
        let task: TaskDetail = serde_json::from_value(json).unwrap();
        assert_eq!(task.id, "task-1");
        assert_eq!(task.content, "Review Math");
        assert!(task.checked);
        assert_eq!(task.priority, 2);
        assert_eq!(task.labels.len(), 2);
        assert_eq!(task.labels[0], "math");
        let due = task.due.unwrap();
        assert_eq!(due.date, "2026-01-02");
    }

    #[test]
    fn test_deserialize_task_detail_checked_false() {
        let json = serde_json::json!({
            "id": "task-2",
            "content": "Review Physics",
            "checked": false,
            "priority": 4,
            "labels": [],
            "due": null
        });
        let task: TaskDetail = serde_json::from_value(json).unwrap();
        assert!(!task.checked);
        assert!(task.due.is_none());
        assert!(task.labels.is_empty());
    }

    #[test]
    fn test_deserialize_task_detail_missing_checked_defaults_false() {
        let json = serde_json::json!({
            "id": "task-3",
            "content": "No checked field",
            "priority": 1,
            "labels": [],
            "due": null
        });
        let result: Result<TaskDetail, _> = serde_json::from_value(json);
        assert!(result.is_err(), "checked field is required, missing should error");
    }

    #[test]
    fn test_deserialize_subtask_info() {
        let json = serde_json::json!({
            "id": "sub-1",
            "content": "Review: Math (Day 1)",
            "checked": false,
            "parent_id": "parent-abc",
            "due": {"date": "2026-01-02"}
        });
        let subtask: SubTaskInfo = serde_json::from_value(json).unwrap();
        assert_eq!(subtask.id, "sub-1");
        assert!(!subtask.checked);
        assert_eq!(subtask.parent_id.unwrap(), "parent-abc");
        assert_eq!(subtask.due.unwrap().date, "2026-01-02");
    }

    #[test]
    fn test_deserialize_subtask_info_no_parent() {
        let json = serde_json::json!({
            "id": "sub-2",
            "content": "Top level task",
            "checked": true,
            "parent_id": null,
            "due": null
        });
        let subtask: SubTaskInfo = serde_json::from_value(json).unwrap();
        assert!(subtask.checked);
        assert!(subtask.parent_id.is_none());
        assert!(subtask.due.is_none());
    }

    #[test]
    fn test_due_date_deserialize() {
        let json = serde_json::json!({"date": "2026-12-31"});
        let due: DueDate = serde_json::from_value(json).unwrap();
        assert_eq!(due.date, "2026-12-31");
    }

    #[test]
    fn test_create_task_response_ignores_extra_fields() {
        let json = serde_json::json!({
            "id": "task-new",
            "content": "New Task",
            "priority": 4,
            "checked": false,
            "labels": [],
            "project_id": "proj-1"
        });
        let resp: CreateTaskResponse = serde_json::from_value(json).unwrap();
        assert_eq!(resp.id, "task-new");
    }

    #[test]
    fn test_paginated_response_ignores_next_cursor() {
        let json = serde_json::json!({
            "results": [{"id": "p1", "name": "P1"}],
            "next_cursor": "cursor-abc-123"
        });
        let paginated: PaginatedResponse<Project> = serde_json::from_value(json).unwrap();
        assert_eq!(paginated.results.len(), 1);
    }
}
