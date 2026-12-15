use bevy::prelude::*;
use lewton::inside_ogg::OggStreamReader;
use std::collections::VecDeque;
use std::fs::File;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

const SAMPLE_RATE: u32 = 44100;
/// Frames mixed per write. Small, so a roar starts within a few milliseconds of the key press.
const CHUNK_FRAMES: usize = 256;
/// Most audio we let wait in the pipe to the sink process (about 46 ms). Left to itself the
/// mixer fills the whole 64 KB pipe, and every sound then plays a third of a second late.
#[cfg(target_os = "linux")]
const MAX_QUEUED_BYTES: usize = 2048 * 4;
/// A voice line that is cut short fades out over this many samples (30 ms) instead of clicking.
const VOICE_FADE_SAMPLES: usize = (SAMPLE_RATE as usize * 30) / 1000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SoundFx {
    TrexRoar,
    Stomp,
    Chomp,
    SlurpBurp,
    Splash,
    Boing,
    VolcanoRumble,
    VolcanoBoom,
    WingFlap,
    Charge,
    Sparkle,
    TummyRumble,
    UiPop,
}

#[allow(dead_code)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VoiceClip {
    Welcome,
    SwitchTrex,
    SwitchPtero,
    SwitchTricera,
    SwitchBrachio,
    RoarFun,
    RoarEcho,
    StompFun,
    FlyUp,
    ChargeFun,
    TallSnack,
    TummyRumble,
    Thirsty,
    ChompYum,
    SlurpBurp,
    MudBath,
    WashClean,
    ChiliSpicy,
    BonkBoing,
    TinyArmsJoke,
    DanceParty,
    NewHat,
    VolcanoRumble,
    VolcanoBoom,
    EggFound,
    StarFound,
    FriendHappy,
    TeachIntro,
    TeachWhatIs,
    TeachDouble,
    TeachHalf,
    OpPlus,
    OpMinus,
    TeachCorrect1,
    TeachCorrect2,
    TeachTryAgain1,
    TeachTryAgain2,
    Num(u8),
}

impl VoiceClip {
    pub fn file_stem(self) -> String {
        match self {
            VoiceClip::Welcome => "welcome".into(),
            VoiceClip::SwitchTrex => "switch_trex".into(),
            VoiceClip::SwitchPtero => "switch_ptero".into(),
            VoiceClip::SwitchTricera => "switch_tricera".into(),
            VoiceClip::SwitchBrachio => "switch_brachio".into(),
            VoiceClip::RoarFun => "roar_fun".into(),
            VoiceClip::RoarEcho => "roar_echo".into(),
            VoiceClip::StompFun => "stomp_fun".into(),
            VoiceClip::FlyUp => "fly_up".into(),
            VoiceClip::ChargeFun => "charge_fun".into(),
            VoiceClip::TallSnack => "tall_snack".into(),
            VoiceClip::TummyRumble => "tummy_rumble".into(),
            VoiceClip::Thirsty => "thirsty".into(),
            VoiceClip::ChompYum => "chomp_yum".into(),
            VoiceClip::SlurpBurp => "slurp_burp".into(),
            VoiceClip::MudBath => "mud_bath".into(),
            VoiceClip::WashClean => "wash_clean".into(),
            VoiceClip::ChiliSpicy => "chili_spicy".into(),
            VoiceClip::BonkBoing => "bonk_boing".into(),
            VoiceClip::TinyArmsJoke => "tiny_arms_joke".into(),
            VoiceClip::DanceParty => "dance_party".into(),
            VoiceClip::NewHat => "new_hat".into(),
            VoiceClip::VolcanoRumble => "volcano_rumble".into(),
            VoiceClip::VolcanoBoom => "volcano_boom".into(),
            VoiceClip::EggFound => "egg_found".into(),
            VoiceClip::StarFound => "star_found".into(),
            VoiceClip::FriendHappy => "friend_happy".into(),
            VoiceClip::TeachIntro => "teach_intro".into(),
            VoiceClip::TeachWhatIs => "teach_what_is".into(),
            VoiceClip::TeachDouble => "teach_double".into(),
            VoiceClip::TeachHalf => "teach_half".into(),
            VoiceClip::OpPlus => "op_plus".into(),
            VoiceClip::OpMinus => "op_minus".into(),
            VoiceClip::TeachCorrect1 => "teach_correct_1".into(),
            VoiceClip::TeachCorrect2 => "teach_correct_2".into(),
            VoiceClip::TeachTryAgain1 => "teach_try_again_1".into(),
            VoiceClip::TeachTryAgain2 => "teach_try_again_2".into(),
            VoiceClip::Num(n) => format!("num_{}", n.min(20)),
        }
    }
}

