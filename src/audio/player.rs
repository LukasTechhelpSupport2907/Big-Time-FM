//! Wiedergabe: HTTP-Stream -> MP3-Dekoder -> Soundkarte.
//! Jeder Start bekommt eine Generationsnummer; alte Threads beenden sich selbst.
use super::dsp::{Dsp, Sound};
use super::icy::IcyReader;
#[cfg(not(firetv))]
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
#[cfg(not(firetv))]
type Stream = cpal::Stream;
#[cfg(firetv)]
type Stream = super::track::Track;
use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use symphonia::core::audio::SampleBuffer;
use symphonia::core::codecs::DecoderOptions;
use symphonia::core::errors::Error as SymError;
use symphonia::core::formats::FormatOptions;
use symphonia::core::io::{MediaSourceStream, ReadOnlySource};
use symphonia::core::meta::MetadataOptions;
use symphonia::core::probe::Hint;

const STALL: Duration = Duration::from_secs(15);

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum State {
    Stopped,
    Connecting,
    Playing,
    Retrying,
}

/// Angaben, die der Server über den Stream macht. Leer, wenn er sie nicht sendet.
#[derive(Clone, Default)]
pub struct Info {
    pub name: String,
    pub genre: String,
    pub bitrate: String,
    pub rate: u32,
    pub channels: usize,
    /// Audiosystem, über das gerade ausgegeben wird
    pub output: String,
}

struct Shared {
    info: Info,

    state: State,
    title: String,
    error: String,
    last_data: Instant,
}

#[derive(Clone)]
pub struct Player {
    url: Arc<Mutex<String>>,
    generation: Arc<AtomicU64>,
    audible: Arc<AtomicBool>,
    pub sound: Arc<Sound>,
    volume: Arc<AtomicU32>,
    shared: Arc<Mutex<Shared>>,
    wake: Arc<dyn Fn() + Send + Sync>,
    /// Gewähltes Ausgabegerät, leer = Standard des Systems
    device: Arc<Mutex<String>>,
}

impl Player {
    pub fn new(url: String, volume: f32, wake: impl Fn() + Send + Sync + 'static) -> Self {
        Self {
            url: Arc::new(Mutex::new(url)),
            generation: Arc::default(),
            audible: Arc::default(),
            sound: Arc::default(),
            volume: Arc::new(AtomicU32::new(volume.to_bits())),
            shared: Arc::new(Mutex::new(Shared {
                info: Info::default(),
                state: State::Stopped,
                title: String::new(),
                error: String::new(),
                last_data: Instant::now(),
            })),
            wake: Arc::new(wake),
            device: Arc::default(),
        }
    }

    pub fn url(&self) -> String {
        self.url.lock().unwrap().clone()
    }
    /// Anderen Sender wählen; eine laufende Verbindung wechselt mit.
    pub fn set_url(&self, url: &str) {
        if self.url() != url {
            *self.url.lock().unwrap() = url.to_string();
            if self.state() != State::Stopped {
                self.connect();
            }
        }
    }

    pub fn state(&self) -> State {
        self.shared.lock().unwrap().state
    }
    pub fn title(&self) -> String {
        self.shared.lock().unwrap().title.clone()
    }
    pub fn error(&self) -> String {
        self.shared.lock().unwrap().error.clone()
    }
    pub fn set_volume(&self, v: f32) {
        self.volume.store(v.to_bits(), Ordering::Relaxed);
    }

    /// Ausgabegerät wählen; die laufende Wiedergabe wechselt sofort.
    pub fn set_device(&self, name: &str) {
        let mut d = self.device.lock().unwrap();
        if *d != name {
            *d = name.to_string();
        }
    }
    fn device(&self) -> String {
        self.device.lock().unwrap().clone()
    }

    pub fn info(&self) -> Info {
        self.shared.lock().unwrap().info.clone()
    }
    /// Ob Ton ausgegeben werden soll (nicht nur verbunden).
    pub fn audible(&self) -> bool {
        self.audible.load(Ordering::SeqCst)
    }

