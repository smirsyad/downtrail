//! Settings → Network, "Slow down while other apps use the network": once a second, what this
//! PC receives (from its network adapters) less what Downtrail itself fetched. While others are
//! using the line, Downtrail holds itself to a share of the most the line has been seen to do.

use super::*;

/// Others must be busy this long to slow down, and quiet this long to let go.
const BUSY_SECS: u32 = 5;
const QUIET_SECS: u32 = 30;
/// Less than this from others is background chatter.
const MIN_OTHERS: f64 = 128.0 * 1024.0;
/// Downtrail's share of the line while others use it, and the least it is held to.
const SHARE: f64 = 0.3;
const MIN_CAP: u64 = 64 * 1024;
/// The adapters count headers too; Downtrail counts only the file's bytes.
const OVERHEAD: f64 = 1.08;

#[derive(Default)]
pub(crate) struct Polite {
    peak: f64,
    busy: u32,
    quiet: u32,
    slowed: bool,
    /// The adapters' byte count and Downtrail's own, at the last look.
    last: Option<(u64, u64, Instant)>,
}

impl Polite {
    /// One second's rates (bytes/s) in; the cap to apply out (0: none).
    fn step(&mut self, total: f64, own: f64) -> u64 {
        // The peak fades slowly, so a change of network is forgotten in the end.
        self.peak = (self.peak * 0.999).max(total);
        let others = (total - own * OVERHEAD).max(0.0);
        if others > MIN_OTHERS.max(self.peak / 20.0) {
            self.busy += 1;
            self.quiet = 0;
        } else {
            self.busy = 0;
            self.quiet += 1;
        }
        if self.busy >= BUSY_SECS {
            self.slowed = true;
        } else if self.quiet >= QUIET_SECS {
            self.slowed = false;
        }
        if self.slowed {
            ((self.peak * SHARE) as u64).max(MIN_CAP)
        } else {
            0
        }
    }
}

impl Engine {
    /// Downtrail is holding back because something else is using the network.
    pub fn slowed_for_others(&self) -> bool {
        self.0.polite_cap.load(Relaxed) > 0 && self.0.items.read().iter().any(|i| i.is_running())
    }
}

impl Inner {
    pub(super) fn tick_polite(&self) {
        let mut p = self.polite.lock();
        let counts = if self.settings.read().polite { crate::win32::net_received() } else { None };
        let cap = match counts {
            Some(total) => {
                let own = self.received_total.load(Relaxed);
                let now = Instant::now();
                match p.last.replace((total, own, now)) {
                    Some((t0, o0, at)) => {
                        let secs = now.duration_since(at).as_secs_f64().max(0.2);
                        p.step(total.saturating_sub(t0) as f64 / secs, own.saturating_sub(o0) as f64 / secs)
                    }
                    None => 0,
                }
            }
            // Off (or the adapters can't be read): nothing is held, and nothing remembered.
            None => {
                *p = Polite::default();
                0
            }
        };
        drop(p);
        if self.polite_cap.swap(cap, Relaxed) != cap {
            self.apply_global_rate();
            self.repaint();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn downtrail_slows_only_while_others_use_the_line_for_a_while() {
        const MB: f64 = 1024.0 * 1024.0;
        let mut p = Polite::default();
        // Alone on the line at 10 MB/s: never slowed.
        for _ in 0..60 {
            assert_eq!(p.step(10.5 * MB, 10.0 * MB), 0);
        }
        // Something else takes half: after five seconds, a share of the peak.
        for _ in 0..4 {
            assert_eq!(p.step(10.0 * MB, 5.0 * MB), 0);
        }
        let cap = p.step(10.0 * MB, 5.0 * MB);
        assert!(cap > (2.5 * MB) as u64 && cap < (3.5 * MB) as u64, "{cap}");
        // A short gap changes nothing; half a minute of quiet lets go.
        for _ in 0..29 {
            assert!(p.step(3.0 * MB, 3.0 * MB) > 0);
        }
        assert_eq!(p.step(3.0 * MB, 3.0 * MB), 0);
    }
}

#[cfg(test)]
mod adapter_tests {
    /// Run by hand: what the adapters say, to compare with Get-NetAdapterStatistics.
    #[test]
    #[ignore]
    fn print_the_adapters_byte_count() {
        println!("received {:?}", crate::win32::net_received());
    }
}
