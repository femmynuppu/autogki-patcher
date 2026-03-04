use tauri::{AppHandle, Runtime};
use tauri_plugin_dialog::DialogExt;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Settings {
    pub output_folder: String,
    pub language: String,
    pub theme: String,
}

impl Default for Settings {
    fn default() -> Self {
        let docs = dirs_next::document_dir()
            .unwrap_or_else(|| PathBuf::from("."));
        Settings {
            output_folder: docs.join("AutoGKI").join("output").to_string_lossy().to_string(),
            language: "id".to_string(),
            theme: "dark".to_string(),
        }
    }
}

fn settings_path() -> PathBuf {
    let docs = dirs_next::document_dir()
        .unwrap_or_else(|| PathBuf::from("."));
    docs.join("AutoGKI").join("settings.json")
}

pub async fn load_settings_internal() -> Settings {
    let path = settings_path();
    if !path.exists() { return Settings::default(); }
    match tokio::fs::read_to_string(&path).await {
        Ok(s) => serde_json::from_str(&s).unwrap_or_default(),
        Err(_) => Settings::default(),
    }
}

#[tauri::command]
pub async fn get_settings<R: Runtime>(_app: AppHandle<R>) -> Result<Settings, String> {
    Ok(load_settings_internal().await)
}

#[tauri::command]
pub async fn save_settings<R: Runtime>(
    _app: AppHandle<R>,
    settings: Settings,
) -> Result<(), String> {
    let path = settings_path();
    if let Some(parent) = path.parent() {
        tokio::fs::create_dir_all(parent).await.map_err(|e| e.to_string())?;
    }
    let json = serde_json::to_string_pretty(&settings).map_err(|e| e.to_string())?;
    tokio::fs::write(&path, json).await.map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn pick_output_folder<R: Runtime>(app: AppHandle<R>) -> Result<Option<String>, String> {
    let (tx, rx) = tokio::sync::oneshot::channel::<Option<tauri_plugin_dialog::FilePath>>();
    app.dialog().file().pick_folder(move |folder| {
        let _ = tx.send(folder);
    });
    let result = rx.await.map_err(|e| e.to_string())?;
    Ok(result.map(|p| p.to_string()))
}