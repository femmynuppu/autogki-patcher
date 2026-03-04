use tauri::AppHandle;
// Removed unused run import
use crate::commands::adb::CmdResult;

async fn fb(app: AppHandle, args: &[&str]) -> Result<CmdResult, String> {
    let result = crate::subprocess::run_streaming(&app, "fastboot-tool-log", "fastboot", args).await?;
    Ok(CmdResult {
        success: result.success,
        output: result.stdout,
        error: if result.success { None } else { Some(result.stderr) },
    })
}

#[tauri::command]
pub async fn fastboot_reboot(app: AppHandle) -> Result<CmdResult, String> {
    fb(app, &["reboot"]).await
}

#[tauri::command]
pub async fn fastboot_reboot_bootloader(app: AppHandle) -> Result<CmdResult, String> {
    fb(app, &["reboot", "bootloader"]).await
}

#[tauri::command]
pub async fn fastboot_reboot_recovery(app: AppHandle) -> Result<CmdResult, String> {
    fb(app, &["reboot", "recovery"]).await
}

#[tauri::command]
pub async fn fastboot_reboot_fastbootd(app: AppHandle) -> Result<CmdResult, String> {
    fb(app, &["reboot", "fastboot"]).await
}

#[tauri::command]
pub async fn fastboot_erase_frp(app: AppHandle) -> Result<CmdResult, String> {
    fb(app, &["erase", "frp"]).await
}
