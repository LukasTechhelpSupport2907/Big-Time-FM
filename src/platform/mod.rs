//! Alles, was vom Betriebssystem abhängt. Jede Plattform bietet dieselben Namen.
use image::RgbaImage;

pub enum Command {
    Toggle,
    Play,
    Stop,
    Raise,
    Quit,
}

/// "Interpret - Titel" -> (Interpret, Titel)
pub fn split_title(s: &str) -> (&str, &str) {
    s.split_once(" - ").unwrap_or(("", s))
}

/// Bilddaten vom Sender (PNG, JPEG, WebP, GIF oder SVG).
pub fn decode(data: &[u8]) -> Option<RgbaImage> {
    if let Ok(img) = image::load_from_memory(data) {
        let img = if img.width().max(img.height()) > 640 { img.resize(640, 640, image::imageops::FilterType::Lanczos3) } else { img };
        return Some(img.to_rgba8());
    }
    let tree = resvg::usvg::Tree::from_data(data, &Default::default()).ok()?;
    let size = tree.size();
    let scale = 512.0 / size.width().max(size.height()).max(1.0);
    let mut pix = resvg::tiny_skia::Pixmap::new((size.width() * scale) as u32, (size.height() * scale) as u32)?;
    resvg::render(&tree, resvg::tiny_skia::Transform::from_scale(scale, scale), &mut pix.as_mut());
    let rgba = pix.pixels().iter().flat_map(|c| {
        let c = c.demultiply();
        [c.red(), c.green(), c.blue(), c.alpha()]
    });
    RgbaImage::from_raw(pix.width(), pix.height(), rgba.collect())
}

#[cfg(not(target_os = "android"))]
mod desktop;
#[cfg(not(target_os = "android"))]
pub use desktop::*;

#[cfg(target_os = "android")]
pub mod android;
#[cfg(target_os = "android")]
pub use android::*;

/// Kurze Zeile ins Systemprotokoll der Fire-TV-Version (`adb logcat -s RadioTV`).
#[cfg(firetv)]
pub fn tv_log(text: &str) {
    #[cfg(target_os = "android")]
    {
        #[link(name = "log")]
        unsafe extern "C" {
            fn __android_log_write(prio: i32, tag: *const std::ffi::c_char, text: *const std::ffi::c_char) -> i32;
        }
        if let Ok(text) = std::ffi::CString::new(text) {
            // 4 = Info
            unsafe { __android_log_write(4, c"RadioTV".as_ptr(), text.as_ptr()) };
        }
    }
    #[cfg(not(target_os = "android"))]
    eprintln!("RadioTV: {text}");
}
