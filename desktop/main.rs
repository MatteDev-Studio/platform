#![cfg_attr(
    all(target_os = "windows", not(debug_assertions)),
    windows_subsystem = "windows"
)]

use std::process::Command;
#[cfg(target_os = "linux")]
use tao::platform::unix::WindowExtUnix;
use tao::{
    dpi::LogicalSize,
    event::{Event, StartCause, WindowEvent},
    event_loop::{ControlFlow, EventLoop},
    window::{Icon, WindowBuilder},
};
use wry::WebViewBuilder;
#[cfg(target_os = "linux")]
use wry::WebViewBuilderExtUnix;

#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
const USER_AGENT: &str = "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/17.0 Safari/605.1.15 mdev/app";
#[cfg(all(target_os = "linux", target_arch = "aarch64"))]
const USER_AGENT: &str = "Mozilla/5.0 (X11; Linux aarch64) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/17.0 Safari/605.1.15 mdev/app";
#[cfg(target_os = "windows")]
const USER_AGENT: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36 mdev/app";
#[cfg(target_os = "macos")]
const USER_AGENT: &str = "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/17.0 Safari/605.1.15 mdev/app";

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

    let builder = WebViewBuilder::new()
        .with_url("https://platform.mattedev.com/pages/dashboard.html")
        .with_user_agent(USER_AGENT)
        .with_initialization_script(custom_js)
        .with_ipc_handler(|msg| {
            let body = msg.body();
            if let Some(url) = body.strip_prefix("open_external:") {
                open_in_system_browser(url);
            }
        });

    #[cfg(target_os = "linux")]
    let _webview = {
        let container = window.default_vbox().ok_or_else(|| {
            std::io::Error::other("Tao non ha creato il container GTK predefinito")
        })?;
        builder.build_gtk(container)?
    };

    #[cfg(not(target_os = "linux"))]
    let _webview = builder.build(&window)?;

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
// Always leave a empty line at the end of the file to avoid compilation errors in some environments on GH.
