//! Linux und Windows: Benachrichtigungen, Medientasten, Infobereich, Autostart.
use super::{Command, split_title};
use eframe::egui;
use souvlaki::{MediaControlEvent, MediaControls, MediaMetadata, MediaPlayback, PlatformConfig};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};

static CONTEXT: OnceLock<egui::Context> = OnceLock::new();
static HWND: AtomicIsize = AtomicIsize::new(0);
static QUIT: AtomicBool = AtomicBool::new(false);
static TRAY: AtomicBool = AtomicBool::new(false);
static COMMANDS: OnceLock<Sender<Command>> = OnceLock::new();

fn send(command: Command) {
    if let Some(tx) = COMMANDS.get() {
        let _ = tx.send(command);
    }
}

pub fn data_dir() -> PathBuf {
    directories::ProjectDirs::from("de", "bigtimefm", "bigtimefm")
        .map(|d| d.data_dir().to_path_buf())
        .unwrap_or_else(std::env::temp_dir)
}

/// Fenster und eframe merken, damit Hintergrund-Threads es wieder zeigen können.
pub fn attach(ctx: &egui::Context, hwnd: isize) {
    let _ = CONTEXT.set(ctx.clone());
    HWND.store(hwnd, Ordering::SeqCst);
    tray();
}

pub fn has_tray() -> bool {
    TRAY.load(Ordering::SeqCst)
}

pub fn quitting() -> bool {
    QUIT.load(Ordering::SeqCst)
}

pub fn show_window() {
    #[cfg(windows)]
    {
        use windows_sys::Win32::UI::WindowsAndMessaging::{SW_RESTORE, SW_SHOW, SetForegroundWindow, ShowWindow};
        let hwnd = HWND.load(Ordering::SeqCst) as windows_sys::Win32::Foundation::HWND;
        // SAFETY: Handle des eigenen Fensters, lebt so lange wie das Programm.
        unsafe {
            ShowWindow(hwnd, SW_SHOW);
            ShowWindow(hwnd, SW_RESTORE);
            SetForegroundWindow(hwnd);
        }
    }
    if let Some(ctx) = CONTEXT.get() {
        ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
        ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
        ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
        ctx.request_repaint();
    }
}

/// Fenster in den Hintergrund legen.
pub fn hide_window(ctx: &egui::Context) {
    // Unter Wayland lässt sich ein Fenster nicht verstecken, nur ablegen.
    if cfg!(windows) || (has_tray() && std::env::var_os("WAYLAND_DISPLAY").is_none()) {
        ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
    } else {
        ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true));
    }
}

pub fn quit() {
    QUIT.store(true, Ordering::SeqCst);
    show_window();
    if let Some(ctx) = CONTEXT.get() {
        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        ctx.request_repaint();
    }
}

const PORT: u16 = 47291;

/// `false`, wenn die App schon läuft; dann wurde deren Fenster nach vorn geholt.
pub fn single_instance() -> bool {
    // Nach einem Update: warten, bis sich die alte Instanz beendet hat
    if std::env::var_os("BTFM_NEUSTART").is_some() {
        std::thread::sleep(std::time::Duration::from_secs(2));
    }
    match TcpListener::bind(("127.0.0.1", PORT)) {
        Ok(listener) => {
            std::thread::spawn(move || {
                for mut stream in listener.incoming().flatten() {
                    let mut buf = [0u8; 4];
                    if stream.read_exact(&mut buf).is_ok() && &buf == b"show" {
                        send(Command::Raise);
                        show_window();
                    }
                }
            });
            true
        }
        Err(_) => match TcpStream::connect(("127.0.0.1", PORT)) {
            Ok(mut stream) => stream.write_all(b"show").is_err(),
            Err(_) => true,
        },
    }
}

pub fn notify(title: &str, body: &str) {
    let mut n = notify_rust::Notification::new();
    n.summary(title).body(body).appname("BigTimeFM");
    #[cfg(windows)]
    n.app_id("de.bigtimefm.app");
    #[cfg(not(windows))]
    n.icon("bigtimefm");
    if let Err(e) = n.show() {
        eprintln!("Benachrichtigung: {e}");
    }
}

/// Startet die App gleich neu; kurz warten, bis diese Instanz beendet ist.
#[cfg(not(windows))]
fn restart(program: &std::path::Path) -> Result<(), String> {
    std::process::Command::new(program).env("BTFM_NEUSTART", "1").spawn().map_err(|e| e.to_string())?;
    std::process::exit(0);
}

