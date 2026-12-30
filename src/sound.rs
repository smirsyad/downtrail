//! Downtrail's sounds: short pings over a low hit, one for each kind of news, told apart by their
//! rhythm. All are built in as stereo 16-bit WAV files, made at the middle level; the other two
//! levels are scaled from them. `dev/redesign/sound/newsroom.py` draws them.

use std::sync::atomic::{AtomicU8, Ordering::Relaxed};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

/// In order of how much they matter: a later one comes through over an earlier one.
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
pub enum Tone {
    Finish,
    Queue,
    Phone,
    /// A download failed. Also what asks for a look when nothing more exact fits.
    Failed,
    /// The disk is full or the data limit is reached.
    Limit,
    /// A virus, or a file that doesn't match its checksum.
    Unsafe,
}

const FILES: [&[u8]; 6] = [
    include_bytes!("../assets/sounds/finish.wav"),
    include_bytes!("../assets/sounds/queue.wav"),
    include_bytes!("../assets/sounds/phone.wav"),
    include_bytes!("../assets/sounds/failed.wav"),
    include_bytes!("../assets/sounds/limit.wav"),
    include_bytes!("../assets/sounds/unsafe.wav"),
];

/// Low, Mid and High against the files, in decibels.
const LEVELS: [f32; 3] = [-5.0, 0.0, 4.0];

/// Events close together get one sound, not a row of them.
const QUIET: Duration = Duration::from_secs(5);

/// The level the user chose (an index of `LEVELS`).
static LEVEL: AtomicU8 = AtomicU8::new(1);

pub fn set_level(level: u8) {
    LEVEL.store(level.min(2), Relaxed);
}

/// Whether `tone` may sound at `now`; if so, it counts as played.
fn due(last: &mut Option<(Instant, Tone)>, tone: Tone, now: Instant) -> bool {
    let due = match *last {
        Some((t, before)) if now.duration_since(t) < QUIET => tone > before,
        _ => true,
    };
    if due {
        *last = Some((now, tone));
    }
    due
}

/// A sound for something that happened: at most one every few seconds.
pub fn for_event(tone: Tone) {
    static LAST: Mutex<Option<(Instant, Tone)>> = Mutex::new(None);
    if LAST.lock().is_ok_and(|mut last| due(&mut last, tone, Instant::now())) {
        play(tone);
    }
}

/// `file` with every sample `decibels` louder. The data begins after the 44-byte header.
fn scaled(file: &[u8], decibels: f32) -> Vec<u8> {
    let gain = 10f32.powf(decibels / 20.0);
    let mut out = file.to_vec();
    for s in out[44..].chunks_exact_mut(2) {
        let v = (f32::from(i16::from_le_bytes([s[0], s[1]])) * gain).round() as i16;
        s.copy_from_slice(&v.to_le_bytes());
    }
    out
}

/// The buffer for a tone at a level, kept for as long as the program runs: Windows reads it
/// while it plays.
fn buffer(tone: Tone, level: u8) -> &'static [u8] {
    static MADE: [OnceLock<Vec<u8>>; 18] = [const { OnceLock::new() }; 18];
    let (t, l) = (tone as usize, usize::from(level.min(2)));
    MADE[t * 3 + l].get_or_init(|| scaled(FILES[t], LEVELS[l]))
}

/// Plays a sound now, without waiting for it: for events (`for_event`) and to let it be heard.
pub fn play(tone: Tone) {
    let wav = buffer(tone, LEVEL.load(Relaxed));
    #[cfg(windows)]
    {
        const SND_ASYNC: u32 = 0x0001;
        const SND_NODEFAULT: u32 = 0x0002;
        const SND_MEMORY: u32 = 0x0004;
        #[link(name = "winmm")]
        extern "system" {
            fn PlaySoundW(sound: *const u8, module: isize, flags: u32) -> i32;
        }
        // SAFETY: with SND_MEMORY the pointer is a whole WAV file, and it lives forever.
        unsafe { PlaySoundW(wav.as_ptr(), 0, SND_ASYNC | SND_NODEFAULT | SND_MEMORY) };
    }
    #[cfg(not(windows))]
    let _ = wav;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_sound_at_a_time_and_a_problem_is_heard_over_a_finish() {
        use Tone::{Failed as A, Finish as F, Unsafe as U};
        let start = Instant::now();
        let mut last = None;
        let played: Vec<bool> = [(0, F), (1, F), (2, A), (3, A), (4, F), (7, F), (12, A), (13, F), (14, U), (15, A)]
            .map(|(s, tone)| due(&mut last, tone, start + Duration::from_secs(s)))
            .into();
        assert_eq!(played, [true, false, true, false, false, true, true, false, true, false]);
    }

    /// The loudest tenth of a second, in decibels below full scale.
    fn loudest(samples: &[i16]) -> f32 {
        samples
            .chunks(9600)
            .filter(|c| c.len() == 9600)
            .map(|c| (c.iter().map(|s| (f32::from(*s) / 32768.0).powi(2)).sum::<f32>() / c.len() as f32).sqrt())
            .fold(0.0f32, f32::max)
            .log10()
            * 20.0
    }

    #[test]
    fn every_sound_is_short_quieter_than_windows_and_ends_in_silence() {
        use Tone::*;
        for (i, tone) in [Finish, Queue, Phone, Failed, Limit, Unsafe].into_iter().enumerate() {
            assert_eq!(tone as usize, i, "FILES is in the order of Tone");
            let mut levels = Vec::new();
            for level in 0..3 {
                let w = buffer(tone, level);
                assert_eq!((&w[..4], &w[36..40]), (&b"RIFF"[..], &b"data"[..]));
                assert_eq!(u16::from_le_bytes([w[22], w[23]]), 2, "stereo");
                assert_eq!(u32::from_le_bytes(w[24..28].try_into().unwrap()), 48_000);
                assert_eq!(u32::from_le_bytes(w[40..44].try_into().unwrap()) as usize, w.len() - 44);
                let samples: Vec<i16> = w[44..].chunks(2).map(|b| i16::from_le_bytes([b[0], b[1]])).collect();
                assert!(samples.len() <= 48_000 * 2 * 2, "at most two seconds");
                assert!(samples.last().unwrap().unsigned_abs() < 10);
                levels.push(loudest(&samples));
            }
            // Windows' own notification measures -18.6.
            assert!(levels[0] < levels[1] && levels[1] < levels[2] && levels[2] < -20.0, "{levels:?}");
        }
    }
}
