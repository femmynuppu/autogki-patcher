mod commands;
mod device;
mod history;
mod subprocess;

use std::sync::Mutex;
use device::DeviceState;

pub struct AppState {
    pub device: Mutex<DeviceState>,
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let state = AppState {
        device: Mutex::new(DeviceState::default()),
    };

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_shell::init())
        .manage(state)
        .invoke_handler(tauri::generate_handler![
            // Window
            commands::window::minimize_window,
            commands::window::maximize_window,
            commands::window::close_window,
            commands::window::toggle_maximize,
            // Patch
            commands::patch::patch_boot_img,
            // Flash
            commands::flash::flash_boot_img,
            // ADB
            commands::adb::adb_reboot,
            commands::adb::adb_reboot_bootloader,
            commands::adb::adb_reboot_recovery,
            commands::adb::adb_reboot_fastbootd,
            // Fastboot
            commands::fastboot::fastboot_reboot,
            commands::fastboot::fastboot_reboot_bootloader,
            commands::fastboot::fastboot_reboot_recovery,
            commands::fastboot::fastboot_reboot_fastbootd,
            commands::fastboot::fastboot_erase_frp,
            // APK
            commands::apk::install_apk,
            commands::apk::detect_apk_type,
            // History
            commands::history::get_history,
            commands::history::delete_history_entry,
            commands::history::clear_history,
            // Device
            commands::device::get_device_status,
            commands::device::start_device_polling,
            // Settings
            commands::settings::get_settings,
            commands::settings::save_settings,
            commands::settings::pick_output_folder,
        ])
        .setup(|app| {
            // Start device polling on launch
            let handle = app.handle().clone();
            tauri::async_runtime::spawn(async move {
                device::polling_loop(handle).await;
            });
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running AutoGKI Patcher");
}
