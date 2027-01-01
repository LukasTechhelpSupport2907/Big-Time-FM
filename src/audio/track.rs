//! Fire TV: Ton über `android.media.AudioTrack`. AAudio (cpal) gibt es erst ab Android 8,
//! ältere Fire TVs laufen mit Android 5.1 oder 7.1.
use jni::objects::JValue;
use jni::{JNIEnv, JavaVM};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, OnceLock, mpsc};
use std::thread::JoinHandle;

/// Wird beim Start aus Java gesetzt.
pub static VM: OnceLock<JavaVM> = OnceLock::new();

const CLASS: &str = "android/media/AudioTrack";
const STREAM_MUSIC: i32 = 3;
const STEREO: i32 = 12;
const PCM_16: i32 = 2;
const MODE_STREAM: i32 = 1;

pub struct Track {
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl Track {
    /// `fill` füllt abwechselnd links/rechts; `error` wird gesetzt, wenn das Gerät nichts mehr annimmt.
    pub fn open(rate: u32, error: Arc<AtomicBool>, fill: impl FnMut(&mut [i16]) + Send + 'static) -> Result<Self, String> {
        let stop = Arc::new(AtomicBool::new(false));
        let (ready, started) = mpsc::channel();
        let flag = stop.clone();
        let thread = std::thread::spawn(move || {
            let Some(vm) = VM.get() else {
                let _ = ready.send(Err("Java nicht bereit".to_string()));
                return;
            };
            let result = vm.attach_current_thread().and_then(|mut env| {
                let result = run(&mut env, rate as i32, &flag, &ready, fill);
                if env.exception_check()? {
                    env.exception_clear()?;
                }
                result
            });
            if let Err(e) = result {
                error.store(true, Ordering::Relaxed);
                // Kommt nur an, wenn noch niemand „läuft“ gemeldet hat
                let _ = ready.send(Err(e.to_string()));
            }
        });
        started.recv().map_err(|_| "Tonausgabe startete nicht".to_string())??;
        Ok(Self { stop, thread: Some(thread) })
    }
}

impl Drop for Track {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

fn run(
    env: &mut JNIEnv,
    rate: i32,
    stop: &AtomicBool,
    ready: &mpsc::Sender<Result<(), String>>,
    mut fill: impl FnMut(&mut [i16]),
) -> jni::errors::Result<()> {
    let args = [JValue::Int(rate), JValue::Int(STEREO), JValue::Int(PCM_16)];
    let min = env.call_static_method(CLASS, "getMinBufferSize", "(III)I", &args)?.i()?;
    // Bytes: mindestens eine Fünftelsekunde, damit auch schwache Sticks nicht stottern
    let bytes = (min * 2).max(rate * 4 / 5);
    let args = [STREAM_MUSIC, rate, STEREO, PCM_16, bytes, MODE_STREAM].map(JValue::Int);
    let track = env.new_object(CLASS, "(IIIIII)V", &args)?;
    env.call_method(&track, "play", "()V", &[])?;

    let mut samples = [0i16; 2048];
    let array = env.new_short_array(samples.len() as i32)?;
    let _ = ready.send(Ok(()));
    let mut result = Ok(());
    while !stop.load(Ordering::Relaxed) {
        fill(&mut samples);
        env.set_short_array_region(&array, 0, &samples)?;
        let args = [JValue::Object(array.as_ref()), JValue::Int(0), JValue::Int(samples.len() as i32)];
        // Blockiert, bis wieder Platz ist: gibt den Takt vor
        if env.call_method(&track, "write", "([SII)I", &args)?.i()? < 0 {
            result = Err(jni::errors::Error::JavaException);
            break;
        }
    }
    env.call_method(&track, "stop", "()V", &[])?;
    env.call_method(&track, "release", "()V", &[])?;
    result
}