#[cfg(windows)]
pub fn replace_appimage(_: &std::path::Path) -> Result<std::path::PathBuf, String> {
    Err("kein AppImage".into())
}

#[cfg(not(windows))]
pub fn replace_appimage(file: &std::path::Path) -> Result<std::path::PathBuf, String> {
    use std::os::unix::fs::PermissionsExt;
    let app = std::env::var_os("APPIMAGE").map(std::path::PathBuf::from).ok_or("kein AppImage")?;
    // Erst daneben ablegen, dann in einem Schritt ersetzen
    let new = app.with_extension("neu");
    std::fs::copy(file, &new).map_err(|e| format!("Ordner nicht beschreibbar: {e}"))?;
    std::fs::set_permissions(&new, std::fs::Permissions::from_mode(0o755)).map_err(|e| e.to_string())?;
    std::fs::rename(&new, &app).map_err(|e| e.to_string())?;
    Ok(app)
}

#[cfg(windows)]
pub fn install_update(file: &std::path::Path) -> Result<(), String> {
    std::process::Command::new(file).args(["/S", "/RUN"]).spawn().map_err(|e| e.to_string())?;
    std::process::exit(0);
}

#[cfg(not(windows))]
pub fn install_update(file: &std::path::Path) -> Result<(), String> {
    if std::env::var_os("APPIMAGE").is_some() {
        return restart(&replace_appimage(file)?);
    }
    let program = std::env::current_exe().map_err(|e| e.to_string())?;
    let ok = std::process::Command::new("pkexec").args(["apt-get", "install", "-y"]).arg(file).status().is_ok_and(|s| s.success());
    if !ok {
        return Err(format!("Installation abgebrochen. Von Hand: sudo apt install {}", file.display()));
    }
    restart(&program)
}

/// Öffnet eine Adresse im Browser; `failed` wird gerufen, wenn das nicht geht.
pub fn open_url(url: &str, failed: impl FnOnce() + Send + 'static) {
    let url = url.to_string();
    std::thread::spawn(move || {
        #[cfg(windows)]
        let ok = std::process::Command::new("rundll32").args(["url.dll,FileProtocolHandler", &url]).status().is_ok_and(|s| s.success());
        #[cfg(not(windows))]
        let ok = ["xdg-open", "gio", "sensible-browser"].iter().any(|tool| {
            let mut c = std::process::Command::new(tool);
            if *tool == "gio" {
                c.arg("open");
            }
            // Bibliothekspfade des AppImage nicht an den Browser vererben
            if std::env::var_os("APPIMAGE").is_some() {
                c.env_remove("LD_LIBRARY_PATH");
            }
            c.arg(&url).status().is_ok_and(|s| s.success())
        });
        if !ok {
            failed();
        }
    });
}

/// Eigenes Fenster mit dem offiziellen Twitch-Player; sonst der Browser.
pub fn open_twitch(failed: impl FnOnce() + Send + 'static) {
    std::thread::spawn(move || {
        let name = if cfg!(windows) { "bigtimefm-twitch.exe" } else { "bigtimefm-twitch" };
        let child = std::env::current_exe().ok().map(|p| p.with_file_name(name)).filter(|p| p.exists()).and_then(|p| std::process::Command::new(p).spawn().ok());
        let worked = child.is_some_and(|mut c| {
            std::thread::sleep(std::time::Duration::from_secs(2));
            match c.try_wait() {
                // Läuft noch: Fenster ist offen. Ordentlich beendet: schon wieder geschlossen.
                Ok(Some(status)) => status.success(),
                _ => {
                    std::thread::spawn(move || c.wait());
                    true
                }
            }
        });
        if !worked {
            open_url("https://www.twitch.tv/bigtimefm", failed);
        }
    });
}

/// Ob das System weniger Bewegung wünscht.
pub fn reduced_motion() -> bool {
    #[cfg(windows)]
    {
        use windows_sys::Win32::UI::WindowsAndMessaging::{SPI_GETCLIENTAREAANIMATION, SystemParametersInfoW};
        let mut on: i32 = 1;
        // SAFETY: schreibt genau einen BOOL in `on`.
        unsafe { SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, (&mut on as *mut i32).cast(), 0) };
        on == 0
    }
    #[cfg(not(windows))]
    {
        std::process::Command::new("gsettings")
            .args(["get", "org.gnome.desktop.interface", "enable-animations"])
            .output()
            .is_ok_and(|o| String::from_utf8_lossy(&o.stdout).trim() == "false")
    }
}

