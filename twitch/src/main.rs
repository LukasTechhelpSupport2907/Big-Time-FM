//! Eigenes Fenster mit dem offiziellen Twitch-Player (Einbettung nach Twitch-Regeln:
//! ausgeliefert von localhost, `parent=localhost`). Schließen beendet die Wiedergabe.
#![cfg_attr(windows, windows_subsystem = "windows")]
use std::io::{Read, Write};
use std::net::TcpListener;
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoop};
use tao::window::WindowBuilder;

const PAGE: &str = r#"<!doctype html><html lang="de"><meta charset="utf-8"><title>BigTimeFM auf Twitch</title>
<style>html,body,iframe{margin:0;width:100%;height:100%;border:0;background:#111114}</style>
<iframe src="https://player.twitch.tv/?channel=bigtimefm&parent=localhost" allow="autoplay; fullscreen" allowfullscreen></iframe></html>"#;

fn serve() -> std::io::Result<u16> {
    let listener = TcpListener::bind(("127.0.0.1", 0))?;
    let port = listener.local_addr()?.port();
    std::thread::spawn(move || {
        for mut stream in listener.incoming().flatten() {
            let mut buf = [0u8; 2048];
            let _ = stream.read(&mut buf);
            let _ = write!(stream, "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{PAGE}", PAGE.len());
        }
    });
    Ok(port)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let port = serve()?;
    let event_loop = EventLoop::new();
    let window = WindowBuilder::new()
        .with_title("BigTimeFM auf Twitch")
        .with_inner_size(tao::dpi::LogicalSize::new(960.0, 540.0))
        .build(&event_loop)?;
    let builder = wry::WebViewBuilder::new().with_url(format!("http://localhost:{port}/"));
    #[cfg(not(target_os = "linux"))]
    let _view = builder.build(&window)?;
    #[cfg(target_os = "linux")]
    let _view = {
        use tao::platform::unix::WindowExtUnix;
        use wry::WebViewBuilderExtUnix;
        builder.build_gtk(window.default_vbox().ok_or("kein GTK-Fenster")?)?
    };
    event_loop.run(move |event, _, flow| {
        *flow = ControlFlow::Wait;
        let _ = &window;
        if let Event::WindowEvent { event: WindowEvent::CloseRequested, .. } = event {
            *flow = ControlFlow::Exit;
        }
    });
}
