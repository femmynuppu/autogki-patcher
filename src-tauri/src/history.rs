use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistoryEntry {
    pub id: String,
    pub name: String,
    pub kernel_version: String,
    pub anykernel: String,
    pub path: String,
    pub timestamp: String,
    pub status: String,
}

fn history_path() -> PathBuf {
    let base = dirs_next::document_dir()
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("AutoGKI").join("history.json")
}

pub async fn load_history() -> Vec<HistoryEntry> {
    let path = history_path();
    if !path.exists() { return vec![]; }
    match tokio::fs::read_to_string(&path).await {
        Ok(content) => serde_json::from_str(&content).unwrap_or_default(),
        Err(_) => {
            let _ = tokio::fs::remove_file(&path).await;
            vec![]
        }
    }
}

pub async fn save_history(entries: &[HistoryEntry]) -> Result<(), String> {
    let path = history_path();
    if let Some(parent) = path.parent() {
        tokio::fs::create_dir_all(parent).await.map_err(|e| e.to_string())?;
    }
    let json = serde_json::to_string_pretty(entries).map_err(|e| e.to_string())?;
    tokio::fs::write(&path, json).await.map_err(|e| e.to_string())
}
