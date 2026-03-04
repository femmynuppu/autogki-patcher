use tauri::{AppHandle, Runtime};
use crate::history::{load_history, save_history};

pub use crate::history::HistoryEntry;

#[tauri::command]
pub async fn get_history<R: Runtime>(_app: AppHandle<R>) -> Result<Vec<HistoryEntry>, String> {
    Ok(load_history().await)
}

#[tauri::command]
pub async fn delete_history_entry<R: Runtime>(
    _app: AppHandle<R>,
    id: String,
) -> Result<bool, String> {
    let mut entries = load_history().await;
    let before = entries.len();
    entries.retain(|e| e.id != id);
    if entries.len() < before {
        save_history(&entries).await?;
        Ok(true)
    } else {
        Ok(false)
    }
}

#[tauri::command]
pub async fn clear_history<R: Runtime>(_app: AppHandle<R>) -> Result<(), String> {
    save_history(&[]).await
}

pub async fn append_history(entry: HistoryEntry) -> Result<(), String> {
    let mut entries = load_history().await;
    entries.insert(0, entry);
    entries.truncate(50);
    save_history(&entries).await
}

pub async fn mark_flashed(path: &str) -> Result<(), String> {
    let mut entries = load_history().await;
    for entry in entries.iter_mut() {
        if entry.path == path {
            entry.status = "flashed".to_string();
            break;
        }
    }
    save_history(&entries).await
}