/// Mit dem Anmelden starten (im Hintergrund).
pub fn set_autostart(on: bool) -> std::io::Result<()> {
    let exe = std::env::var_os("APPIMAGE").map(PathBuf::from).map_or_else(std::env::current_exe, Ok)?;
    #[cfg(windows)]
    {
        let key = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";
        let mut c = std::process::Command::new("reg");
        if on {
            c.args(["add", key, "/v", "BigTimeFM", "/t", "REG_SZ", "/d", &format!("\"{}\" --hidden", exe.display()), "/f"]);
        } else {
            c.args(["delete", key, "/v", "BigTimeFM", "/f"]);
        }
        use std::os::windows::process::CommandExt;
        c.creation_flags(0x0800_0000).status()?;
    }
    #[cfg(not(windows))]
    {
        let dir = directories::BaseDirs::new().ok_or_else(|| std::io::Error::other("kein Benutzerordner"))?.config_dir().join("autostart");
        let file = dir.join("bigtimefm.desktop");
        if on {
            std::fs::create_dir_all(&dir)?;
            let exec = exe.display().to_string().replace('\\', "\\\\").replace('"', "\\\"");
            std::fs::write(file, format!("[Desktop Entry]\nType=Application\nName=BigTimeFM\nExec=\"{exec}\" --hidden\nIcon=bigtimefm\n"))?;
        } else if file.exists() {
            std::fs::remove_file(file)?;
        }
    }
    Ok(())
}

/// Windows: die Verknüpfungen auf dem Desktop und im Startmenü bekommen das Symbol des Tages.
#[cfg(windows)]
pub fn shortcut_icons() {
    use std::os::windows::process::CommandExt;
    std::thread::spawn(|| {
        let key = crate::core::symbol::today();
        // Name je Thema, sonst zeigt Windows das gemerkte alte Bild
        let file = data_dir().join(format!("symbol-{key}.ico"));
        if std::fs::create_dir_all(data_dir()).is_err() || std::fs::write(&file, crate::core::symbol::ico(key)).is_err() {
            return;
        }
        let script = "$s = New-Object -ComObject WScript.Shell; foreach ($d in 'Desktop','Programs') { $p = Join-Path ([Environment]::GetFolderPath($d)) 'BigTimeFM.lnk'; if (Test-Path $p) { $l = $s.CreateShortcut($p); $l.IconLocation = \"$env:APP_SYMBOL,0\"; $l.Save() } }";
        let _ = std::process::Command::new("powershell")
            .args(["-NoProfile", "-NonInteractive", "-Command", script])
            .env("APP_SYMBOL", &file)
            .creation_flags(0x0800_0000) // ohne Konsolenfenster
            .status();
    });
}

#[cfg(not(windows))]
pub fn shortcut_icons() {}

/// Symbol und Menüeintrag anlegen, damit AppImage und lose Programme ein Icon haben.
pub fn install_icon(png: &[u8]) {
    #[cfg(not(windows))]
    if let Some(base) = directories::BaseDirs::new() {
        let path = base.data_dir().join("icons/hicolor/512x512/apps/bigtimefm.png");
        if let Some(dir) = path.parent()
            && std::fs::create_dir_all(dir).is_ok()
        {
            let _ = std::fs::write(path, png);
        }
    }
    let _ = png;
}

#[cfg(not(windows))]
struct Tray;

#[cfg(not(windows))]
impl ksni::Tray for Tray {
    fn id(&self) -> String {
        "bigtimefm".into()
    }
    fn title(&self) -> String {
        "BigTimeFM".into()
    }
    fn icon_name(&self) -> String {
        "bigtimefm".into()
    }
    fn activate(&mut self, _: i32, _: i32) {
        show_window();
    }
    fn menu(&self) -> Vec<ksni::MenuItem<Self>> {
        use ksni::menu::StandardItem;
        let item = |label: &str, action: fn()| -> ksni::MenuItem<Self> { StandardItem { label: label.into(), activate: Box::new(move |_| action()), ..Default::default() }.into() };
        vec![
            item("Öffnen", show_window),
            item("Abspielen / Stoppen", || send(Command::Toggle)),
            item("Beenden", || send(Command::Quit)),
        ]
    }
}