    /// Ton aus. Mit `keep` bleibt die Verbindung für Titelinfos bestehen.
    pub fn stop(&self, keep: bool) {
        self.audible.store(false, Ordering::SeqCst);
        self.sound.clear_spectrum();
        if !keep {
            self.disconnect();
        }
        (self.wake)();
    }

    pub fn play(&self) {
        self.audible.store(true, Ordering::SeqCst);
        if matches!(self.state(), State::Stopped | State::Retrying) {
            self.connect();
        }
        (self.wake)();
    }

    pub fn disconnect(&self) {
        self.generation.fetch_add(1, Ordering::SeqCst);
        let mut s = self.shared.lock().unwrap();
        s.state = State::Stopped;
        s.title.clear();
        s.error.clear();
        self.sound.clear_spectrum();
        drop(s);
        (self.wake)();
    }

    pub fn connect(&self) {
        let generation = self.generation.fetch_add(1, Ordering::SeqCst) + 1;
        {
            let mut s = self.shared.lock().unwrap();
            s.state = State::Connecting;
            s.error.clear();
            s.last_data = Instant::now();
        }
        let me = self.clone();
        std::thread::spawn(move || {
            let mut wait = 1;
            while me.current(generation) {
                let started = Instant::now();
                let result = me.session(generation);
                if !me.current(generation) {
                    break;
                }
                me.update(generation, |s| {
                    s.state = State::Retrying;
                    s.error = result.err().unwrap_or_else(|| "Stream beendet".into());
                });
                if started.elapsed() > Duration::from_secs(30) {
                    wait = 1;
                }
                std::thread::sleep(Duration::from_secs(wait));
                wait = (wait * 2).min(15);
                me.update(generation, |s| s.last_data = Instant::now());
            }
        });
    }

    /// Regelmäßig aufrufen: startet neu, wenn die Verbindung stumm hängt.
    pub fn watchdog(&self) {
        let stalled = {
            let s = self.shared.lock().unwrap();
            s.state != State::Stopped && s.last_data.elapsed() > STALL
        };
        if stalled {
            self.connect();
        }
    }

    fn current(&self, generation: u64) -> bool {
        self.generation.load(Ordering::SeqCst) == generation
    }

    fn update(&self, generation: u64, f: impl FnOnce(&mut Shared)) {
        {
            let mut s = self.shared.lock().unwrap();
            if !self.current(generation) {
                return;
            }
            f(&mut s);
        }
        (self.wake)();
    }

    fn session(&self, generation: u64) -> Result<(), String> {
        let agent: ureq::Agent = ureq::Agent::config_builder()
            .timeout_connect(Some(Duration::from_secs(10)))
            .timeout_recv_response(Some(Duration::from_secs(10)))
            .user_agent(concat!("BigTimeFM-App/", env!("CARGO_PKG_VERSION")))
            .build()
            .into();
        let response = agent
            .get(self.url())
            .header("Icy-MetaData", "1")
            .call()
            .map_err(|e| format!("Keine Verbindung: {e}"))?;
        let interval = response
            .headers()
            .get("icy-metaint")
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.parse().ok())
            .unwrap_or(0);
        let header = |name: &str| {
            response.headers().get(name).map(|v| String::from_utf8_lossy(v.as_bytes()).trim().to_string()).unwrap_or_default()
        };
        let info = Info {
            name: header("icy-name"),
            genre: header("icy-genre"),
            bitrate: header("icy-br"),
            ..Info::default()
        };
        self.update(generation, |s| s.info = info);
        let me = self.clone();
        let reader = IcyReader::new(response.into_body().into_reader(), interval, move |t| {
            me.update(generation, |s| s.title = t);
        });

        // ureq-Reader ist Send, aber nicht Sync; der Mutex erfüllt die Anforderung.
        let source = ReadOnlySource::new(SyncReader(Mutex::new(Box::new(reader))));
        let stream = MediaSourceStream::new(Box::new(source), Default::default());
        let mut hint = Hint::new();
        hint.with_extension("mp3");
        let mut format = symphonia::default::get_probe()
            .format(&hint, stream, &FormatOptions::default(), &MetadataOptions::default())
            .map_err(|e| format!("Unbekanntes Format: {e}"))?
            .format;
        let track = format.default_track().ok_or("Keine Tonspur")?;
        let id = track.id;
        let mut decoder = symphonia::default::get_codecs()
            .make(&track.codec_params, &DecoderOptions::default())
            .map_err(|e| format!("Dekoder: {e}"))?;

