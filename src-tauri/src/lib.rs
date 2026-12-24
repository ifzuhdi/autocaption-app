mod commands;

use tauri::Manager;

/// The identifier up to 0.1.5, whose data folder holds the owner's recents, templates and names.
const OLD_IDENTIFIER: &str = "private.autocaption.app";

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .manage(commands::AppState::default())
        .setup(|app| {
            if let Ok(new) = app.path().app_data_dir() {
                subtitlein_core::carry::carry_over(&new.with_file_name(OLD_IDENTIFIER), &new);
                subtitlein_core::export::clean_up(&commands::export_record(&new));
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![commands::open_video, commands::recent_videos, commands::transcribe, commands::cancel_job, commands::make_preview, commands::add_name, commands::names_list, commands::template_library, commands::list_fonts, commands::edit, commands::step, commands::export_info, commands::export_video, commands::render_frame, commands::model_status, commands::download_models, commands::cancel_download])
        .build(tauri::generate_context!())
        .expect("SubtitleIN could not start")
        .run(|app, event| {
            if let tauri::RunEvent::ExitRequested { api, .. } = event {
                if commands::stop_before_exit(app) {
                    api.prevent_exit();
                }
            }
        });
}