#[cfg(not(windows))]
fn tray() {
    std::thread::spawn(|| {
        use ksni::blocking::TrayMethods;
        if let Ok(handle) = Tray.spawn() {
            TRAY.store(true, Ordering::SeqCst);
            // Handle halten, solange das Programm läuft
            std::mem::forget(handle);
        }
    });
}

/// Unter Windows gehört das Symbol zum Fenster-Thread, der die Nachrichten abholt.
#[cfg(windows)]
fn tray() {
    use tray_icon::menu::{Menu, MenuEvent, MenuItem};
    use tray_icon::{Icon, MouseButton, TrayIconBuilder, TrayIconEvent};
    let Ok(img) = image::load_from_memory(crate::core::symbol::png(crate::core::symbol::today())) else { return };
    let img = img.resize(64, 64, image::imageops::FilterType::Lanczos3).to_rgba8();
    let Ok(icon) = Icon::from_rgba(img.into_raw(), 64, 64) else { return };
    let menu = Menu::new();
    let open = MenuItem::with_id("open", "Öffnen", true, None);
    let toggle = MenuItem::with_id("toggle", "Abspielen / Stoppen", true, None);
    let exit = MenuItem::with_id("quit", "Beenden", true, None);
    if menu.append_items(&[&open, &toggle, &exit]).is_err() {
        return;
    }
    MenuEvent::set_event_handler(Some(|e: MenuEvent| match e.id().0.as_str() {
        "open" => show_window(),
        "toggle" => send(Command::Toggle),
        _ => send(Command::Quit),
    }));
    TrayIconEvent::set_event_handler(Some(|e: TrayIconEvent| {
        if let TrayIconEvent::DoubleClick { button: MouseButton::Left, .. } = e {
            show_window();
        }
    }));
    if let Ok(tray) = TrayIconBuilder::new().with_icon(icon).with_tooltip("BigTimeFM").with_menu(Box::new(menu)).build() {
        TRAY.store(true, Ordering::SeqCst);
        std::mem::forget(tray);
    }
}

/// Medientasten, Sperrbildschirm und Lautstärkemenü (MPRIS bzw. Windows-Mediensteuerung).
pub struct Media {
    controls: Option<MediaControls>,
    commands: Receiver<Command>,
    attached: bool,
}

impl Media {
    pub fn new() -> Self {
        let (tx, commands) = channel();
        let _ = COMMANDS.set(tx);
        Self { controls: None, commands, attached: false }
    }

    /// Erst möglich, wenn das Fenster steht (Windows braucht dessen Handle).
    fn connect(&mut self) {
        if self.attached || CONTEXT.get().is_none() {
            return;
        }
        self.attached = true;
        if cfg!(not(windows)) && std::env::var_os("DBUS_SESSION_BUS_ADDRESS").is_none() {
            return;
        }
        let hwnd = HWND.load(Ordering::SeqCst);
        if cfg!(windows) && hwnd == 0 {
            return;
        }
        let config = PlatformConfig { dbus_name: "bigtimefm", display_name: "BigTimeFM", hwnd: cfg!(windows).then_some(hwnd as *mut std::ffi::c_void) };
        let Ok(mut controls) = MediaControls::new(config) else { return };
        let attached = controls.attach(|event| {
            send(match event {
                MediaControlEvent::Toggle => Command::Toggle,
                MediaControlEvent::Play => Command::Play,
                MediaControlEvent::Pause | MediaControlEvent::Stop => Command::Stop,
                MediaControlEvent::Raise => Command::Raise,
                MediaControlEvent::Quit => Command::Quit,
                _ => return,
            });
        });
        if attached.is_ok() {
            self.controls = Some(controls);
        }
    }

    pub fn commands(&mut self) -> Vec<Command> {
        self.connect();
        self.commands.try_iter().collect()
    }

    pub fn publish(&mut self, playing: bool, title: &str, show: &str) {
        let Some(controls) = &mut self.controls else { return };
        let (artist, song) = split_title(title);
        let album = if show.is_empty() { "BigTimeFM".to_string() } else { format!("BigTimeFM mit {show}") };
        let _ = controls.set_metadata(MediaMetadata {
            title: Some(if song.is_empty() { "BigTimeFM" } else { song }),
            artist: (!artist.is_empty()).then_some(artist),
            album: Some(&album),
            ..Default::default()
        });
        let _ = controls.set_playback(if playing { MediaPlayback::Playing { progress: None } } else { MediaPlayback::Stopped });
    }
}
