# Tauri v2 ARM64 Windows — Minimal Reproducible Examples

Two bugs in **Tauri v2.10 / wry v0.54** that affect Windows ARM64 (Snapdragon X Elite, etc.) and a latent race on all platforms.

| Bug | Component | Severity | Branch with fix |
|-----|-----------|----------|----------------|
| [WebView2 deadlock on ARM64](#bug-1-wry-webview2-deadlock-on-arm64) | wry | **Critical** — app hangs on launch | `fix/arm64-webview2` |
| [CreateWindow HWND race](#bug-2-tauri-createwindow-hwnd-race) | tauri-runtime-wry | **High** — intermittent crash on multi-window | `fix/arm64-webview2` |

---

## Bug 1: wry — WebView2 deadlock on ARM64

### What happens

Any Tauri v2 (or raw wry + tao) app on Windows ARM64 **hangs forever on startup**. The window appears but stays white — WebView2 never initialises.

### Root cause

wry's `create_environment()` and `create_controller()` use async COM operations that complete via STA callback dispatch. Upstream wry waits with `webview2_com::wait_with_pump`, which runs a nested `GetMessage`/`DispatchMessage` loop. This pumps **window messages** but does **not** allow **COM STA re-entrancy** — the mechanism COM needs to deliver the async completion callback.

On x86_64 the COM runtime happens to piggyback on the message pump. On ARM64 (different WebView2 binary, different timing), the callback is never delivered → infinite deadlock.

### Reproduce

```
cd mre-wry-deadlock
cargo run          # on ARM64: hangs with white window
                   # on x86_64: works fine
```

### Fix (on `fix/arm64-webview2` branch)

Replace `wait_with_pump` with `CoWaitForMultipleHandles(COWAIT_DISPATCH_CALLS | COWAIT_DISPATCH_WINDOW_MESSAGES)`.

- Fork: [`npiesco/wry@fix/deferred-webview2-arm64`](https://github.com/npiesco/wry/tree/fix/deferred-webview2-arm64)
- Diff: [`9fa99b1..2a0a957`](https://github.com/npiesco/wry/compare/9fa99b1...2a0a957)

---

## Bug 2: tauri — CreateWindow HWND race

### What happens

In a multi-window Tauri v2 app, creating a second window and immediately calling `.hwnd()` or `.with_webview()` on it sometimes fails — the HWND isn't registered yet. More likely on ARM64 but is a latent bug on all platforms.

### Root cause

`tauri::Context::create_window()` posts `Message::CreateWindow` to the event loop and returns **immediately** (fire-and-forget). The window is created asynchronously, but the caller has no way to know when it's done.

### Reproduce

```
cd mre-hwnd-race
npm install
cargo tauri dev    # click "Create Child Window" — may fail with HWND error
```

### Fix (on `fix/arm64-webview2` branch)

Add an `mpsc::channel` response channel so `create_window` blocks until the event loop confirms the window is inserted.

- Fork: [`npiesco/tauri@fix/deferred-webview2-creation`](https://github.com/npiesco/tauri/tree/fix/deferred-webview2-creation)
- Diff: [`7d01aa041..b10a2ad85`](https://github.com/npiesco/tauri/compare/7d01aa041...b10a2ad85)

---

## Branches

| Branch | Description |
|--------|-------------|
| `main` | **Broken** — reproduces both bugs on ARM64 Windows |
| `fix/arm64-webview2` | **Fixed** — patches wry + tauri via `[patch.crates-io]` |

---

## Environment

- **Hardware**: Snapdragon X Elite (Windows ARM64)
- **OS**: Windows 11 ARM64
- **WebView2 Runtime**: Evergreen (pre-installed)
- **Rust**: stable (1.84+)
- **Node.js**: 18+
- **wry**: 0.54.1
- **tao**: 0.34
- **tauri**: 2.10.2