        let mut output: Option<Output> = None;
        while self.current(generation) {
            let packet = format.next_packet().map_err(|e| format!("Verbindung verloren: {e}"))?;
            if packet.track_id() != id {
                continue;
            }
            let audio = match decoder.decode(&packet) {
                Ok(a) => a,
                Err(SymError::DecodeError(_)) => continue,
                Err(e) => return Err(format!("Dekoder: {e}")),
            };
            let spec = *audio.spec();
            let mut samples = SampleBuffer::<f32>::new(audio.capacity() as u64, spec);
            samples.copy_interleaved_ref(audio);
            let channels = spec.channels.count();
            // Stumm verbunden: kein Audiogerät belegen
            // Anderes Gerät gewählt oder das gewählte ist wieder da: neu öffnen
            if let Some(out) = output.as_mut()
                && (out.wanted != self.device() || out.returned())
            {
                output = None;
            }
            if !self.audible() {
                output = None;
            } else if output.is_none() {
                let out = Output::open(spec.rate, self, generation)?;
                let name = out.name.clone();
                self.update(generation, |s| s.info.output = name);
                output = Some(out);
            }
            if let Some(out) = output.as_mut() {
                out.push(samples.samples(), channels);
            }
            self.update(generation, |s| {
                s.info.rate = spec.rate;
                s.info.channels = channels;
                s.last_data = Instant::now();
                s.state = State::Playing;
                s.error.clear();
            });
            // Puffer nicht über ~3 s wachsen lassen
            // Nimmt die Soundkarte nichts mehr ab, neu verbinden statt stumm zu hängen.
            let mut progress = (usize::MAX, Instant::now());
            while let Some(out) = output.as_ref()
                && out.buffered_secs() > 1.5
                && self.audible()
                && self.current(generation)
                && out.wanted == self.device()
            {
                let queued = out.queue.lock().unwrap().len();
                if queued < progress.0 {
                    progress = (queued, Instant::now());
                }
                if out.failed() || progress.1.elapsed() > Duration::from_secs(5) {
                    return Err("Audiogerät reagiert nicht. Ausgabegerät im System prüfen.".into());
                }
                std::thread::sleep(Duration::from_millis(20));
                self.update(generation, |s| s.last_data = Instant::now());
            }
        }
        Ok(())
    }
}

struct SyncReader(Mutex<Box<dyn std::io::Read + Send>>);
impl std::io::Read for SyncReader {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        self.0.get_mut().unwrap().read(buf)
    }
}

type Queue = Arc<Mutex<VecDeque<[f32; 2]>>>;

/// Stereo-Ringpuffer vor der Soundkarte.
struct Output {
    queue: Queue,
    error: Arc<AtomicBool>,
    source_rate: u32,
    rate: u32,
    position: f64,
    name: String,
    /// gewünschtes Gerät beim Öffnen
    wanted: String,
    /// ob das gewünschte Gerät zuletzt angeschlossen war
    present: bool,
    checked: Instant,
    _stream: Stream,
}

#[derive(Clone)]
struct Feed {
    queue: Queue,
    volume: Arc<AtomicU32>,
    current: Arc<AtomicU64>,
    error: Arc<AtomicBool>,
    generation: u64,
    sound: Arc<Sound>,
}

