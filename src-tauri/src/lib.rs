mod voice;
mod remote;
mod assistant;
mod ai;
mod alerts;
mod battery;
mod calendar;
mod clipboard;
mod hud;
mod input;
mod fx;
mod location;
mod lyrics;
mod media;
mod notch;
mod notify;
mod ocr;
mod presence;
mod settings;
mod store;
mod tray;
mod updates;
mod weather;
mod windows_mgr;

use std::sync::Mutex;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let loaded = settings::load_from(&settings::data_dir());
    tauri::Builder::default()
        // Debe ir primero: una segunda copia de nala.exe abre Ajustes en la que ya corre.
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            windows_mgr::open_settings(app);
        }))
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            Some(vec!["--autostart"]),
        ))
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .manage(settings::SettingsState(Mutex::new(loaded)))
        .manage(notch::NotchState::default())
        .manage(battery::PowerState::default())
        .manage(presence::PresenceState::default())
        .manage(media::MediaHolder::default())
        .manage(calendar::CalendarState::default())
        .manage(clipboard::ClipboardState::default())
        .manage(ai::AiState::default())
        .manage(lyrics::LyricsState(std::sync::Arc::new(lyrics::LyricsCache::new(settings::data_dir().join("lyrics")))))
        .invoke_handler(tauri::generate_handler![
            voice::voice_status,
            voice::voice_train_listen,
            voice::voice_open_speech_settings,
            remote::remote_info,
            remote::remote_new_token,
            assistant::actions::assistant_run,
            settings::get_settings,
            settings::set_settings,
            notch::set_hit_rect,
            notch::notch_keyboard,
            notch::list_monitors_cmd,
            notch::get_glass_mode,
            battery::get_power,
            presence::get_presence,
            windows_mgr::open_settings_cmd,
            media::get_media,
            media::media_control,
            lyrics::fetch_lyrics,
            store::load_data,
            store::save_data,
            store::backup_data,
            calendar::calendar_events,
            clipboard::clipboard_history,
            clipboard::clipboard_copy,
            clipboard::clipboard_clear,
            clipboard::path_info,
            clipboard::shelf_open,
            clipboard::shelf_copy,
            clipboard::shelf_drag_out,
            ocr::ocr_start,
            ocr::ocr_ready,
            ocr::ocr_finish,
            ocr::ocr_languages,
            ai::ai_status,
            ai::ai_set_key,
            ai::ai_clear_key,
            ai::ai_chat,
            ai::ai_cancel,
            fx::fx_rates,
            weather::weather_search,
            weather::weather_get,
            location::locate_me,
            updates::updates_status,
            updates::updates_check,
            updates::updates_install,
            notify::notify_status,
            notify::notify_request,
            notify::notify_open
        ])
        .setup(|app| {
            settings::sync_autostart_from_system(app.handle());
            tray::setup(app.handle())?;
            notch::setup(app.handle());
            presence::spawn(app.handle().clone());
            battery::spawn(app.handle().clone());
            media::spawn(app.handle().clone());
            hud::spawn(app.handle().clone());
            clipboard::spawn(app.handle().clone());
            ocr::register_shortcut(app.handle());
            ai::register_shortcut(app.handle());
            voice::apply(app.handle());
            voice::offline::spawn_wake(app.handle().clone());
            remote::apply(app.handle());
            calendar::spawn(app.handle().clone());
            notify::spawn(app.handle().clone());
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error al iniciar Nala");
}

#[cfg(test)]
mod tests {
    #[test]
    fn smoke() {
        assert_eq!(2 + 2, 4);
    }
}
