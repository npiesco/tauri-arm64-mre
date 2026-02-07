//! Minimal repro: wry WebView2 deadlock on Windows ARM64
//!
//! On ARM64 Windows (e.g. Snapdragon X Elite), this program hangs forever
//! with a white window. WebView2 never initialises because `create_environment`
//! and `create_controller` deadlock inside `webview2_com::wait_with_pump`.
//!
//! On x86_64 Windows, it works fine — loads example.com.
//!
//! Run: `cargo run`

fn main() {
    let event_loop = tao::event_loop::EventLoop::new();
    let window = tao::window::WindowBuilder::new()
        .with_title("MRE: wry ARM64 deadlock")
        .build(&event_loop)
        .expect("Failed to build window");

    // On ARM64, this call never returns — it deadlocks inside
    // InnerWebView::create_environment() or create_controller().
    //
    // Root cause: wry uses webview2_com::wait_with_pump which runs a nested
    // GetMessage/DispatchMessage loop. This pumps Win32 messages but does NOT
    // allow COM STA re-entrancy. On ARM64 the WebView2 async completion
    // callback is never dispatched → deadlock.
    let _webview = wry::WebViewBuilder::new()
        .with_url("https://example.com")
        .build(&window)
        .expect("Failed to build webview — or deadlocked");

    println!("WebView created successfully (you won't see this on ARM64)");

    event_loop.run(move |event, _, control_flow| {
        *control_flow = tao::event_loop::ControlFlow::Wait;

        if let tao::event::Event::WindowEvent {
            event: tao::event::WindowEvent::CloseRequested,
            ..
        } = event
        {
            *control_flow = tao::event_loop::ControlFlow::Exit;
        }
    });
}
