use tauri::{AppHandle, Emitter};
use serde::{Deserialize, Serialize};
use chrono::Local;
use std::path::{Path, PathBuf};
use crate::commands::history::{append_history, HistoryEntry};
use crate::commands::settings::load_settings_internal;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct PatchOptions {
    pub boot_img_path: String,
    pub anykernel_path: String,
    pub auto_flash: bool,
    pub auto_reboot: bool,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct PatchResult {
    pub success: bool,
    pub output_path: Option<String>,
    pub output_name: Option<String>,
    pub error: Option<String>,
}

fn extract_kernel_version(path: &str) -> String {
    let filename = Path::new(path)
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("unknown");
    for part in filename.split('-') {
        if part.contains('.') && part.chars().next().map(|c| c.is_ascii_digit()).unwrap_or(false) {
            return part.to_string();
        }
    }
    "kernel".to_string()
}

fn smart_output_name(_kernel_version: &str) -> String {
    let now = Local::now();
    // User requested format: patched-GKI-[DDMMYYYY]-[HH.MM].img
    format!(
        "patched-GKI-{}-{}.img",
        now.format("%d%m%Y"),
        now.format("%H.%M")
    )
}

#[tauri::command]
pub async fn patch_boot_img(
    app: AppHandle,
    options: PatchOptions,
) -> Result<PatchResult, String> {
    let settings = load_settings_internal().await;
    let output_dir = PathBuf::from(&settings.output_folder);

    tokio::fs::create_dir_all(&output_dir).await
        .map_err(|e| format!("Cannot create output dir: {}", e))?;

    // Create a temp working directory for magiskboot intermediate files
    let work_dir = std::env::temp_dir().join(format!("autogki_patch_{}", uuid::Uuid::new_v4()));
    tokio::fs::create_dir_all(&work_dir).await
        .map_err(|e| format!("Cannot create work dir: {}", e))?;

    eprintln!("[DEBUG] Patching Boot IMG (Expert Flow): {}", options.boot_img_path);
    let _ = app.emit("patch-log", serde_json::json!({ "type": "info", "line": "Starting Expert Patch Flow..." }));

    // 1. Copy original boot to work dir
    let boot_name = "boot.img";
    let boot_in_work = work_dir.join(boot_name);
    tokio::fs::copy(&options.boot_img_path, &boot_in_work).await
        .map_err(|e| format!("Failed to copy source boot: {}", e))?;

    let _ = app.emit("patch-progress", serde_json::json!({ "step": "unpack", "pct": 10 }));
    let unpack = crate::subprocess::run_streaming_cwd(
        &app, "patch-log", "magiskboot",
        &["unpack", boot_name],
        Some(&work_dir)
    ).await?;

    if !unpack.success {
        let _ = tokio::fs::remove_dir_all(&work_dir).await;
        return Ok(PatchResult {
            success: false, output_path: None, output_name: None,
            error: Some(format!("magiskboot unpack failed:\n{}", unpack.stderr)),
        });
    }

    // Check if "kernel" file exists in work_dir after unpack
    if !work_dir.join("kernel").exists() {
        let _ = tokio::fs::remove_dir_all(&work_dir).await;
        return Err("magiskboot unpack did not produce a 'kernel' file.".to_string());
    }

    // 2. AnyKernel logic (Replace kernel) - Using ZIP crate
    if !options.anykernel_path.is_empty() {
        let _ = app.emit("patch-progress", serde_json::json!({ "step": "extract-kernel", "pct": 30 }));
        let anykernel_dir = work_dir.join("anykernel_zip");
        tokio::fs::create_dir_all(&anykernel_dir).await.ok();

        let _ = app.emit("patch-log", serde_json::json!({ "type": "info", "line": format!("Extracting AnyKernel: {}", options.anykernel_path) }));
        
        // Extract using zip crate
        let zip_file = std::fs::File::open(&options.anykernel_path).map_err(|e| format!("Failed to open AnyKernel zip: {}", e))?;
        let mut archive = zip::ZipArchive::new(zip_file).map_err(|e| format!("Invalid zip archive: {}", e))?;
        
        for i in 0..archive.len() {
            let mut file = archive.by_index(i).map_err(|e| e.to_string())?;
            let outpath = match file.enclosed_name() {
                Some(path) => anykernel_dir.join(path),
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

        // Search for kernel image - RECURSIVE using walkdir
        let mut kernel_found = false;
        for entry in walkdir::WalkDir::new(&anykernel_dir).into_iter().filter_map(|e| e.ok()) {
            if entry.file_type().is_file() {
                let name = entry.file_name().to_string_lossy().to_lowercase();
                if name == "image" || name == "zimage" || name == "image.gz" || name == "image.lz4" {
                    let path = entry.path();
                    eprintln!("[DEBUG] Found kernel in zip: {:?}", path);
                    let _ = app.emit("patch-log", serde_json::json!({ "type": "info", "line": format!("Found kernel: {}", name) }));
                    
                    // User manual step: "hapus kernel dari file boot.img"
                    let target_kernel = work_dir.join("kernel");
                    if target_kernel.exists() {
                        let _ = tokio::fs::remove_file(&target_kernel).await;
                    }
                    
                    // "lalu rename image > kernel"
                    tokio::fs::copy(&path, &target_kernel).await
                        .map_err(|e| format!("Failed to replace kernel: {}", e))?;
                    
                    kernel_found = true;
                    break;
                }
            }
        }
        
        if !kernel_found {
             let _ = app.emit("patch-log", serde_json::json!({ "type": "stderr", "line": "WARNING: No kernel found in zip!" }));
        }
    }

    // 3. Repack
    let _ = app.emit("patch-progress", serde_json::json!({ "step": "repack", "pct": 75 }));
    let _ = app.emit("patch-log", serde_json::json!({ "type": "info", "line": "Repacking boot image (this might take 3-5s)..." }));
    
    let repack = crate::subprocess::run_streaming_cwd(
        &app, "patch-log", "magiskboot",
        &["repack", boot_name],
        Some(&work_dir)
    ).await?;

    if !repack.success {
        let _ = tokio::fs::remove_dir_all(&work_dir).await;
        return Ok(PatchResult {
            success: false, output_path: None, output_name: None,
            error: Some(format!("magiskboot repack failed:\n{}", repack.stderr)),
        });
    }

    // 4. Handle Output with Retry Loop (detect new-boot.img)
    let new_boot = work_dir.join("new-boot.img");
    let mut found = false;
    for i in 0..10 {
        if new_boot.exists() {
            found = true;
            break;
        }
        eprintln!("[DEBUG] Waiting for new-boot.img (attempt {})...", i+1);
        tokio::time::sleep(std::time::Duration::from_millis(500)).await;
    }

    if !found {
        let _ = tokio::fs::remove_dir_all(&work_dir).await;
        return Err("magiskboot repack finished but new-boot.img was not found after 5s.".to_string());
    }

    let kernel_ver = extract_kernel_version(&options.boot_img_path);
    let output_name = smart_output_name(&kernel_ver);
    let output_path = output_dir.join(&output_name);

    tokio::fs::rename(&new_boot, &output_path).await
        .map_err(|e| format!("Failed to move patched image to output: {}", e))?;

    // Cleanup temp work dir
    let _ = tokio::fs::remove_dir_all(&work_dir).await;
    let _ = app.emit("patch-log", serde_json::json!({ "type": "info", "line": format!("SUCCESS: Saved to {}", output_name) }));

    let entry = HistoryEntry {
        id: uuid::Uuid::new_v4().to_string(),
        name: output_name.clone(),
        kernel_version: kernel_ver.clone(),
        anykernel: Path::new(&options.anykernel_path)
            .file_name().and_then(|s| s.to_str()).unwrap_or("none").to_string(),
        path: output_path.to_str().unwrap().to_string(),
        timestamp: Local::now().to_rfc3339(),
        status: "patched".to_string(),
    };
    append_history(entry).await.ok();

    let _ = app.emit("patch-progress", serde_json::json!({ "step": "done", "pct": 100 }));

    if options.auto_flash {
        let flash_result = super::flash::do_flash(&app, output_path.to_str().unwrap()).await;
        if options.auto_reboot && flash_result.is_ok() {
            let _ = crate::subprocess::run(&app, "fastboot", &["reboot"]).await;
        }
    }

    Ok(PatchResult {
        success: true,
        output_path: Some(output_path.to_str().unwrap().to_string()),
        output_name: Some(output_name),
        error: None,
    })
}