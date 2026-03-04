use tauri::AppHandle;
use crate::device::{DeviceState, poll_once, polling_loop};

#[tauri::command]
pub async fn get_device_status(
    _app: AppHandle,
) -> Result<DeviceState, String> {
    Ok(poll_once(&_app).await)
}

#[tauri::command]
pub async fn start_device_polling(
    app: AppHandle,
) -> Result<(), String> {
    tauri::async_runtime::spawn(async move {
        polling_loop(app).await;
    });
    Ok(())
}
