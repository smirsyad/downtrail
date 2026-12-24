//! The finish sound: two soft notes, made here, so there's no file to ship.

use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

const RATE: u32 = 44_100;
/// Downloads finishing one after another get one chime, not a row of them.
const QUIET: Duration = Duration::from_secs(5);

/// Whether a chime is due at `now`; if so, it counts as played.
fn due(last: &mut Option<Instant>, now: Instant) -> bool {
    let due = last.is_none_or(|t| now.duration_since(t) >= QUIET);
    if due {
        *last = Some(now);
    }
    due
}

/// The chime for a finished download: at most one every few seconds.
pub fn chime_for_event() {
    static LAST: Mutex<Option<Instant>> = Mutex::new(None);
    if LAST.lock().is_ok_and(|mut last| due(&mut last, Instant::now())) {
        play_finish();
    }
}

/// The two notes (A5 then D6) as a 16-bit mono WAV file.
fn chime() -> Vec<u8> {
    let mut samples: Vec<i16> = Vec::new();
    for (hz, seconds) in [(880.0_f32, 0.09_f32), (1174.66, 0.22)] {
        let n = (RATE as f32 * seconds) as usize;
        for i in 0..n {
            let t = i as f32 / RATE as f32;
            // A 6 ms rise, then a decay that reaches silence at the end: no clicks.
            let envelope = (t / 0.006).min(1.0) * (1.0 - i as f32 / n as f32).powi(2);
            samples.push(((std::f32::consts::TAU * hz * t).sin() * envelope * 0.16 * i16::MAX as f32) as i16);
        }
    }
    let data = samples.len() as u32 * 2;
    let mut wav = Vec::with_capacity(44 + data as usize);
    wav.extend_from_slice(b"RIFF");
    wav.extend_from_slice(&(36 + data).to_le_bytes());
    wav.extend_from_slice(b"WAVEfmt ");
    wav.extend_from_slice(&16u32.to_le_bytes());
    wav.extend_from_slice(&1u16.to_le_bytes()); // PCM
    wav.extend_from_slice(&1u16.to_le_bytes()); // mono
    wav.extend_from_slice(&RATE.to_le_bytes());
    wav.extend_from_slice(&(RATE * 2).to_le_bytes());
    wav.extend_from_slice(&2u16.to_le_bytes());
    wav.extend_from_slice(&16u16.to_le_bytes());
    wav.extend_from_slice(b"data");
    wav.extend_from_slice(&data.to_le_bytes());
    for s in samples {
        wav.extend_from_slice(&s.to_le_bytes());
    }
    wav
}

/// Plays the finish sound without waiting for it.
pub fn play_finish() {
    // Kept for the program's life: Windows reads it while it plays.
    static WAV: OnceLock<Vec<u8>> = OnceLock::new();
    let wav = WAV.get_or_init(chime);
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
    #[test]
    fn finishes_close_together_chime_once() {
        let start = std::time::Instant::now();
        let at = |s| start + std::time::Duration::from_secs(s);
        let mut last = None;
        let played: Vec<bool> = [0, 1, 4, 5, 9, 11].map(|s| super::due(&mut last, at(s))).into();
        assert_eq!(played, [true, false, false, true, false, true]);
    }

    #[test]
    fn the_chime_is_a_short_quiet_wav_that_ends_in_silence() {
        let w = super::chime();
        assert_eq!(&w[..4], b"RIFF");
        assert_eq!(u32::from_le_bytes(w[40..44].try_into().unwrap()) as usize, w.len() - 44);
        let samples: Vec<i16> = w[44..].chunks(2).map(|b| i16::from_le_bytes([b[0], b[1]])).collect();
        assert!(samples.len() < super::RATE as usize / 2, "under half a second");
        assert!(samples.iter().all(|s| s.unsigned_abs() < i16::MAX as u16 / 5));
        assert!(samples.last().unwrap().unsigned_abs() < 10);
    }
}
