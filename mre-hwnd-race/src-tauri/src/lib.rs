//! Minimal repro: Tauri v2 CreateWindow HWND race condition
//!
//! This app creates a second window and immediately calls `.with_webview()`
//! on it. Because upstream `create_window` is fire-and-forget (posts a message
//! to the event loop and returns before the window is registered), the
//! `.with_webview()` call can race and fail — the HWND isn't in the window
//! map yet.
//!
//! This is timing-dependent: more likely on ARM64, but a latent bug on all
//! platforms.

use tauri::{Manager, WebviewUrl};

/// Create a child window and immediately try to access its webview.
///
/// On upstream tauri, `create_window` returns before the HWND is registered
/// on the event loop thread. The subsequent `with_webview` call may race
/// and fail because the window handle isn't ready yet.
#[tauri::command]
async fn create_child_window(app: tauri::AppHandle) -> Result<String, String> {
    // Close any existing child window first
    if let Some(existing) = app.get_webview_window("child") {
        let _ = existing.close();
        // Brief delay to let the close propagate
        std::thread::sleep(std::time::Duration::from_millis(100));
    }

    let child = tauri::WebviewWindowBuilder::new(
        &app,
        "child",
        WebviewUrl::External("https://example.com".parse().unwrap()),
    )
    .title("Child Window")
    .inner_size(600.0, 400.0)
    .build()
    .map_err(|e| format!("Failed to create child window: {e}"))?;

    // Immediately try to access the webview — this races with the event loop.
    //
    // On upstream tauri, create_window returns before the HWND is registered.
    // with_webview may fail or access a stale handle.
    #[cfg(target_os = "windows")]
    {
        let result = child.with_webview(|wv| {
            // Try to read the WebView2 environment — proves the HWND is live
            let _env = wv.environment();
        });
        match result {
            Ok(()) => return Ok("✅ with_webview succeeded — HWND was ready".into()),
            Err(e) => return Ok(format!("❌ with_webview FAILED (HWND race): {e}")),
        }
    }

    #[cfg(not(target_os = "windows"))]
    Ok("ℹ️ HWND race is Windows-specific — skipped".into())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![create_child_window])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
