use tauri::AppHandle;
// Removed unused run import
use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct CmdResult {
    pub success: bool,
    pub output: String,
    pub error: Option<String>,
}

async fn adb(app: AppHandle, args: &[&str]) -> Result<CmdResult, String> {
    let result = crate::subprocess::run_streaming(&app, "adb-tool-log", "adb", args).await?;
    Ok(CmdResult {
        success: result.success,
        output: result.stdout,
        error: if result.success { None } else { Some(result.stderr) },
    })
}

#[tauri::command]
pub async fn adb_reboot(app: AppHandle) -> Result<CmdResult, String> {
    adb(app, &["reboot"]).await
}

#[tauri::command]
pub async fn adb_reboot_bootloader(app: AppHandle) -> Result<CmdResult, String> {
    adb(app, &["reboot", "bootloader"]).await
}

#[tauri::command]
pub async fn adb_reboot_recovery(app: AppHandle) -> Result<CmdResult, String> {
    adb(app, &["reboot", "recovery"]).await
}

#[tauri::command]
pub async fn adb_reboot_fastbootd(app: AppHandle) -> Result<CmdResult, String> {
    adb(app, &["reboot", "fastboot"]).await
}
