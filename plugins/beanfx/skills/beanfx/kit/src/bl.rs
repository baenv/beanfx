//! bl: what a blow throws, for the indexed canvas (`ix`). Each thing gives lists of puffs, streaks and chunks at an age
//! from 0 (the blow) to 1 (gone); the effect picks the tones and paints them. Closed form and `libm` only, as in `ix`.

use crate::ix::*;

/// A blast: a white core with spikes, fire flung up and out that turns to smoke, embers that fall. At `size` 1 it is
/// about 60 px wide. Nothing goes below `floor`.
#[derive(Clone, Copy, Debug)]
pub struct Blast {
    pub at: Pt,
    pub floor: f64,
    pub size: f64,
    pub seed: u64,
}

/// The speeds and lives below are those of a blast of 16 frames.
const BEATS: f64 = 16.0;

impl Blast {
    fn around(&self, x: f64, y: f64, low: f64) -> Pt {
        pt(self.at.x + self.size * x, (self.at.y + self.size * y).min(self.floor - low))
    }

    /// Spike `i` of nine: its direction and its length.
    fn spike(&self, i: u64, t: f64) -> (f64, f64, f64) {
        let (s, c) = sin_cos(TAU * (i as f64 + between(self.seed, i, 30, -0.3, 0.3)) / 9.0);
        (s, c, between(self.seed, i, 31, 19.0, 31.0) * (0.8 + 0.2 * t))
    }

    /// Where lump `i` is after `t` beats and how big it is thrown, `rise` px a beat of its own heat on top.
    fn lump(&self, i: u64, t: f64, rise: f64) -> (Pt, f64) {
        // Three sizes: a few big lumps, more of the middle, many small ones that fly farthest.
        let (r, speed) = match i {
            0..=3 => (8.5, 2.6),
            4..=8 => (6.0, 4.6),
            _ => (3.6, 6.6),
        };
        let (s, c) = sin_cos(PI * (0.5 + 1.15 * (chance(self.seed, i, 32) - 0.5)));
        let gone = (1.0 - exp(-0.3 * t)) / 0.3 * speed * between(self.seed, i, 33, 0.75, 1.15);
        (self.around(c * gone * 1.25, -s * gone * 0.85 - rise * t, 0.4 * r * self.size), r * self.size)
    }

    pub fn fire(&self, age: f64) -> Vec<Puff> {
        let t = BEATS * age;
        let mut out = vec![];
        if !(0.0..1.0).contains(&age) {
            return out;
        }
        let core = 1.0 - span(t, 0.0, 6.0);
        out.push(Puff { at: self.at, r: 17.0 * self.size * core.sqrt(), life: 0.3 + 1.6 * core * core });
        for i in 0..if t < 2.0 { 9 } else { 0 } {
            let (s, c, far) = self.spike(i, t);
            for j in 0..5 {
                let d = lerp(12.0, far - 4.0, j as f64 / 4.0);
                let r = self.size * (3.8 - 0.6 * j as f64) * (1.0 - 0.35 * t);
                out.push(Puff { at: self.around(c * d, s * d * 0.85, 1.0), r, life: 1.2 - 0.12 * j as f64 });
            }
        }
        for i in 0..17 {
            let u = t / between(self.seed, i, 34, 5.0, 8.5);
            if u < 1.0 {
                let (at, r) = self.lump(i, t, 0.35);
                let r = r * (0.75 + 0.35 * ease_out(span(t, 0.0, 2.0))) * (1.0 - 0.55 * u * u);
                out.push(Puff { at, r, life: 1.1 - 0.8 * u });
            }
        }
        out
    }

    /// The smoke the bigger lumps turn into, on the same paths. Draw it under the fire.
    pub fn smoke(&self, age: f64) -> Vec<Puff> {
        let t = BEATS * age;
        let lumps = 0..if t > 1.0 { 12 } else { 0 };
        lumps
            .filter_map(|i| {
                let u = span(t, 1.0, between(self.seed, i, 35, 10.5, 15.4));
                let (at, r) = self.lump(i, t, 0.55);
                (u < 1.0).then(|| Puff { at, r: r * lerp(0.75, 1.15, ease_out(u)), life: 1.0 - ease_in(u) * 0.95 })
            })
            .collect()
    }

