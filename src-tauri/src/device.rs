use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter};
use tokio::time::{interval, Duration};
use crate::subprocess::run;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DeviceState {
    pub adb_connected: bool,
    pub fastboot_connected: bool,
    pub device_name: String,
    pub serial: String,
    pub mode: String, // "ADB" | "Fastboot" | "None"
}

pub async fn poll_once(app: &AppHandle) -> DeviceState {
    // Check ADB
    let adb_result = run(app, "adb", &["devices"]).await.unwrap_or_default_result();
    let adb_connected = adb_result.stdout
        .lines()
        .skip(1)
        .any(|l| l.contains("\tdevice"));

    // Check Fastboot
    let fb_result = run(app, "fastboot", &["devices"]).await.unwrap_or_default_result();
    let fb_connected = fb_result.stdout
        .lines()
        .any(|l| !l.trim().is_empty() && l.contains('\t'));

    // Get device name if ADB connected
    let (device_name, serial) = if adb_connected {
        let props = run(app, "adb", &["shell", "getprop", "ro.product.model"]).await;
        let ser   = run(app, "adb", &["get-serialno"]).await;
        (
            props.map(|r| r.stdout.trim().to_string()).unwrap_or_default(),
            ser.map(|r| r.stdout.trim().to_string()).unwrap_or_default(),
        )
    } else if fb_connected {
        let ser = run(app, "fastboot", &["getvar", "serialno"]).await;
        (
            "Fastboot Device".to_string(),
            ser.map(|r| r.stderr.trim().to_string()).unwrap_or_default(),
        )
    } else {
        (String::new(), String::new())
    };

    let mode = if adb_connected {
        "ADB".to_string()
    } else if fb_connected {
        "Fastboot".to_string()
    } else {
        "None".to_string()
    };

    DeviceState {
        adb_connected,
        fastboot_connected: fb_connected,
        device_name,
        serial,
        mode,
    }
}

pub async fn polling_loop(app: AppHandle) {
    let mut ticker = interval(Duration::from_secs(2));
    let mut last_state: Option<DeviceState> = None;

    loop {
        ticker.tick().await;
        let state = poll_once(&app).await;

        // Only emit if state changed
        let changed = last_state.as_ref().map(|s| {
            s.adb_connected != state.adb_connected ||
            s.fastboot_connected != state.fastboot_connected ||
            s.device_name != state.device_name
        }).unwrap_or(true);

        if changed {
            let _ = app.emit("device-status", &state);
            last_state = Some(state);
        }
    }
}

// Helper trait for default subprocess result
trait DefaultResult {
    fn unwrap_or_default_result(self) -> crate::subprocess::SubprocessResult;
}
impl DefaultResult for Result<crate::subprocess::SubprocessResult, String> {
    fn unwrap_or_default_result(self) -> crate::subprocess::SubprocessResult {
        self.unwrap_or(crate::subprocess::SubprocessResult {
            stdout: String::new(),
            stderr: String::new(),
            success: false,
            exit_code: -1,
        })
    }
}
