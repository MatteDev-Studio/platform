#![cfg_attr(
    all(target_os = "windows", not(debug_assertions)),
    windows_subsystem = "windows"
)]

use std::process::Command;
use tao::{
    dpi::LogicalSize,
    event::{Event, StartCause, WindowEvent},
    event_loop::{ControlFlow, EventLoop},
    window::{Icon, WindowBuilder},
};
use wry::WebViewBuilder;

fn open_in_system_browser(url: &str) {
    // Controllo basilare per evitare schemi non HTTP/HTTPS
    if !url.starts_with("http://") && !url.starts_with("https://") {
        return;
    }

    println!("Apertura nel browser di sistema: {url}");

    #[cfg(target_os = "windows")]
    let _ = Command::new("cmd").args(["/C", "start", "", url]).spawn();

    #[cfg(target_os = "macos")]
    let _ = Command::new("open").arg(url).spawn();

    #[cfg(target_os = "linux")]
    let _ = Command::new("xdg-open").arg(url).spawn();
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let event_loop = EventLoop::new();
    let icon = image::load_from_memory(include_bytes!("../img/platform-logo.png"))?
        .resize_exact(256, 256, image::imageops::FilterType::Lanczos3)
        .into_rgba8();
    let (icon_width, icon_height) = icon.dimensions();
    let icon = Icon::from_rgba(icon.into_raw(), icon_width, icon_height)?;

    let window = WindowBuilder::new()
        .with_title("MatteDev Platform")
        .with_inner_size(LogicalSize::new(1200.0, 800.0))
        .with_resizable(false)
        .with_window_icon(Some(icon))
        .build(&event_loop)?;

    let custom_js = r#"
        document.addEventListener('click', function(e) {
            const target = e.target.closest('a');
            if (target && target.href) {
                try {
                    const url = new URL(target.href);
                    if (url.hostname !== 'platform.mattedev.com' && url.protocol.startsWith('http')) {
                        e.preventDefault();
                        e.stopImmediatePropagation();
                        window.ipc.postMessage('open_external:' + target.href);
                    }
                } catch (_) {}
            }
        }, true);

        document.addEventListener('contextmenu', function(e) {
            e.preventDefault();
        });
    "#;

    let _webview = WebViewBuilder::new()
        .with_url("https://platform.mattedev.com/pages/dashboard.html")
        .with_user_agent("mdev/app")
        .with_initialization_script(custom_js)
        .with_ipc_handler(|msg| {
            let body = msg.body();
            if let Some(url) = body.strip_prefix("open_external:") {
                open_in_system_browser(url);
            }
        })
        .build(&window)?;

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;

        match event {
            Event::NewEvents(StartCause::Init) => println!("Applicazione avviata."),
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => *control_flow = ControlFlow::Exit,
            _ => (),
        }
    });
}
// Always leave a empty line at the end of the file to avoid compilation errors in some environments.