#[cfg(not(firetv))]
fn build<T: cpal::SizedSample + cpal::FromSample<f32>>(
    device: &cpal::Device,
    config: cpal::StreamConfig,
    feed: Feed,
) -> Result<cpal::Stream, cpal::Error> {
    let ch = config.channels as usize;
    let error = feed.error.clone();
    let mut dsp = Dsp::new(config.sample_rate);
    device.build_output_stream(
        config,
        move |data: &mut [T], _: &cpal::OutputCallbackInfo| {
            data.fill(T::EQUILIBRIUM);
            if feed.current.load(Ordering::Relaxed) != feed.generation {
                return;
            }
            // quadratische Kennlinie, fühlt sich gleichmäßiger an
            let v = f32::from_bits(feed.volume.load(Ordering::Relaxed)).powi(2);
            dsp.prepare(&feed.sound);
            let mut q = feed.queue.lock().unwrap();
            for frame in data.chunks_mut(ch) {
                let Some([l, r]) = q.pop_front() else { break };
                let (l, r) = dsp.frame(l, r, v);
                if ch == 1 {
                    frame[0] = T::from_sample((l + r) * 0.5);
                } else {
                    frame[0] = T::from_sample(l);
                    frame[1] = T::from_sample(r);
                }
            }
            dsp.publish(&feed.sound);
        },
        move |e| {
            // Aussetzer sind harmlos, ein entferntes Gerät nicht.
            let text = e.to_string().to_lowercase();
            if text.contains("not available") || text.contains("disconnect") || text.contains("invalidated") {
                error.store(true, Ordering::Relaxed);
            }
        },
        None,
    )
}

#[cfg(not(firetv))]
fn device_name(device: &cpal::Device) -> Option<String> {
    device.description().ok().map(|d| d.name().trim().to_string()).filter(|n| !n.is_empty())
}

#[cfg(not(firetv))]
/// Alle angeschlossenen Ausgabegeräte. Kann kurz blockieren.
pub fn output_devices() -> Vec<String> {
    let Ok(devices) = cpal::default_host().output_devices() else { return Vec::new() };
    let mut names: Vec<String> = Vec::new();
    for name in devices.filter_map(|d| device_name(&d)) {
        // Android meldet auch Telefonie- und interne Kanäle
        let low = name.to_lowercase();
        let internal = cfg!(target_os = "android") && (low.contains("telephony") || low.contains("submix") || low.contains("earpiece"));
        if !internal && !names.contains(&name) {
            names.push(name);
        }
    }
    names
}

/// Auf dem Fernseher bestimmt das System, wo der Ton herauskommt.
#[cfg(firetv)]
pub fn output_devices() -> Vec<String> {
    Vec::new()
}

#[cfg(firetv)]
fn open_track(source_rate: u32, feed: Feed) -> Result<(Stream, u32, bool), String> {
    let mut dsp = Dsp::new(source_rate);
    let mut mix: Vec<f32> = Vec::new();
    let error = feed.error.clone();
    let track = super::track::Track::open(source_rate, error, move |data| {
        data.fill(0);
        if feed.current.load(Ordering::Relaxed) != feed.generation {
            return;
        }
        let v = f32::from_bits(feed.volume.load(Ordering::Relaxed)).powi(2);
        dsp.prepare(&feed.sound);
        mix.clear();
        {
            // Sperre nicht über die Rechnerei halten
            let mut q = feed.queue.lock().unwrap();
            let n = q.len().min(data.len() / 2);
            mix.extend(q.drain(..n).flatten());
        }
        for (out, [l, r]) in data.chunks_exact_mut(2).zip(mix.as_chunks::<2>().0) {
            let (l, r) = dsp.frame(*l, *r, v);
            out[0] = (l.clamp(-1.0, 1.0) * 32767.0) as i16;
            out[1] = (r.clamp(-1.0, 1.0) * 32767.0) as i16;
        }
        dsp.publish(&feed.sound);
    })?;
    Ok((track, source_rate, false))
}

#[cfg(not(firetv))]
fn find(host: &cpal::Host, name: &str) -> Option<cpal::Device> {
    if name.is_empty() {
        return None;
    }
    host.output_devices().ok()?.find(|d| device_name(d).as_deref() == Some(name))
}