    /// Rays in the spikes, then embers that fall and slide on the floor.
    pub fn streaks(&self, age: f64) -> Vec<Streak> {
        let t = BEATS * age;
        let mut out = vec![];
        if !(0.0..1.0).contains(&age) {
            return out;
        }
        for i in 0..if t < 2.0 { 9 } else { 0 } {
            let (s, c, far) = self.spike(i, t);
            let end = |d: f64| self.around(c * d, s * d * 0.85, 0.0);
            out.push(Streak { tail: end(13.0 + 11.0 * span(t, 0.0, 2.0)), head: end(far), heat: 1.0 });
        }
        for i in 0..16 {
            let life = between(self.seed, i, 50, 6.0, 15.9);
            if t >= life {
                continue;
            }
            let (s, c) = sin_cos(PI * between(self.seed, i, 51, 0.06, 0.94));
            let v = between(self.seed, i, 52, 4.0, 8.0);
            let at = |t: f64| {
                let d = (1.0 - exp(-0.16 * t)) / 0.16 * v;
                self.around(0.8 * c * d, -0.8 * s * d + 0.2 * t * t, 0.0)
            };
            out.push(Streak { tail: at((t - 0.7).max(0.0)), head: at(t), heat: 1.05 - 0.85 * t / life });
        }
        out
    }
}

/// Dust rolling out along the floor from `at`, at most `reach` px far, in puffs of up to `r` px. `flat` is how deep the
/// floor looks: 0 from the side, about 0.45 from above at a tilt, where the dust makes a ring.
#[derive(Clone, Copy, Debug)]
pub struct Dust {
    pub at: Pt,
    pub flat: f64,
    pub reach: f64,
    pub r: f64,
    pub n: u64,
    pub seed: u64,
}

impl Dust {
    pub fn puffs(&self, age: f64) -> Vec<Puff> {
        (0..self.n)
            .filter_map(|i| {
                let u = span(age, 0.03, between(self.seed, i, 40, 0.38, 0.99));
                let (s, c) = sin_cos(TAU * (i as f64 + chance(self.seed, i, 43)) / self.n as f64);
                let gone = self.reach * between(self.seed, i, 41, 0.45, 1.0) * lerp(0.15, 1.0, ease_out(span(age, 0.0, 0.6)));
                let r = self.r * between(self.seed, i, 42, 0.5, 1.0);
                let at = pt(self.at.x + c * gone, self.at.y + self.flat * s * gone - 0.6 * r - 0.5 * self.r * u);
                (u > 0.0 && u < 1.0).then_some(Puff { at, r, life: 1.0 - 0.9 * u })
            })
            .collect()
    }
}

/// Stones thrown from `at` on the floor: they tumble up to `up` px high, land up to `reach` px away, bounce, rest and
/// crumble at the end. `r` is the biggest stone, `flat` as in `Dust`.
#[derive(Clone, Copy, Debug)]
pub struct Debris {
    pub at: Pt,
    pub flat: f64,
    pub reach: f64,
    pub up: f64,
    pub r: f64,
    pub n: u64,
    pub seed: u64,
}

impl Debris {
    /// The stones, the far ones first.
    pub fn chunks(&self, age: f64) -> Vec<Chunk> {
        let mut out: Vec<(f64, Chunk)> = (0..if (0.0..1.0).contains(&age) { self.n } else { 0 })
            .map(|i| {
                let pick = |k: u64, lo: f64, hi: f64| between(self.seed, i, k, lo, hi);
                let high = pick(60, 0.3, 1.0);
                // The higher a stone goes the longer it flies.
                let (rise, gone) = hop(age / (0.5 * high.sqrt()));
                let (s, c) = sin_cos(TAU * (i as f64 + chance(self.seed, i, 61)) / self.n as f64);
                let far = self.reach * pick(62, 0.45, 1.0) * gone;
                let floor = self.at.y + self.flat * s * far;
                // A cubed chance: many small stones, few big ones.
                let size = self.r * lerp(0.35, 1.0, ease_in(chance(self.seed, i, 63)));
                let r = size * (1.0 - span(age, pick(64, 0.7, 0.85), 1.0));
                let at = pt(self.at.x + c * far, floor - 0.6 * r - self.up * high * rise);
                (floor, Chunk { at, r, turn: pick(65, 0.0, TAU) + pick(66, -9.0, 9.0) * gone, seed: self.seed ^ i })
            })
            .collect();
        out.sort_by(|a, b| a.0.total_cmp(&b.0));
        out.into_iter().map(|(_, c)| c).collect()
    }
}

/// A throw that bounces twice and rests; `u` 1 is the first landing. The height as a share of the first top, and the
/// way over the floor as a share of the whole.
pub fn hop(u: f64) -> (f64, f64) {
    // How long each leg lasts and how fast it slides, as shares of the first.
    const LEGS: [(f64, f64); 3] = [(1.0, 1.0), (0.45, 0.7), (0.2, 0.5)];
    const WHOLE: f64 = 1.0 + 0.45 * 0.7 + 0.2 * 0.5;
    let (mut left, mut gone) = (u.max(0.0), 0.0);
    for (time, speed) in LEGS {
        if left < time {
            let k = left / time;
            return (time * time * 4.0 * k * (1.0 - k), (gone + left * speed) / WHOLE);
        }
        left -= time;
        gone += time * speed;
    }
    (0.0, 1.0)
}
