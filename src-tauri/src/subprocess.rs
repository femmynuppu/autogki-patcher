use std::process::Stdio;
use tokio::process::Command;
use tokio::io::{AsyncBufReadExt, BufReader};
use tauri::{AppHandle, Emitter, Manager};

#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;

const CREATE_NO_WINDOW: u32 = 0x08000000;

pub struct SubprocessResult {
    pub stdout: String,
    pub stderr: String,
    pub success: bool,
    pub exit_code: i32,
}

fn get_resource_bin(app: &AppHandle, name: &str) -> std::path::PathBuf {
    #[cfg(target_os = "windows")]
    let ext = ".exe";
    #[cfg(not(target_os = "windows"))]
    let ext = "";

    let platform_dir = if cfg!(target_os = "windows") { "win" } else { "linux" };
    
    // Check multiple fallbacks for `tauri dev` vs `tauri build`
    use std::path::PathBuf;
    let paths_to_try: Vec<PathBuf> = vec![
        app.path().resource_dir().unwrap_or_default().join("resources").join("bin").join(platform_dir).join(format!("{}{}", name, ext)),
        app.path().resource_dir().unwrap_or_default().join("bin").join(platform_dir).join(format!("{}{}", name, ext)),
        std::env::current_dir().unwrap_or_default().join("src-tauri").join("resources").join("bin").join(platform_dir).join(format!("{}{}", name, ext)),
    ];

    for p in paths_to_try {
        if p.is_file() {
            eprintln!("[DEBUG] Found binary at: {}", p.display());
            return p;
        }
    }

    // Default fallback if we can't find it
    eprintln!("[DEBUG] Binary not found. Defaulting to relative path.");
    std::path::PathBuf::from(format!("resources/bin/{}/{}{}", platform_dir, name, ext))
}

/// Run a binary and return result
pub async fn run(app: &AppHandle, bin_name: &str, args: &[&str]) -> Result<SubprocessResult, String> {
    let mut cmd = Command::new(get_resource_bin(app, bin_name));
    cmd.args(args)
       .stdout(Stdio::piped())
       .stderr(Stdio::piped());

    #[cfg(target_os = "windows")]
    {
        cmd.creation_flags(CREATE_NO_WINDOW);
    }

    let output = tokio::time::timeout(
        std::time::Duration::from_secs(30),
        cmd.output()
    ).await
        .map_err(|_| "Command timed out after 30s".to_string())?
        .map_err(|e| format!("Failed to spawn process: {}", e))?;

    let stdout = String::from_utf8_lossy(&output.stdout).to_string();
    let stderr = String::from_utf8_lossy(&output.stderr).to_string();
    let exit_code = output.status.code().unwrap_or(-1);
    let success = output.status.success();

    Ok(SubprocessResult { stdout, stderr, success, exit_code })
}

/// Run with streaming stdout events to frontend
pub async fn run_streaming(
    app: &AppHandle,
    event: &str,
    bin_name: &str,
    args: &[&str],
) -> Result<SubprocessResult, String> {
    run_streaming_cwd(app, event, bin_name, args, None).await
}

/// Run with streaming stdout events to frontend, with optional working directory
pub async fn run_streaming_cwd(
    app: &AppHandle,
    event: &str,
    bin_name: &str,
    args: &[&str],
    cwd: Option<&std::path::Path>,
) -> Result<SubprocessResult, String> {
    let bin_path = get_resource_bin(app, bin_name);
    eprintln!("[DEBUG] Spawning: {:?} {:?}", bin_path, args);
    let _ = app.emit(event, serde_json::json!({ "type": "info", "line": format!("Spawning: {} {:?}", bin_name, args) }));

    // Pre-flight check: ensure bin exists and is >1kb (avoid placeholders)
    if !bin_path.exists() {
        let err = format!("Binary not found: {:?}", bin_path);
        let _ = app.emit(event, serde_json::json!({ "type": "stderr", "line": &err }));
        return Err(err);
    }
    if std::fs::metadata(&bin_path).map(|m| m.len()).unwrap_or(0) < 1024 {
        let err = format!("Binary is invalid/placeholder (too small): {:?}", bin_path);
        let _ = app.emit(event, serde_json::json!({ "type": "stderr", "line": &err }));
        return Err(err);
    }

    let mut cmd = Command::new(&bin_path);
    cmd.args(args)
       .stdout(Stdio::piped())
       .stderr(Stdio::piped());
    
    #[cfg(target_os = "windows")]
    {
        cmd.creation_flags(CREATE_NO_WINDOW);
    }

    if let Some(dir) = cwd {
        cmd.current_dir(dir);
    }

    let mut child = cmd.spawn().map_err(|e| format!("Failed to spawn {}: {}", bin_name, e))?;

    let stdout = child.stdout.take().unwrap();
    let stderr_pipe = child.stderr.take().unwrap();

    let mut out_lines = BufReader::new(stdout).lines();
    let mut err_lines = BufReader::new(stderr_pipe).lines();

    let mut stdout_buf = String::new();
    let mut stderr_buf = String::new();

    let mut stdout_done = false;
    let mut stderr_done = false;

    // Timeout for the entire streaming process to prevent hangs
    let timeout = tokio::time::sleep(std::time::Duration::from_secs(60));
    tokio::pin!(timeout);

    loop {
        if stdout_done && stderr_done { break; }

        tokio::select! {
            _ = &mut timeout => {
                let _ = child.kill().await;
                return Err(format!("Command {} timed out after 60s", bin_name));
            }
            line = out_lines.next_line(), if !stdout_done => {
                match line {
                    Ok(Some(l)) => {
                        stdout_buf.push_str(&l);
                        stdout_buf.push('\n');
                        let _ = app.emit(event, serde_json::json!({ "type": "stdout", "line": l }));
                    }
                    _ => { stdout_done = true; }
                }
            }
            line = err_lines.next_line(), if !stderr_done => {
                match line {
                    Ok(Some(l)) => {
                        stderr_buf.push_str(&l);
                        stderr_buf.push('\n');
                        let _ = app.emit(event, serde_json::json!({ "type": "stderr", "line": l }));
                    }
                    _ => { stderr_done = true; }
                }
            }
        }
    }

    let status = child.wait().await.map_err(|e| e.to_string())?;
    let exit_code = status.code().unwrap_or(-1);
    let success = status.success();

    Ok(SubprocessResult { stdout: stdout_buf, stderr: stderr_buf, success, exit_code })
}
