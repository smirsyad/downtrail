//! The finish sound: three rising notes, like a station chime.

use std::sync::Mutex;
use std::time::{Duration, Instant};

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

/// Three notes (F4, A4, C5), made in SoundCraft: a mono 16-bit WAV file, built into the program.
const CHIME: &[u8] = include_bytes!("../assets/sounds/finish.wav");

/// Plays the finish sound without waiting for it.
pub fn play_finish() {
    let wav = CHIME;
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
        let w = super::CHIME;
        assert_eq!(&w[..4], b"RIFF");
        let (channels, rate) = (u16::from_le_bytes([w[22], w[23]]), u32::from_le_bytes(w[24..28].try_into().unwrap()));
        assert_eq!(&w[36..40], b"data");
        assert_eq!(u32::from_le_bytes(w[40..44].try_into().unwrap()) as usize, w.len() - 44);
        let samples: Vec<i16> = w[44..].chunks(2).map(|b| i16::from_le_bytes([b[0], b[1]])).collect();
        assert!(samples.len() <= rate as usize * channels as usize * 12 / 10, "about a second");
        assert!(samples.iter().all(|s| s.unsigned_abs() < i16::MAX as u16 / 5));
        assert!(samples.last().unwrap().unsigned_abs() < 10);
    }
}