/// Who is speaking decides who may interrupt whom.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum VoicePriority {
    /// Jokes and reactions. The line being spoken finishes; the newest one waits behind it.
    Chatter,
    /// "Teach T-Rex!" questions and feedback. These cut in at once and cannot be
    /// talked over, so a volcano rumble never swallows half a maths question.
    Lesson,
}

/// Voice lines waiting for the mixer, plus what the mixer is doing with them.
struct VoiceQueue {
    clips: VecDeque<Vec<f32>>,
    priority: VoicePriority,
    /// The mixer is in the middle of a clip from the current request.
    playing: bool,
    /// The mixer should fade out the clip it is playing and move on.
    cut_current: bool,
}

impl VoiceQueue {
    fn new() -> Self {
        Self {
            clips: VecDeque::new(),
            priority: VoicePriority::Chatter,
            playing: false,
            cut_current: false,
        }
    }

    /// Would a request at this priority be spoken, or dropped?
    fn accepts(&self, priority: VoicePriority) -> bool {
        let active = self.playing || !self.clips.is_empty();
        !active || priority >= self.priority
    }

    /// Replace whatever is waiting with `clips`. Returns false if something more
    /// important is still being said, in which case nothing changes.
    fn submit(&mut self, priority: VoicePriority, clips: Vec<Vec<f32>>) -> bool {
        if !self.accepts(priority) {
            return false;
        }
        self.clips = clips.into();
        self.priority = priority;
        if priority == VoicePriority::Lesson && self.playing {
            self.cut_current = true;
        }
        true
    }

    /// Mixer: the next clip to play, if any.
    fn next_clip(&mut self) -> Option<Vec<f32>> {
        let next = self.clips.pop_front();
        self.playing = next.is_some();
        next
    }

    /// Mixer: the clip it was playing has ended (or finished fading out).
    fn clip_done(&mut self) {
        self.playing = false;
    }

    /// Mixer: was it asked to cut the current clip? Clears the request.
    fn take_cut(&mut self) -> bool {
        std::mem::take(&mut self.cut_current)
    }
}

struct ActiveSample {
    samples: Vec<f32>, // mono 44.1kHz
    cursor: usize,
    gain: f32,
}

struct SharedAudio {
    muted: AtomicBool,
    sfx_queue: Mutex<Vec<ActiveSample>>,
    voice: Mutex<VoiceQueue>,
    voices_dir: PathBuf,
    lang: Mutex<String>,
}

#[derive(Resource)]
pub struct DinoSound {
    shared: Arc<SharedAudio>,
    stop: Arc<AtomicBool>,
}

impl Drop for DinoSound {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

impl DinoSound {
    pub fn initialize(assets_dir: &Path) -> Self {
        let shared = Arc::new(SharedAudio {
            muted: AtomicBool::new(false),
            sfx_queue: Mutex::new(Vec::new()),
            voice: Mutex::new(VoiceQueue::new()),
            voices_dir: assets_dir.join("voices"),
            lang: Mutex::new("en".to_string()),
        });
        let stop = Arc::new(AtomicBool::new(false));

        let sh = shared.clone();
        let st = stop.clone();
        let _ = std::thread::Builder::new()
            .name("dino-island-audio".into())
            .spawn(move || {
                #[cfg(target_os = "linux")]
                run_linux_mixer(sh, st);
            });

        Self { shared, stop }
    }

    pub fn set_muted(&self, muted: bool) {
        self.shared.muted.store(muted, Ordering::Relaxed);
    }

    pub fn play_sfx(&self, fx: SoundFx) {
        if self.shared.muted.load(Ordering::Relaxed) {
            return;
        }
        let samples = synth_sfx(fx);
        let gain = match fx {
            SoundFx::TrexRoar | SoundFx::VolcanoBoom => 0.56,
            SoundFx::VolcanoRumble | SoundFx::Stomp => 0.48,
            _ => 0.42,
        };
        if let Ok(mut q) = self.shared.sfx_queue.lock() {
            if q.len() < 10 {
                q.push(ActiveSample {
                    samples,
                    cursor: 0,
                    gain,
                });
            }
        }
    }

