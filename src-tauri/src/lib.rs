mod agents; mod bridge; mod commands; mod db; mod gonka; mod models; mod ops; mod orchestrator; mod router; mod secrets;
use std::sync::{Arc, Mutex};
use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let dir = app.path().app_data_dir().unwrap_or_else(|_| std::env::temp_dir());
            let db = db::Db::open(dir.join("titan.db")).expect("db");
            let key = secrets::load_key().ok().flatten();
            let gateway = gonka::GonkaGateway::new(key);
            let state = commands::AppState {
                gateway: Arc::new(tokio::sync::Mutex::new(gateway)),
                router: Arc::new(Mutex::new(router::AutoModelRouter::new(vec![]))),
                db: Arc::new(db),
                bridge: Arc::new(Mutex::new(None)),
                pending_ops: Arc::new(Mutex::new(vec![])),
            };
            app.manage(state);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::set_api_key, commands::clear_api_key, commands::has_api_key,
            commands::test_connection, commands::fetch_models, commands::get_catalog,
            commands::route_model, commands::set_preferred_model, commands::list_agents,
            commands::get_usage, commands::get_history, commands::get_tasks,
            commands::get_system_map, commands::save_system_map, commands::start_bridge,
            commands::get_bridge_info, commands::generate_obby_plan, commands::generate_obby_ops,
            commands::get_pending_ops, commands::approve_and_queue_ops, commands::run_agent_task,
            commands::chat_with_model, commands::get_storage_info,
        ])
        .run(tauri::generate_context!())
        .expect("error while running TITAN AI STUDIO");
}
