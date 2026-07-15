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
    pub is_completed: bool,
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
    pub is_completed: bool,
    pub parent_id: Option<String>,
    pub due: Option<DueDate>,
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
