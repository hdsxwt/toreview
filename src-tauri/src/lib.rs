mod commands;
mod database;
mod ebbinghaus;
mod todoist;

use tauri::Manager;
pub(crate) use database::DbState;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .setup(|app| {
            let app_data_dir = app
                .path()
                .app_data_dir()
                .expect("Failed to get app data dir");
            let db = database::init_db(app_data_dir);
            app.manage(DbState {
                db: std::sync::Mutex::new(db),
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::settings::validate_token,
            commands::settings::get_projects,
            commands::settings::get_token,
            commands::settings::get_default_project,
            commands::settings::set_default_project,
            commands::plans::create_plan,
            commands::plans::list_plans,
            commands::plans::get_plan,
            commands::plans::update_plan,
            commands::plans::delete_plan,
            commands::plans::sync_plan,
            commands::plans::sync_all_plans,
            commands::plans::toggle_review,
            commands::stats::get_stats,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
