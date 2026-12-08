mod battery;
mod notch;
mod presence;
mod settings;

use std::sync::Mutex;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let loaded = settings::load_from(&settings::data_dir());
    tauri::Builder::default()
        .manage(settings::SettingsState(Mutex::new(loaded)))
        .manage(notch::NotchState::default())
        .manage(battery::PowerState::default())
        .manage(presence::PresenceState::default())
        .invoke_handler(tauri::generate_handler![
            settings::get_settings,
            settings::set_settings,
            notch::set_hit_rect,
            notch::list_monitors_cmd,
            notch::get_glass_mode,
            battery::get_power,
            presence::get_presence
        ])
        .setup(|app| {
            notch::setup(app.handle());
            presence::spawn(app.handle().clone());
            battery::spawn(app.handle().clone());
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
