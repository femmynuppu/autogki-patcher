use tauri::{AppHandle, Emitter};
use serde::{Deserialize, Serialize};
use crate::subprocess::run_streaming;

#[derive(Debug, Serialize, Deserialize)]
pub struct FlashResult {
    pub success: bool,
    pub error: Option<String>,
}

pub async fn do_flash(app: &AppHandle, boot_img: &str) -> Result<(), String> {
    let result = run_streaming(app, "flash-log", "fastboot", &["flash", "boot", boot_img]).await?;
    if result.success {
        Ok(())
    } else {
        Err(result.stderr)
    }
}

#[tauri::command]
pub async fn flash_boot_img(
    app: AppHandle,
    boot_img_path: String,
) -> Result<FlashResult, String> {
    let _ = app.emit("flash-progress", serde_json::json!({ "step": "flashing", "pct": 30 }));

    match do_flash(&app, &boot_img_path).await {
        Ok(_) => {
            let _ = app.emit("flash-progress", serde_json::json!({ "step": "done", "pct": 100 }));
            // Update history entry status if it exists
            crate::commands::history::mark_flashed(&boot_img_path).await.ok();
            Ok(FlashResult { success: true, error: None })
        }
        Err(e) => Ok(FlashResult {
            success: false,
            error: Some(format!("Flash failed: {}", e)),
        })
    }
}
