//! Scrolling in steps: the list comes to rest with a row or a heading flush at its top, or at its
//! very end, where the last row sits against the foot. A wheel notch moves one item; other ways of
//! scrolling (scrollbar, touchpad, keyboard) move freely and then settle. Steps glide on a
//! critically damped spring: they ease in and out, and quick notches run into one movement.

/// How long the list has to hold still before it settles (seconds).
const SETTLE_AFTER: f64 = 0.15;
/// How stiff the spring is: a single step takes about a quarter of a second.
const SPRING: f32 = 24.0;

#[derive(Default)]
pub struct Detent {
    /// Where the list last came to rest, to tell which way it has moved since.
    rest: f32,
    /// Where it is on its way to, and how fast it is moving there.
    goal: Option<f32>,
    speed: f32,
    last: f32,
    moved_at: f64,
    /// Part notches from wheels that report less than a whole one.
    carry: f32,
}

/// The first edge at or below `at`, else the last one. `edges` ascend.
fn at_or_after(edges: &[f32], at: f32) -> f32 {
    let i = edges.partition_point(|e| *e < at - 0.5);
    edges.get(i).or(edges.last()).copied().unwrap_or(0.0)
}

fn at_or_before(edges: &[f32], at: f32) -> f32 {
    let i = edges.partition_point(|e| *e <= at + 0.5);
    edges[..i].last().copied().unwrap_or(0.0)
}

/// `steps` edges on from `at` (back, if negative), no further than `max`.
fn step(edges: &[f32], at: f32, steps: i32, max: f32) -> f32 {
    let i = if steps > 0 {
        edges.partition_point(|e| *e <= at + 0.5) as i64 + i64::from(steps) - 1
    } else {
        edges.partition_point(|e| *e < at - 0.5) as i64 + i64::from(steps)
    };
    let i = i.clamp(0, edges.len().saturating_sub(1) as i64) as usize;
    edges.get(i).copied().unwrap_or(0.0).min(max)
}

impl Detent {
    /// `at` is the scroll position now, `max` the furthest it goes (rarely an edge), `notches`
    /// this frame's wheel movement (down is positive), `held` whether something else is moving
    /// the list. Returns the position to set, when there is one.
    pub fn update(&mut self, edges: &[f32], at: f32, max: f32, notches: f32, held: bool, now: f64, dt: f32) -> Option<f32> {
        if (at - self.last).abs() > 0.5 {
            self.moved_at = now;
        }
        self.last = at;
        if held || edges.is_empty() {
            self.goal = None;
            self.speed = 0.0;
            return None;
        }
        self.carry += notches;
        let steps = self.carry.trunc();
        self.carry -= steps;
        if steps != 0.0 {
            // Notches add up while the list is still on its way.
            self.goal = Some(step(edges, self.goal.unwrap_or(at), steps as i32, max));
        } else if self.goal.is_none() {
            let below = at_or_after(edges, at).min(max);
            let above = at_or_before(edges, at);
            if (at - below).abs() <= 0.5 || (at - above).abs() <= 0.5 {
                self.rest = at;
            } else if now - self.moved_at >= SETTLE_AFTER {
                // On in the direction it was going: a row scrolled to from the keyboard stays in.
                self.goal = Some(if at >= self.rest { below } else { above });
            }
        }
        let goal = self.goal?;
        // The spring's exact solution over `dt`, so a slow frame can't make it overshoot. The
        // first frame of a movement may report a long wait; don't jump for it.
        let dt = dt.min(1.0 / 30.0);
        let off = at - goal;
        let pull = (self.speed + SPRING * off) * dt;
        let decay = (-SPRING * dt).exp();
        self.speed = (self.speed - SPRING * pull) * decay;
        let mut next = goal + (off + pull) * decay;
        // Arrived, or carried just past by the speed it had: rest on the edge itself.
        let passed = (next - goal) * off < 0.0;
        if passed || ((goal - next).abs() < 0.5 && self.speed.abs() < 20.0) || !super::anim::enabled() {
            next = goal;
            self.goal = None;
            self.speed = 0.0;
            self.rest = goal;
        }
        // Our own movement isn't someone else scrolling.
        self.last = next;
        Some(next)
    }