#[cfg(not(firetv))]
fn open_on(host: cpal::Host, wanted: &str, source_rate: u32, feed: &Feed) -> Result<(cpal::Stream, u32, bool), String> {
    let chosen = find(&host, wanted);
    let fallback = !wanted.is_empty() && chosen.is_none();
    let device = chosen.or_else(|| host.default_output_device()).ok_or("Kein Audiogerät gefunden")?;
    let default = device.default_output_config().map_err(|e| e.to_string())?;
    let attempt = |rate: u32, channels: u16, format: cpal::SampleFormat| {
        let config = cpal::StreamConfig { channels, sample_rate: rate, buffer_size: cpal::BufferSize::Default };
        let stream = match format {
            cpal::SampleFormat::F32 => build::<f32>(&device, config, feed.clone()),
            cpal::SampleFormat::I32 => build::<i32>(&device, config, feed.clone()),
            cpal::SampleFormat::U16 => build::<u16>(&device, config, feed.clone()),
            _ => build::<i16>(&device, config, feed.clone()),
        }
        .map_err(|e| e.to_string())?;
        stream.play().map_err(|e| e.to_string())?;
        Ok::<_, String>((stream, rate, fallback))
    };
    attempt(source_rate, 2, cpal::SampleFormat::F32)
        .or_else(|_| attempt(source_rate, 2, cpal::SampleFormat::I16))
        .or_else(|_| attempt(default.sample_rate(), default.channels(), default.sample_format()))
}

impl Output {
    fn open(source_rate: u32, player: &Player, generation: u64) -> Result<Self, String> {
        let feed = Feed {
            queue: Arc::default(),
            error: Arc::default(),
            volume: player.volume.clone(),
            current: player.generation.clone(),
            sound: player.sound.clone(),
            generation,
        };
        #[cfg(firetv)]
        let (opened, wanted) = (open_track(source_rate, feed.clone()).map(|s| (s, "Fire TV".to_string())), String::new());
        #[cfg(not(firetv))]
        let (opened, wanted) = {
            // Standardweg des Systems (PulseAudio, WASAPI, AAudio)
            let first = cpal::default_host();
            let name = first.id().to_string();
            let wanted = player.device();
            let opened = open_on(first, &wanted, source_rate, &feed).map(|s| (s, name));
            // Linux ohne Tonserver: direkt ALSA
            #[cfg(target_os = "linux")]
            let opened = opened.or_else(|_| {
                let alsa = cpal::host_from_id(cpal::HostId::Alsa).map_err(|e| e.to_string())?;
                open_on(alsa, &wanted, source_rate, &feed).map(|s| (s, "ALSA".to_string())).map_err(|e| e.to_string())
            });
            (opened, wanted)
        };
        let ((stream, rate, fallback), name) = opened.map_err(|e| format!("Audio: {e}"))?;
        let name = if fallback || wanted.is_empty() { name } else { wanted.clone() };
        Ok(Self {
            queue: feed.queue,
            error: feed.error,
            source_rate,
            rate,
            position: 0.0,
            name,
            wanted,
            present: !fallback,
            checked: Instant::now(),
            _stream: stream,
        })
    }

    fn push(&mut self, samples: &[f32], channels: usize) {
        let channels = channels.max(1);
        let frames = samples.len() / channels;
        let at = |i: usize| {
            let l = samples[i * channels];
            [l, if channels > 1 { samples[i * channels + 1] } else { l }]
        };
        let step = self.source_rate as f64 / self.rate as f64;
        let mut q = self.queue.lock().unwrap();
        while (self.position as usize) < frames {
            let i = self.position as usize;
            let t = self.position.fract() as f32;
            let (a, b) = (at(i), at((i + 1).min(frames - 1)));
            q.push_back([a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]);
            self.position += step;
        }
        self.position -= frames as f64;
    }

    fn buffered_secs(&self) -> f32 {
        self.queue.lock().unwrap().len() as f32 / self.rate as f32
    }
    /// Ob das gewählte Gerät ab- und wieder angesteckt wurde (alle 3 s geprüft).
    /// Beim Abstecken verschiebt das System den Ton selbst, zurück holt es ihn nicht.
    fn returned(&mut self) -> bool {
        if self.wanted.is_empty() || self.checked.elapsed() < Duration::from_secs(3) {
            return false;
        }
        self.checked = Instant::now();
        let there = output_devices().contains(&self.wanted);
        let back = there && !self.present;
        self.present = there;
        back
    }

    fn failed(&self) -> bool {
        self.error.load(Ordering::Relaxed)
    }
}
