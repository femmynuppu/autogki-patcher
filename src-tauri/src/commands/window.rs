use tauri::{AppHandle, Manager, Runtime};

#[tauri::command]
pub async fn minimize_window<R: Runtime>(app: AppHandle<R>) -> Result<(), String> {
    app.get_webview_window("main")
        .ok_or("Window not found")?
        .minimize()
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn maximize_window<R: Runtime>(app: AppHandle<R>) -> Result<(), String> {
    app.get_webview_window("main")
        .ok_or("Window not found")?
        .maximize()
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn close_window<R: Runtime>(app: AppHandle<R>) -> Result<(), String> {
    app.get_webview_window("main")
        .ok_or("Window not found")?
        .close()
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn toggle_maximize<R: Runtime>(app: AppHandle<R>) -> Result<bool, String> {
    let win = app.get_webview_window("main").ok_or("Window not found")?;
    let is_max = win.is_maximized().map_err(|e| e.to_string())?;
    if is_max {
        win.unmaximize().map_err(|e| e.to_string())?;
    } else {
        win.maximize().map_err(|e| e.to_string())?;
    }
    Ok(!is_max)
}