    /// Still waiting to move: another frame is needed even if nothing else asks for one.
    pub fn pending(&self, at: f32, edges: &[f32]) -> bool {
        self.goal.is_some() || (!edges.is_empty() && (at - at_or_before(edges, at)).abs() > 0.5)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A heading, two rows, a heading, two rows.
    const EDGES: [f32; 6] = [0.0, 30.0, 82.0, 134.0, 164.0, 216.0];

    #[test]
    fn a_notch_is_one_item_and_stops_at_the_ends() {
        assert_eq!(step(&EDGES, 0.0, 1, 164.0), 30.0);
        assert_eq!(step(&EDGES, 30.0, 2, 164.0), 134.0);
        assert_eq!(step(&EDGES, 82.0, -1, 164.0), 30.0);
        assert_eq!(step(&EDGES, 0.0, -1, 164.0), 0.0);
        assert_eq!(step(&EDGES, 164.0, 1, 164.0), 164.0);
        // From between two items, the next one in that direction.
        assert_eq!(step(&EDGES, 50.0, 1, 164.0), 82.0);
        assert_eq!(step(&EDGES, 50.0, -1, 164.0), 30.0);
    }

    #[test]
    fn a_loose_position_settles_the_way_it_was_going() {
        let mut d = Detent::default();
        assert_eq!(d.update(&EDGES, 0.0, 164.0, 0.0, false, 0.0, 1.0), None);
        // Scrolled down by something else, then still: on to the next item down.
        assert_eq!(d.update(&EDGES, 40.0, 164.0, 0.0, false, 1.0, 1.0), None);
        assert_eq!(settle(&mut d, 40.0, 1.2), 82.0);
        // And back up: to the item above.
        d.update(&EDGES, 70.0, 164.0, 0.0, false, 3.0, 1.0);
        assert_eq!(settle(&mut d, 70.0, 3.2), 30.0);
    }

    /// Runs frames from `at` until the list stops moving.
    fn settle(d: &mut Detent, mut at: f32, from: f64) -> f32 {
        let dt = 1.0 / 60.0;
        for k in 0..120 {
            match d.update(&EDGES, at, 164.0, 0.0, false, from + k as f64 * dt as f64, dt) {
                Some(next) => at = next,
                None => break,
            }
        }
        at
    }

    #[test]
    fn a_step_eases_in_and_out_and_lands_on_the_edge() {
        let mut d = Detent::default();
        let dt = 1.0 / 60.0;
        let mut at = 0.0;
        let mut path = vec![];
        for k in 0..60 {
            let notches = if k == 0 { 1.0 } else { 0.0 };
            if let Some(next) = d.update(&EDGES, at, 164.0, notches, false, k as f64 * dt as f64, dt) {
                path.push(next - at);
                at = next;
            }
        }
        assert_eq!(at, 30.0);
        assert!(path.iter().all(|s| *s > 0.0), "it went back: {path:?}");
        // The fastest frame is neither the first nor the last.
        let peak = path.iter().enumerate().max_by(|a, b| a.1.total_cmp(b.1)).unwrap().0;
        assert!(peak > 0 && peak + 1 < path.len(), "{path:?}");
        assert!(path.len() as f32 * dt < 0.4, "{} frames", path.len());
    }

    #[test]
    fn nothing_moves_while_something_else_holds_the_list() {
        let mut d = Detent::default();
        assert_eq!(d.update(&EDGES, 40.0, 164.0, 1.0, true, 5.0, 1.0), None);
    }

    #[test]
    fn the_list_rests_at_its_end_between_edges() {
        let mut d = Detent::default();
        // 150 is past the edge at 134 and short of the one at 164: it stays put there.
        assert_eq!(d.update(&EDGES, 150.0, 150.0, 0.0, false, 0.0, 1.0), None);
        assert_eq!(d.update(&EDGES, 150.0, 150.0, 0.0, false, 5.0, 1.0), None);
        assert_eq!(step(&EDGES, 134.0, 1, 150.0), 150.0);
        assert_eq!(step(&EDGES, 150.0, -1, 150.0), 134.0);
    }
}
