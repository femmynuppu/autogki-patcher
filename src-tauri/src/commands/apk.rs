use tauri::{AppHandle, Emitter};
use serde::{Deserialize, Serialize};
use std::path::Path;
use crate::subprocess::run_streaming;

#[derive(Debug, Serialize, Deserialize, PartialEq)]
pub enum ApkType {
    Apk,
    Apks,
    Xapk,
    Unknown,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ApkDetectResult {
    pub apk_type: String,
    pub detected: bool,
}

#[derive(Debug, Serialize)]
pub struct InstallResult {
    pub success: bool,
    pub error: Option<String>,
}

/// Detect APK type: extension first, then magic bytes fallback
#[tauri::command]
pub async fn detect_apk_type(path: String) -> Result<ApkDetectResult, String> {
    let p = Path::new(&path);
    let ext = p.extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase();

    let apk_type = match ext.as_str() {
        "apk" => "APK".to_string(),
        "apks" => "APKS".to_string(),
        "xapk" => "XAPK".to_string(),
        _ => {
            // Byte-level check: read first bytes and look for ZIP signatures
            if let Ok(bytes) = tokio::fs::read(&path).await {
                if bytes.len() > 4 && &bytes[0..4] == b"PK\x03\x04" {
                    // It's a ZIP — check for manifest.json (XAPK) or toc.pb (APKS)
                    // Simple heuristic: try to treat as APK
                    "APK".to_string()
                } else {
                    "Unknown".to_string()
                }
            } else {
                "Unknown".to_string()
            }
        }
    };

    Ok(ApkDetectResult {
        detected: apk_type != "Unknown",
        apk_type,
    })
}

#[tauri::command]
pub async fn install_apk(
    app: AppHandle,
    path: String,
    apk_type: String,
) -> Result<InstallResult, String> {
    let _ = app.emit("apk-progress", serde_json::json!({ "step": "installing", "pct": 20 }));
    let _ = app.emit("apk-log", serde_json::json!({ "type": "info", "line": format!("Installing {} (Type: {})...", path, apk_type) }));

    let result = match apk_type.as_str() {
        "APK" => install_apk_standard(&app, &path).await,
        "APKS" => install_apks(&app, &path).await,
        "XAPK" => install_xapk(&app, &path).await,
        _ => Err("Unknown APK format".to_string()),
    };

    match result {
        Ok(_) => {
            let _ = app.emit("apk-progress", serde_json::json!({ "step": "done", "pct": 100 }));
            let _ = app.emit("apk-log", serde_json::json!({ "type": "info", "line": "Installation SUCCESSFUL." }));
            Ok(InstallResult { success: true, error: None })
        }
        Err(e) => {
            let _ = app.emit("apk-log", serde_json::json!({ "type": "stderr", "line": format!("Installation FAILED: {}", e) }));
            Ok(InstallResult { success: false, error: Some(e) })
        }
    }
}

async fn install_apk_standard(app: &AppHandle, path: &str) -> Result<(), String> {
    let result = run_streaming(app, "apk-log", "adb", &["install", "-r", path]).await?;
    if result.success { Ok(()) } else { Err(result.stderr) }
}

async fn install_apks(app: &AppHandle, path: &str) -> Result<(), String> {
    // APKS is just a ZIP of APKs
    let work_dir = std::env::temp_dir().join(format!("autogki_apks_{}", uuid::Uuid::new_v4()));
    tokio::fs::create_dir_all(&work_dir).await
        .map_err(|e| format!("Cannot create temp dir: {}", e))?;

    let _ = app.emit("apk-log", serde_json::json!({ "type": "info", "line": "Extracting APKS bundle..." }));

    // Extract using zip crate
    let zip_file = std::fs::File::open(path).map_err(|e| format!("Failed to open APKS: {}", e))?;
    let mut archive = zip::ZipArchive::new(zip_file).map_err(|e| format!("Invalid zip: {}", e))?;
    
    for i in 0..archive.len() {
        let mut file = archive.by_index(i).map_err(|e| e.to_string())?;
        let outpath = match file.enclosed_name() {
            Some(path) => work_dir.join(path),
            None => continue,
        };
        if (*file.name()).ends_with('/') {
            std::fs::create_dir_all(&outpath).ok();
        } else {
            if let Some(p) = outpath.parent() {
                if !p.exists() { std::fs::create_dir_all(&p).ok(); }
            }
            let mut outfile = std::fs::File::create(&outpath).map_err(|e| e.to_string())?;
            std::io::copy(&mut file, &mut outfile).map_err(|e| e.to_string())?;
        }
    }

    // Find all APKs - RECURSIVE
    let mut apk_paths = Vec::new();
    for entry in walkdir::WalkDir::new(&work_dir).into_iter().filter_map(|e| e.ok()) {
        if entry.file_type().is_file() {
            if entry.path().extension().and_then(|e| e.to_str()) == Some("apk") {
                apk_paths.push(entry.path().to_str().unwrap().to_string());
            }
        }
    }

    if apk_paths.is_empty() {
        let _ = tokio::fs::remove_dir_all(&work_dir).await;
        return Err("No APK files found in APKS bundle".to_string());
    }

    let mut args = vec!["install-multiple", "-r"];
    let path_refs: Vec<&str> = apk_paths.iter().map(|s| s.as_str()).collect();
    args.extend(path_refs);

    let _ = app.emit("apk-log", serde_json::json!({ "type": "info", "line": format!("Found {} APKs to install.", apk_paths.len()) }));
    let result = run_streaming(app, "apk-log", "adb", &args).await?;

    // Cleanup
    let _ = tokio::fs::remove_dir_all(&work_dir).await;

    if result.success { Ok(()) } else { Err(result.stderr) }
}

async fn install_xapk(app: &AppHandle, path: &str) -> Result<(), String> {
    let work_dir = std::env::temp_dir().join(format!("autogki_xapk_{}", uuid::Uuid::new_v4()));
    tokio::fs::create_dir_all(&work_dir).await
        .map_err(|e| format!("Cannot create temp dir: {}", e))?;

    let _ = app.emit("apk-log", serde_json::json!({ "type": "info", "line": "Extracting XAPK..." }));

    let zip_file = std::fs::File::open(path).map_err(|e| format!("Failed to open XAPK: {}", e))?;
    let mut archive = zip::ZipArchive::new(zip_file).map_err(|e| format!("Invalid zip: {}", e))?;
    
    for i in 0..archive.len() {
        let mut file = archive.by_index(i).map_err(|e| e.to_string())?;
        let outpath = match file.enclosed_name() {
            Some(path) => work_dir.join(path),
            None => continue,
        };
        if (*file.name()).ends_with('/') {
            std::fs::create_dir_all(&outpath).ok();
        } else {
            if let Some(p) = outpath.parent() {
                if !p.exists() { std::fs::create_dir_all(&p).ok(); }
            }
            let mut outfile = std::fs::File::create(&outpath).map_err(|e| e.to_string())?;
            std::io::copy(&mut file, &mut outfile).map_err(|e| e.to_string())?;
        }
    }

    // Find all APKs
    let mut apk_paths = Vec::new();
    for entry in walkdir::WalkDir::new(&work_dir).into_iter().filter_map(|e| e.ok()) {
        if entry.file_type().is_file() {
            if entry.path().extension().and_then(|e| e.to_str()) == Some("apk") {
                apk_paths.push(entry.path().to_str().unwrap().to_string());
            }
        }
    }

    if apk_paths.is_empty() {
        let _ = tokio::fs::remove_dir_all(&work_dir).await;
        return Err("No APK files found in XAPK".to_string());
    }

    let mut args = vec!["install-multiple", "-r"];
    let path_refs: Vec<&str> = apk_paths.iter().map(|s| s.as_str()).collect();
    args.extend(path_refs);

    let _ = app.emit("apk-log", serde_json::json!({ "type": "info", "line": format!("Found {} APKs to install.", apk_paths.len()) }));
    let result = run_streaming(app, "apk-log", "adb", &args).await?;

    // Cleanup
    let _ = tokio::fs::remove_dir_all(&work_dir).await;

    if result.success { Ok(()) } else { Err(result.stderr) }
}