    /// Is a voice line being spoken, or about to be?
    pub fn is_speaking(&self) -> bool {
        self.shared
            .voice
            .lock()
            .is_ok_and(|vq| vq.playing || !vq.clips.is_empty())
    }

    /// Speak a dinosaur joke or reaction. If another one is mid-sentence it finishes first;
    /// if a lesson is being spoken, this line is skipped.
    pub fn play_voice(&self, clip: VoiceClip) {
        self.speak(VoicePriority::Chatter, &[clip]);
    }

    /// Speak "Teach T-Rex!" audio: a question built from several clips back-to-back, or the
    /// feedback to an answer. It starts at once (fading out whatever was being said) and
    /// nothing but another lesson line can interrupt it.
    pub fn play_lesson(&self, clips: &[VoiceClip]) {
        self.speak(VoicePriority::Lesson, clips);
    }

    fn speak(&self, priority: VoicePriority, clips: &[VoiceClip]) {
        if self.shared.muted.load(Ordering::Relaxed) {
            return;
        }
        // Don't decode a line that would only be dropped.
        if !self.shared.voice.lock().is_ok_and(|vq| vq.accepts(priority)) {
            return;
        }
        let lang = self
            .shared
            .lang
            .lock()
            .map(|l| l.clone())
            .unwrap_or_else(|_| "en".into());
        let dir = self.shared.voices_dir.join(&lang);

        let mut decoded = Vec::new();
        for &c in clips {
            let path = dir.join(format!("{}.ogg", c.file_stem()));
            if let Some(pcm) = decode_ogg_mono_44k(&path) {
                decoded.push(pcm);
            }
        }
        if decoded.is_empty() {
            return;
        }
        if let Ok(mut vq) = self.shared.voice.lock() {
            vq.submit(priority, decoded);
        }
    }
}

fn decode_ogg_mono_44k(path: &Path) -> Option<Vec<f32>> {
    let file = File::open(path).ok()?;
    let mut reader = OggStreamReader::new(file).ok()?;
    let channels = reader.ident_hdr.audio_channels.max(1) as usize;
    let src_rate = reader.ident_hdr.audio_sample_rate.max(8000);
    let mut mono = Vec::new();
    while let Ok(Some(pck)) = reader.read_dec_packet_itl() {
        for frame in pck.chunks_exact(channels) {
            let mut sum = 0.0_f32;
            for &s in frame {
                sum += s as f32 / 32768.0;
            }
            mono.push(sum / channels as f32);
        }
    }
    if mono.is_empty() {
        return None;
    }
    if src_rate == SAMPLE_RATE {
        return Some(mono);
    }
    // Linear resample to 44.1kHz if needed
    let ratio = src_rate as f64 / SAMPLE_RATE as f64;
    let out_len = ((mono.len() as f64) / ratio) as usize;
    let mut out = Vec::with_capacity(out_len);
    for i in 0..out_len {
        let pos = i as f64 * ratio;
        let idx = (pos as usize).min(mono.len() - 1);
        let next = (idx + 1).min(mono.len() - 1);
        let frac = (pos - idx as f64) as f32;
        out.push(mono[idx] * (1.0 - frac) + mono[next] * frac);
    }
    Some(out)
}

/// Fun, lively procedural dinosaur sound effects!
fn synth_sfx(fx: SoundFx) -> Vec<f32> {
    let sr = SAMPLE_RATE as f32;
    let mut rng_state: u32 = 0x1234_5678;
    let mut noise = || -> f32 {
        rng_state = rng_state.wrapping_mul(1664525).wrapping_add(1013904223);
        ((rng_state >> 16) as f32 / 32768.0) - 1.0
    };

    match fx {
        SoundFx::TrexRoar => {
            let len = (sr * 0.92) as usize;
            let mut out = Vec::with_capacity(len);
            let mut phase = 0.0_f32;
            for i in 0..len {
                let t = i as f32 / sr;
                let k = t / 0.92;
                let env = (k * 8.0).min(1.0) * (1.0 - k).powf(0.8);
                let f0 = 148.0 - 68.0 * k + (t * 28.0).sin() * 14.0;
                phase += std::f32::consts::TAU * f0 / sr;
                let growl = phase.sin() * 0.55 + (phase * 2.02).sin() * 0.30 + (phase * 3.1).sin() * 0.18;
                let breath = noise() * 0.28;
                out.push(((growl + breath) * 1.45).tanh() * env);
            }
            out
        }
        SoundFx::Stomp => {
            let len = (sr * 0.36) as usize;
            let mut out = Vec::with_capacity(len);
            let mut phase = 0.0_f32;
            for i in 0..len {
                let t = i as f32 / sr;
                let k = t / 0.36;
                let env = (1.0 - k).powf(2.1);
                let f = 115.0 * (1.0 - k * 0.65) + 32.0;
                phase += std::f32::consts::TAU * f / sr;
                out.push((phase.sin() * 0.85 + noise() * 0.25 * (1.0 - k)) * env);
            }
            out
        }
        SoundFx::Chomp => {
            let len = (sr * 0.22) as usize;
            let mut out = Vec::with_capacity(len);
            for i in 0..len {
                let t = i as f32 / sr;
                let k = t / 0.22;
                let env = (1.0 - k).powf(1.8);
                let crunch = noise() * (0.4 + 0.6 * (t * 75.0).sin().abs());
                let snap = (t * 420.0 * std::f32::consts::TAU).sin() * (1.0 - k).powi(3) * 0.5;
                out.push((crunch * 0.65 + snap) * env);
            }
            out
        }
        SoundFx::SlurpBurp => {
            let len = (sr * 0.72) as usize;
            let mut out = Vec::with_capacity(len);
            let mut p1 = 0.0_f32;
            for i in 0..len {
                let t = i as f32 / sr;
                if t < 0.36 {
                    // Ascending watery slurp
                    let k = t / 0.36;
                    let f = 240.0 + k * 540.0 + (t * 36.0).sin() * 45.0;
                    p1 += std::f32::consts::TAU * f / sr;
                    let env = (k * 6.0).min(1.0) * (1.0 - k * 0.4);
                    out.push((p1.sin() * 0.5 + noise() * 0.25) * env * 0.75);
                } else {
                    // Funny bubbly burp!
                    let k = (t - 0.36) / 0.36;
                    let f = 115.0 - k * 35.0 + (t * 34.0).sin() * 28.0;
                    p1 += std::f32::consts::TAU * f / sr;
                    let env = (k * 10.0).min(1.0) * (1.0 - k).powf(1.2);
                    out.push((p1.sin() * 0.7 + (p1 * 2.5).sin() * 0.3).tanh() * env * 0.8);
                }
            }
            out
        }
        SoundFx::Splash => {
            let len = (sr * 0.42) as usize;
            let mut out = Vec::with_capacity(len);
            let mut lp = 0.0_f32;
            for i in 0..len {
                let k = i as f32 / len as f32;
                let env = (k * 12.0).min(1.0) * (1.0 - k).powf(1.5);
                let n = noise();
                lp = lp * 0.78 + n * 0.22;
                out.push((n * 0.5 + lp * 0.6) * env * 0.85);
            }
            out
        }
        SoundFx::Boing => {
            let len = (sr * 0.48) as usize;
            let mut out = Vec::with_capacity(len);
            let mut ph = 0.0_f32;
            for i in 0..len {
                let t = i as f32 / sr;
                let k = t / 0.48;
                let env = (1.0 - k).powf(1.3);
                let f = 190.0 + 340.0 * k + (t * 28.0).sin() * 68.0 * (1.0 - k * 0.5);
                ph += std::f32::consts::TAU * f / sr;
                out.push(ph.sin() * env * 0.85);
            }
            out
        }
        SoundFx::VolcanoRumble => {
            let len = (sr * 1.4) as usize;
            let mut out = Vec::with_capacity(len);
            let mut lp = 0.0_f32;
            for i in 0..len {
                let t = i as f32 / sr;
                let k = t / 1.4;
                let env = (k * 4.0).min(1.0) * (1.0 - k).powf(0.8);
                lp = lp * 0.94 + noise() * 0.06;
                let sub = (t * 52.0 * std::f32::consts::TAU).sin() * 0.45;
                out.push((lp * 4.0 + sub).tanh() * env * 0.75);
            }
            out
        }
        SoundFx::VolcanoBoom => {
            let len = (sr * 1.25) as usize;
            let mut out = Vec::with_capacity(len);
            let mut lp = 0.0_f32;
            let mut ph = 0.0_f32;
            for i in 0..len {
                let t = i as f32 / sr;
                let k = t / 1.25;
                let env = (1.0 - k).powf(1.5);
                let f = 92.0 * (1.0 - k * 0.6) + 28.0;
                ph += std::f32::consts::TAU * f / sr;
                lp = lp * 0.88 + noise() * 0.12;
                out.push((ph.sin() * 0.65 + lp * 3.2).tanh() * env);
            }
            out
        }
        SoundFx::WingFlap => {
            let len = (sr * 0.24) as usize;
            let mut out = Vec::with_capacity(len);
            let mut lp = 0.0_f32;
            for i in 0..len {
                let k = i as f32 / len as f32;
                let env = (k * std::f32::consts::PI).sin();
                lp = lp * 0.85 + noise() * 0.15;
                out.push(lp * 2.4 * env);
            }
            out
        }
        SoundFx::Charge => {
            let len = (sr * 0.42) as usize;
            let mut out = Vec::with_capacity(len);
            let mut ph = 0.0_f32;
            for i in 0..len {
                let t = i as f32 / sr;
                let k = t / 0.42;
                let f = 140.0 + k * 210.0;
                ph += std::f32::consts::TAU * f / sr;
                let env = (k * 8.0).min(1.0) * (1.0 - k).powf(1.2);
                out.push((ph.sin() * 0.6 + (ph * 2.0).sin() * 0.3) * env);
            }
            out
        }
        SoundFx::Sparkle => {
            let notes = [523.25_f32, 659.25, 783.99, 1046.50];
            let note_len = (sr * 0.095) as usize;
            let mut out = Vec::with_capacity(note_len * notes.len());
            for &freq in &notes {
                for i in 0..note_len {
                    let t = i as f32 / sr;
                    let k = i as f32 / note_len as f32;
                    let env = (k * 16.0).min(1.0) * (1.0 - k).powf(1.4);
                    let sig = (t * freq * std::f32::consts::TAU).sin() * 0.7
                        + (t * freq * 2.0 * std::f32::consts::TAU).sin() * 0.25;
                    out.push(sig * env * 0.65);
                }
            }
            out
        }
        SoundFx::TummyRumble => {
            let len = (sr * 0.78) as usize;
            let mut out = Vec::with_capacity(len);
            let mut ph = 0.0_f32;
            for i in 0..len {
                let t = i as f32 / sr;
                let k = t / 0.78;
                let env = (k * std::f32::consts::PI).sin();
                let f = 68.0 + (t * 14.0).sin() * 24.0;
                ph += std::f32::consts::TAU * f / sr;
                out.push((ph.sin() * 0.75 + (ph * 1.9).sin() * 0.3) * env * 0.7);
            }
            out
        }
        SoundFx::UiPop => {
            let len = (sr * 0.08) as usize;
            let mut out = Vec::with_capacity(len);
            for i in 0..len {
                let t = i as f32 / sr;
                let k = i as f32 / len as f32;
                let f = 460.0 + k * 280.0;
                let env = (1.0 - k).powf(1.8);
                out.push((t * f * std::f32::consts::TAU).sin() * env * 0.55);
            }
            out
        }
    }
}

#[cfg(target_os = "linux")]
fn command_exists(cmd: &str) -> bool {
    Command::new("which")
        .arg(cmd)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

/// The command-line players we can pipe raw 44.1 kHz stereo into, in order of preference.
/// Each is asked for a short buffer; the defaults add up to half a second of delay.
#[cfg(target_os = "linux")]
const LINUX_SINKS: [(&str, &[&str]); 3] = [
    (
        "pw-cat",
        &[
            "--playback",
            "--media-category",
            "Playback",
            "--rate",
            "44100",
            "--channels",
            "2",
            "--format",
            "s16",
            "--latency",
            "40ms",
            "-",
        ],
    ),
    (
        "pacat",
        &[
            "--playback",
            "--client-name=Dino Island",
            "--rate=44100",
            "--channels=2",
            "--format=s16le",
            "--latency-msec=60",
        ],
    ),
    (
        "aplay",
        &["-q", "-f", "S16_LE", "-c", "2", "-r", "44100", "--buffer-time=80000", "-"],
    ),
];

/// Start the first available player. Set `DINO_ISLAND_AUDIO_SINK` to `pw-cat`, `pacat` or
/// `aplay` to force one, e.g. on a machine where PipeWire is installed but PulseAudio owns
/// the speakers.
#[cfg(target_os = "linux")]
fn spawn_linux_sink() -> Option<Child> {
    let forced = std::env::var("DINO_ISLAND_AUDIO_SINK").ok();
    for (cmd, args) in LINUX_SINKS {
        if forced.as_deref().is_some_and(|f| f != cmd) || !command_exists(cmd) {
            continue;
        }
        if let Ok(child) = Command::new(cmd)
            .args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
        {
            return Some(child);
        }
    }
    None
}

/// Bytes written to the sink's pipe that it has not read yet.
#[cfg(target_os = "linux")]
fn queued_bytes(pipe: &std::process::ChildStdin) -> Option<usize> {
    use std::os::fd::AsRawFd;
    let mut queued: libc::c_int = 0;
    // SAFETY: FIONREAD writes one c_int through the pointer, and the fd is open for as
    // long as `pipe` is borrowed.
    let rc = unsafe { libc::ioctl(pipe.as_raw_fd(), libc::FIONREAD, &mut queued) };
    (rc == 0).then_some(queued.max(0) as usize)
}

#[cfg(target_os = "linux")]
fn run_linux_mixer(shared: Arc<SharedAudio>, stop: Arc<AtomicBool>) {
    let Some(mut child) = spawn_linux_sink() else {
        return;
    };
    let Some(mut stdin) = child.stdin.take() else {
        let _ = child.kill();
        return;
    };

    let mut cur_voice: Option<(Vec<f32>, usize)> = None;
    // Counts down while a cut-off voice line fades out.
    let mut voice_fade_left: Option<usize> = None;
    let mut voice_gap_samples: usize = 0;
    let mut pcm_bytes = vec![0u8; CHUNK_FRAMES * 4];
    let mut breeze_lp = 0.0_f32;
    let mut rng_s: u32 = 0x5A17_9311;
    let mut sample_clock: u64 = 0;

    while !stop.load(Ordering::Relaxed) {
        // Stay only a little ahead of the speakers: wait for the sink to play what it
        // already has before mixing more, so new sounds are heard almost immediately.
        if queued_bytes(&stdin).is_some_and(|q| q > MAX_QUEUED_BYTES) {
            std::thread::sleep(Duration::from_millis(2));
            continue;
        }

        let muted = shared.muted.load(Ordering::Relaxed);

        if let Ok(mut vq) = shared.voice.lock() {
            // A lesson line wants the floor: fade out whatever is being said.
            if vq.take_cut() && cur_voice.is_some() && voice_fade_left.is_none() {
                voice_fade_left = Some(VOICE_FADE_SAMPLES);
            }
            // Pull next queued voice clip if idle
            if cur_voice.is_none() && voice_gap_samples == 0 {
                cur_voice = vq.next_clip().map(|pcm| (pcm, 0));
            }
        }
        let mut voice_clip_ended = false;

        let mut active_sfx = shared.sfx_queue.lock().ok();
        let voice_playing = cur_voice.is_some();
        let amb_duck = if voice_playing { 0.35 } else { 1.0 };

        for i in 0..CHUNK_FRAMES {
            let mut mix = 0.0_f32;

            if !muted {
                // Soft tropical breeze ambience (gentle & cozy!)
                rng_s = rng_s.wrapping_mul(1664525).wrapping_add(1013904223);
                let n = ((rng_s >> 16) as f32 / 32768.0) - 1.0;
                breeze_lp = breeze_lp * 0.985 + n * 0.015;
                let swell = 0.65 + 0.35 * ((sample_clock as f32 / 44100.0) * 0.35).sin();
                mix += breeze_lp * 0.14 * swell * amb_duck;

                // Mix active SFX
                if let Some(ref mut sfx_list) = active_sfx {
                    for s in sfx_list.iter_mut() {
                        if s.cursor < s.samples.len() {
                            mix += s.samples[s.cursor] * s.gain * if voice_playing { 0.65 } else { 1.0 };
                            s.cursor += 1;
                        }
                    }
                }

                // Mix active British-English dinosaur voice!
                if voice_gap_samples > 0 {
                    voice_gap_samples -= 1;
                } else if let Some((ref buf, ref mut pos)) = cur_voice {
                    let fade = match voice_fade_left {
                        Some(left) => left as f32 / VOICE_FADE_SAMPLES as f32,
                        None => 1.0,
                    };
                    if *pos < buf.len() && fade > 0.0 {
                        mix += buf[*pos] * 0.82 * fade;
                        *pos += 1;
                        if let Some(ref mut left) = voice_fade_left {
                            *left -= 1;
                        }
                    } else {
                        cur_voice = None;
                        voice_fade_left = None;
                        voice_clip_ended = true;
                        voice_gap_samples = (SAMPLE_RATE as usize) / 14; // crisp natural pause between chained math words!
                    }
                }
            }

            let clamped = mix.clamp(-0.96, 0.96);
            let s16 = (clamped * 32767.0) as i16;
            let bytes = s16.to_le_bytes();
            let base = i * 4;
            pcm_bytes[base] = bytes[0];
            pcm_bytes[base + 1] = bytes[1];
            pcm_bytes[base + 2] = bytes[0];
            pcm_bytes[base + 3] = bytes[1];
            sample_clock += 1;
        }

        if let Some(ref mut sfx_list) = active_sfx {
            sfx_list.retain(|s| s.cursor < s.samples.len());
        }
        drop(active_sfx);
        if voice_clip_ended {
            if let Ok(mut vq) = shared.voice.lock() {
                vq.clip_done();
            }
        }

        if stdin.write_all(&pcm_bytes).is_err() {
            break;
        }
    }

    drop(stdin);
    let _ = child.kill();
    let _ = child.wait();
    std::thread::sleep(Duration::from_millis(10));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn clip() -> Vec<f32> {
        vec![0.0; 8]
    }

    #[test]
    fn chatter_cannot_talk_over_a_lesson() {
        let mut vq = VoiceQueue::new();
        // A five-clip maths question; the mixer has started on the first clip.
        assert!(vq.submit(VoicePriority::Lesson, vec![clip(); 5]));
        assert!(vq.next_clip().is_some());

        // Mount Boom rumbles mid-question: the line is dropped, the question is intact.
        assert!(!vq.submit(VoicePriority::Chatter, vec![clip()]));
        assert_eq!(vq.clips.len(), 4);
        assert!(!vq.take_cut());

        // Still protected in the pause between two clips of the question...
        vq.clip_done();
        assert!(!vq.accepts(VoicePriority::Chatter));

        // ...and while its very last word is being spoken.
        for _ in 0..4 {
            vq.clip_done();
            assert!(vq.next_clip().is_some());
        }
        assert!(vq.clips.is_empty());
        assert!(!vq.accepts(VoicePriority::Chatter));
    }

    #[test]
    fn chatter_resumes_once_the_lesson_has_been_spoken() {
        let mut vq = VoiceQueue::new();
        assert!(vq.submit(VoicePriority::Lesson, vec![clip()]));
        assert!(vq.next_clip().is_some());
        vq.clip_done();
        assert!(vq.next_clip().is_none());

        assert!(vq.submit(VoicePriority::Chatter, vec![clip()]));
        assert_eq!(vq.priority, VoicePriority::Chatter);
    }

    #[test]
    fn lesson_cuts_in_on_chatter_and_on_an_earlier_lesson_line() {
        let mut vq = VoiceQueue::new();
        assert!(vq.submit(VoicePriority::Chatter, vec![clip()]));
        assert!(vq.next_clip().is_some());

        // The question starts: the joke being told is faded out.
        assert!(vq.submit(VoicePriority::Lesson, vec![clip(); 4]));
        assert!(vq.take_cut());
        assert!(vq.next_clip().is_some());

        // The answer comes before the question is finished: feedback replaces the rest.
        assert!(vq.submit(VoicePriority::Lesson, vec![clip()]));
        assert_eq!(vq.clips.len(), 1);
        assert!(vq.take_cut());
    }

    #[test]
    fn newest_chatter_waits_for_the_current_line_to_finish() {
        let mut vq = VoiceQueue::new();
        assert!(vq.submit(VoicePriority::Chatter, vec![clip()]));
        assert!(vq.next_clip().is_some());
        assert!(vq.submit(VoicePriority::Chatter, vec![clip()]));
        assert!(vq.submit(VoicePriority::Chatter, vec![clip()]));
        assert_eq!(vq.clips.len(), 1);
        assert!(!vq.take_cut());
    }
}
