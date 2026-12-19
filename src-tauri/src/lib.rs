mod commands;

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .manage(commands::AppState::default())
        .invoke_handler(tauri::generate_handler![commands::open_video, commands::recent_videos, commands::transcribe, commands::cancel_job, commands::make_preview, commands::add_name, commands::redo_caption, commands::names_list, commands::template_library, commands::list_fonts, commands::edit, commands::step, commands::export_info, commands::export_video, commands::render_frame])
        .run(tauri::generate_context!())
        .expect("Autocaption could not start");
}
