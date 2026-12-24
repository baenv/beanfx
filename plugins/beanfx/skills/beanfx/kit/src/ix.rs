//! An indexed canvas. A pixel holds the number of a colour, never a colour, and light is kept apart until `resolve`
//! turns both into RGBA. Light does not tint: it moves a pixel up its ramp, so a lit frame uses the same few colours
//! as a dark one. The buffers belong to the caller and drawing allocates nothing.
//!
//! The curves and the randomness are pure functions, so any moment can be drawn without the ones before it. Sines come
//! from `libm`, which gives the same bits on every machine and in wasm.

pub use std::f64::consts::{PI, TAU};

/// The number of an empty pixel.
pub const NONE: u8 = 0;
/// Pixels this close to the edge stay empty, so an outline or a bilinear sampler never touches the next cell.
pub const MARGIN: i64 = 2;
/// Most tones a ramp may hold, `NONE` included.
pub const TONES: usize = 16;
/// How many steps light can lift a pixel, darkness included.
pub const STEPS: usize = 4;

/// Ordered dither, 4 by 4, as thresholds in 0..1.
const BAYER: [f64; 16] = [
    0.03125, 0.53125, 0.15625, 0.65625, 0.78125, 0.28125, 0.90625, 0.40625, 0.21875, 0.71875, 0.09375, 0.59375, 0.96875,
    0.46875, 0.84375, 0.34375,
];

fn threshold(x: i64, y: i64) -> f64 {
    BAYER[((y & 3) * 4 + (x & 3)) as usize]
}

pub fn unit(x: f64) -> f64 {
    x.clamp(0.0, 1.0)
}

pub fn lerp(a: f64, b: f64, u: f64) -> f64 {
    a + (b - a) * u
}

/// Where `t` stands between `from` and `to`, held at 0 and 1 outside.
pub fn span(t: f64, from: f64, to: f64) -> f64 {
    if to <= from {
        return if t >= to { 1.0 } else { 0.0 };
    }
    unit((t - from) / (to - from))
}

pub fn ease_in(x: f64) -> f64 {
    x * x * x
}

pub fn ease_out(x: f64) -> f64 {
    let y = 1.0 - x;
    1.0 - y * y * y
}

pub fn ease_both(x: f64) -> f64 {
    x * x * (3.0 - 2.0 * x)
}

/// Runs past the end by about a tenth, then settles on it.
pub fn overshoot(x: f64) -> f64 {
    let y = x - 1.0;
    1.0 + 2.7 * y * y * y + 1.7 * y * y
}

/// Up from 0, a flat top, and back to 0. `rise` and `fall` are shares of the whole.
pub fn swell(x: f64, rise: f64, fall: f64) -> f64 {
    if x <= 0.0 || x >= 1.0 {
        return 0.0;
    }
    ease_both(span(x, 0.0, rise).min(1.0 - span(x, 1.0 - fall, 1.0)))
}

/// A number in 0..1 that depends only on the seed and the two counters.
pub fn chance(seed: u64, a: u64, b: u64) -> f64 {
    let mut x = seed
        .wrapping_add(1)
        .wrapping_mul(0x9E37_79B9_7F4A_7C15)
        .wrapping_add(a.wrapping_mul(0xBF58_476D_1CE4_E5B9))
        .wrapping_add(b.wrapping_mul(0x94D0_49BB_1331_11EB));
    x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    x ^= x >> 31;
    (x >> 11) as f64 / 9007199254740992.0
}

/// A number between `lo` and `hi`, repeatable the same way as `chance`.
pub fn between(seed: u64, a: u64, b: u64, lo: f64, hi: f64) -> f64 {
    lo + (hi - lo) * chance(seed, a, b)
}

/// Smooth noise in 0..1, its lumps about one unit wide. It repeats every 8 units, so moving through 8 closes a loop.
pub fn noise(x: f64, y: f64, seed: u64) -> f64 {
    let (i, j) = (x.floor(), y.floor());
    let (u, v) = (ease_both(x - i), ease_both(y - j));
    let at = |a: i64, b: i64| chance(seed, ((i as i64 + a) & 7) as u64, ((j as i64 + b) & 7) as u64);
    lerp(lerp(at(0, 0), at(1, 0), u), lerp(at(0, 1), at(1, 1), u), v)
}

pub fn sin(x: f64) -> f64 {
    libm::sin(x)
}

pub fn cos(x: f64) -> f64 {
    libm::cos(x)
}

/// The sine and the cosine of one angle.
pub fn sin_cos(x: f64) -> (f64, f64) {
    libm::sincos(x)
}

pub fn exp(x: f64) -> f64 {
    libm::exp(x)
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pt {
    pub x: f64,
    pub y: f64,
}

pub const fn pt(x: f64, y: f64) -> Pt {
    Pt { x, y }
}

/// Which way `b` lies from `a`, in radians.
pub fn toward(a: Pt, b: Pt) -> f64 {
    libm::atan2(b.y - a.y, b.x - a.x)
}

/// A bend with three control points; `at` is where on it, 0 to 1.
#[derive(Clone, Copy)]
pub struct Bend {
    pub a: Pt,
    pub b: Pt,
    pub c: Pt,
}

impl Bend {
    pub fn at(&self, u: f64) -> Pt {
        let v = 1.0 - u;
        pt(
            v * v * self.a.x + 2.0 * v * u * self.b.x + u * u * self.c.x,
            v * v * self.a.y + 2.0 * v * u * self.b.y + u * u * self.c.y,
        )
    }

    /// Which way the bend runs at `u`, in radians.
    pub fn heading(&self, u: f64) -> f64 {
        let v = 1.0 - u;
        let dx = 2.0 * v * (self.b.x - self.a.x) + 2.0 * u * (self.c.x - self.b.x);
        let dy = 2.0 * v * (self.b.y - self.a.y) + 2.0 * u * (self.c.y - self.b.y);
        libm::atan2(dy, dx)
    }

    /// Length by twelve straight pieces, close enough to space leaves evenly.
    pub fn reach(&self) -> f64 {
        let (mut sum, mut p) = (0.0, self.a);
        for i in 1..=12 {
            let q = self.at(i as f64 / 12.0);
            sum += libm::hypot(q.x - p.x, q.y - p.y);
            p = q;
        }
        sum
    }
}

/// How a leaf is cut: `lit` on its upper side, `shade` under the midrib, `rim` around it (`NONE` for no rim).
#[derive(Clone, Copy)]
pub struct Leaf {
    pub lit: u8,
    pub shade: u8,
    pub rim: u8,
}

/// One lump of a fire or of smoke. Lumps that overlap are drawn as one mass. `life` runs down to 0: from white hot to out
/// for fire, from whole to eaten away for smoke.
#[derive(Clone, Copy, Debug)]
pub struct Puff {
    pub at: Pt,
    pub r: f64,
    pub life: f64,
}

/// A streak of hot matter from its tail to its head. `heat` runs from 0 to a white 1.
#[derive(Clone, Copy, Debug)]
pub struct Streak {
    pub tail: Pt,
    pub head: Pt,
    pub heat: f64,
}

/// A stone of about `r` px turned to `turn`; `seed` cuts its shape.
#[derive(Clone, Copy, Debug)]
pub struct Chunk {
    pub at: Pt,
    pub r: f64,
    pub turn: f64,
    pub seed: u64,
}

/// What a mass of puffs is made of: ragged lumps `lump` px wide and high that have travelled `drift` px. `rough` is how
/// deep they cut, 0 for clean discs.
#[derive(Clone, Copy, Debug)]
pub struct Fume {
    pub lump: Pt,
    pub drift: Pt,
    pub rough: f64,
    pub seed: u64,
}

impl Fume {
    /// The lumps at a point, -0.5 to 0.5, with finer ones on top.
    fn grain(&self, x: f64, y: f64) -> f64 {
        let (u, v) = ((x - self.drift.x) / self.lump.x, (y - self.drift.y) / self.lump.y);
        0.65 * noise(u, v, self.seed) + 0.35 * noise(2.0 * u, 2.0 * v, self.seed.wrapping_add(1)) - 0.5
    }

    /// How hot a fire of these puffs is at a point: 0 outside, 1 and more in a white core. The hottest puff leads and
    /// the next one adds a quarter, so a fire has one core however many puffs it is made of.
    pub fn heat(&self, puffs: &[Puff], x: f64, y: f64) -> f64 {
        let (mut top, mut next) = (0.0f64, 0.0f64);
        for p in puffs {
            let (dx, dy) = (x - p.at.x, y - p.at.y);
            let k = 1.0 - (dx * dx + dy * dy) / (p.r * p.r);
            if k > 0.0 {
                let h = p.life * k;
                next = next.max(h.min(top));
                top = top.max(h);
            }
        }
        if top <= 0.0 {
            return 0.0;
        }
        (top + 0.25 * next + self.rough * self.grain(x, y)).max(0.0)
    }

    /// How bright smoke of these puffs is at a point, 0 to 1 and lit from the upper left; None where there is none.
    pub fn shade(&self, puffs: &[Puff], x: f64, y: f64) -> Option<f64> {
        let grain = self.grain(x, y);
        let (mut front, mut lit) = (0.0, None);
        for p in puffs {
            let r = p.r * (1.0 + self.rough * grain);
            let (dx, dy) = (x - p.at.x, y - p.at.y);
            let deep = r * r - dx * dx - dy * dy;
            // Holes open from the rim inward, where the grain is thin.
            if deep > front && deep / (r * r) + grain + 0.5 > 2.0 * (1.0 - p.life) {
                front = deep;
                lit = Some(unit(0.5 - 0.22 * dx / r - 0.42 * dy / r + 0.3 * grain));
            }
        }
        lit
    }
}

/// A cell being drawn, in world px; its top left is (ox, oy). `keep` below 1 thins every following stroke through the
/// dither, which is how shapes fade without a translucent pixel. `lost` counts the pixels cut off in the margin.
pub struct Canvas<'a> {
    pub w: i64,
    pub h: i64,
    pub ox: i64,
    pub oy: i64,
    pub tone: &'a mut [u8],
    pub light: &'a mut [f32],
    pub keep: f64,
    pub lost: u32,
}

impl<'a> Canvas<'a> {
    /// An empty cell over the caller's buffers, each `w * h` long.
    pub fn new(w: i64, h: i64, tone: &'a mut [u8], light: &'a mut [f32]) -> Canvas<'a> {
        Canvas::at(w, h, 0, 0, tone, light)
    }

    /// An empty window of the world whose top left is (ox, oy).
    pub fn at(w: i64, h: i64, ox: i64, oy: i64, tone: &'a mut [u8], light: &'a mut [f32]) -> Canvas<'a> {
        tone.fill(NONE);
        light.fill(0.0);
        Canvas { w, h, ox, oy, tone, light, keep: 1.0, lost: 0 }
    }

    #[inline]
    pub fn put(&mut self, x: i64, y: i64, tone: u8) {
        let (i, j) = (x - self.ox, y - self.oy);
        if i < MARGIN || j < MARGIN || i >= self.w - MARGIN || j >= self.h - MARGIN {
            self.lost += (i >= 0 && j >= 0 && i < self.w && j < self.h) as u32;
            return;
        }
        if self.keep < 1.0 && threshold(x, y) >= self.keep {
            return;
        }
        self.tone[(j * self.w + i) as usize] = tone;
    }

    pub fn get(&self, x: i64, y: i64) -> u8 {
        let (x, y) = (x - self.ox, y - self.oy);
        if x < 0 || y < 0 || x >= self.w || y >= self.h {
            return NONE;
        }
        self.tone[(y * self.w + x) as usize]
    }

    /// A one pixel line without doubled corners.
    pub fn line(&mut self, a: Pt, b: Pt, tone: u8) {
        let (dx, dy) = (b.x - a.x, b.y - a.y);
        let n = dx.abs().max(dy.abs()).ceil().max(1.0);
        for i in 0..=n as i64 {
            let u = i as f64 / n;
            self.put((a.x + dx * u).round() as i64, (a.y + dy * u).round() as i64, tone);
        }
    }

    /// A filled disc. Below a radius of 0.75 it is one pixel, so thin strokes stay unbroken.
    pub fn dot(&mut self, c: Pt, r: f64, tone: u8) {
        if r < 0.75 {
            self.put(c.x.round() as i64, c.y.round() as i64, tone);
            return;
        }
        for y in (c.y - r).floor() as i64..=(c.y + r).ceil() as i64 {
            for x in (c.x - r).floor() as i64..=(c.x + r).ceil() as i64 {
                let (dx, dy) = (x as f64 - c.x, y as f64 - c.y);
                if dx * dx + dy * dy <= r * r {
                    self.put(x, y, tone);
                }
            }
        }
    }

    /// A pointed leaf from its stalk `p`, `len` long and `wide` across at its belly, turned to `angle`.
    pub fn leaf(&mut self, p: Pt, angle: f64, len: f64, wide: f64, l: Leaf) {
        if len < 1.0 {
            return;
        }
        let (s, c) = libm::sincos(angle);
        let grow = if l.rim == NONE { 0.0 } else { 1.0 };
        let half = (wide * 0.5).max(0.5);
        let tip = pt(p.x + c * len, p.y + s * len);
        let pad = half + grow + 1.0;
        let (x0, x1) = ((p.x.min(tip.x) - pad).floor() as i64, (p.x.max(tip.x) + pad).ceil() as i64);
        let (y0, y1) = ((p.y.min(tip.y) - pad).floor() as i64, (p.y.max(tip.y) + pad).ceil() as i64);
        // The side of the midrib that faces up is the lit one, whichever way the leaf points.
        let up = if c >= 0.0 { 1.0 } else { -1.0 };
        for y in y0..=y1 {
            for x in x0..=x1 {
                let (dx, dy) = (x as f64 - p.x, y as f64 - p.y);
                let along = (dx * c + dy * s) / len;
                let across = dy * c - dx * s;
                if along < -grow / len || along > 1.0 + grow / len {
                    continue;
                }
                let u = unit(along);
                // Widest at two fifths, pointed at the tip.
                let belly = half * u.sqrt() * (1.0 - u) * 2.6;
                let off = across.abs();
                if off <= belly.max(0.5) && (0.0..=1.0).contains(&along) {
                    self.put(x, y, if across * up <= 0.0 { l.lit } else { l.shade });
                } else if l.rim != NONE && off <= belly + grow {
                    let under = self.get(x, y);
                    if under != l.lit && under != l.shade {
                        self.put(x, y, l.rim);
                    }
                }
            }
        }
    }

    /// A streak in the tone of its heat, `tones` from cool to hot, its tail one tone cooler.
    pub fn streak(&mut self, s: &Streak, tones: &[u8]) {
        let i = ((s.heat * tones.len() as f64) as usize).min(tones.len() - 1);
        self.line(s.tail, s.head, tones[i.saturating_sub(1)]);
        self.line(pt(lerp(s.tail.x, s.head.x, 0.5), lerp(s.tail.y, s.head.y, 0.5)), s.head, tones[i]);
    }

    /// A stone with five flat faces, each in the tone of the way it looks: dark, middle, or lit from the upper left.
    pub fn chunk(&mut self, c: &Chunk, tones: [u8; 3]) {
        if c.r <= 0.0 {
            return;
        }
        if c.r < 0.75 {
            return self.dot(c.at, c.r, tones[1]);
        }
        let faces: [(f64, f64, u8); 5] = std::array::from_fn(|k| {
            let (s, co) = sin_cos(c.turn + TAU * (k as f64 + 0.5 * chance(c.seed, k as u64, 70)) / 5.0);
            let up = -0.55 * co - 0.83 * s;
            let far = c.r * between(c.seed, k as u64, 71, 0.65, 1.0);
            (co / far, s / far, tones[if up > 0.35 { 2 } else { (up > -0.35) as usize }])
        });
        let pad = 1.6 * c.r;
        for y in (c.at.y - pad).floor() as i64..=(c.at.y + pad).ceil() as i64 {
            for x in (c.at.x - pad).floor() as i64..=(c.at.x + pad).ceil() as i64 {
                let (dx, dy) = (x as f64 - c.at.x, y as f64 - c.at.y);
                let (mut out, mut tone) = (f64::MIN, tones[1]);
                for (nx, ny, t) in faces {
                    if dx * nx + dy * ny > out {
                        (out, tone) = (dx * nx + dy * ny, t);
                    }
                }
                if out <= 1.0 {
                    self.put(x, y, tone);
                }
            }
        }
    }

    /// Fire: the heat of the puffs in flat bands, one for each of `tones`, the coolest first.
    pub fn fire(&mut self, puffs: &[Puff], fume: &Fume, tones: &[u8]) {
        self.mass(puffs, fume, |x, y| {
            let band = (fume.heat(puffs, x, y) - 0.12) / 0.88 * tones.len() as f64;
            if band > 0.0 { tones[(band as usize).min(tones.len() - 1)] } else { NONE }
        });
    }

    /// Smoke: round billows in flat tones, the darkest of `tones` first. It thins by opening holes, never by dither.
    pub fn smoke(&mut self, puffs: &[Puff], fume: &Fume, tones: &[u8]) {
        self.mass(puffs, fume, |x, y| match fume.shade(puffs, x, y) {
            Some(lit) => tones[((lit * tones.len() as f64) as usize).min(tones.len() - 1)],
            None => NONE,
        });
    }

    /// Asks `tone` for every pixel the puffs may reach.
    fn mass(&mut self, puffs: &[Puff], fume: &Fume, tone: impl Fn(f64, f64) -> u8) {
        let pad = 1.0 + 0.5 * fume.rough;
        let (mut x0, mut y0, mut x1, mut y1) = (i64::MAX, i64::MAX, i64::MIN, i64::MIN);
        for p in puffs.iter().filter(|p| p.r > 0.0 && p.life > 0.0) {
            let r = p.r * pad;
            (x0, x1) = (x0.min((p.at.x - r).floor() as i64), x1.max((p.at.x + r).ceil() as i64));
            (y0, y1) = (y0.min((p.at.y - r).floor() as i64), y1.max((p.at.y + r).ceil() as i64));
        }
        for y in y0.max(self.oy)..=y1.min(self.oy + self.h - 1) {
            for x in x0.max(self.ox)..=x1.min(self.ox + self.w - 1) {
                let t = tone(x as f64, y as f64);
                if t != NONE {
                    self.put(x, y, t);
                }
            }
        }
    }

    /// Every empty pixel that touches a drawn one becomes `ink`. Pixels numbered `above` or higher are light itself and
    /// take no outline.
    pub fn outline(&mut self, ink: u8, above: u8) {
        let solid = |t: u8| t != NONE && t != ink && t < above;
        let (w, m) = (self.w as usize, MARGIN as usize);
        for y in m..self.h as usize - m {
            for i in y * w + m..(y + 1) * w - m {
                let t = &self.tone;
                if t[i] == NONE && (solid(t[i - 1]) || solid(t[i + 1]) || solid(t[i - w]) || solid(t[i + w])) {
                    self.tone[i] = ink;
                }
            }
        }
    }

    /// Adds a soft pool of light, `power` at its middle and nothing at its rim.
    pub fn shine(&mut self, c: Pt, rx: f64, ry: f64, power: f64) {
        if power <= 0.0 || rx < 1.0 || ry < 1.0 {
            return;
        }
        let c = pt(c.x - self.ox as f64, c.y - self.oy as f64);
        let x0 = ((c.x - rx).ceil() as i64).max(MARGIN);
        let x1 = ((c.x + rx).floor() as i64).min(self.w - MARGIN - 1);
        let y0 = ((c.y - ry).ceil() as i64).max(MARGIN);
        let y1 = ((c.y + ry).floor() as i64).min(self.h - MARGIN - 1);
        if x1 < x0 {
            return;
        }
        let step = 1.0 / rx as f32;
        let first = (x0 as f64 - c.x) as f32 * step;
        for y in y0..=y1 {
            let v = ((y as f64 - c.y) / ry) as f32;
            let at = (y * self.w + x0) as usize;
            shine_row(&mut self.light[at..at + (x1 - x0 + 1) as usize], first, step, 1.0 - v * v, power as f32);
        }
    }
}

/// One row of `shine`: `power * max(rest - u^2, 0)^2`. Four lanes written out, which the compiler turns into SIMD and
/// which give the same bits when it does not.
fn shine_row(light: &mut [f32], first: f32, step: f32, rest: f32, power: f32) {
    let mut u = [first, first + step, first + 2.0 * step, first + 3.0 * step];
    let hop = step * 4.0;
    let mut four = light.chunks_exact_mut(4);
    let mut done = 0;
    for l in &mut four {
        for n in 0..4 {
            let k = (rest - u[n] * u[n]).max(0.0);
            l[n] += power * (k * k);
            u[n] += hop;
        }
        done += 4;
    }
    for (n, l) in four.into_remainder().iter_mut().enumerate() {
        let v = first + step * (done + n) as f32;
        let k = (rest - v * v).max(0.0);
        *l += power * k * k;
    }
}

/// `0xRRGGBB` and an opacity as `0xAABBGGRR`, the byte order of RGBA on a little-endian machine.
pub const fn rgba(rgb: u32, alpha: u32) -> u32 {
    (alpha << 24) | ((rgb & 0xFF) << 16) | (rgb & 0xFF00) | ((rgb >> 16) & 0xFF)
}

/// Colours for every tone and for light on empty ground, with the tone each one lifts to under light.
#[derive(Clone, Copy)]
pub struct Ramp {
    pub color: [u32; TONES],
    pub halo: [u32; STEPS],
    pub lift: [u8; TONES],
}

/// How a frame is lit. `gain` scales the light, `grain` runs from clean bands (0) to full dither (1), and `burst` lifts
/// everything that many steps more, for the one frame a blow lands.
#[derive(Clone, Copy)]
pub struct Lamp {
    pub gain: f64,
    pub grain: f64,
    pub burst: usize,
}

/// How opaque the three colours of light on empty ground are.
const HALO: [u32; STEPS - 1] = [0x30, 0x58, 0x88];

impl Ramp {
    /// Solid colours `0xRRGGBB` for tones 1 and up, the light on empty ground from its rim to its middle, and the tone
    /// each tone becomes one step of light later. A tone that lifts to itself stays as it is under light.
    pub fn new(solid: &[u32], halo: [u32; STEPS - 1], lift: [u8; TONES]) -> Ramp {
        assert!(solid.len() < TONES, "a ramp holds at most 15 colours");
        assert!(lift.iter().all(|&t| (t as usize) < TONES), "a tone lifts to a tone of the ramp");
        let mut ramp = Ramp { color: [0; TONES], halo: [0; STEPS], lift };
        for (to, from) in ramp.color[1..].iter_mut().zip(solid) {
            *to = rgba(*from, 0xFF);
        }
        for ((to, from), alpha) in ramp.halo[1..].iter_mut().zip(halo).zip(HALO) {
            *to = rgba(from, alpha);
        }
        ramp
    }

    /// The ramp's colours as hexes, tones first and light last, for `Spec.ramp`.
    pub fn hexes(&self) -> Vec<String> {
        let all = self.color[1..].iter().chain(&self.halo[1..]);
        all.filter(|&&c| c != 0).map(|c| format!("#{:06x}", c.swap_bytes() >> 8)).collect()
    }

    /// Writes the canvas to `out` as RGBA. Every pixel written is one of the ramp's colours.
    pub fn resolve(&self, cv: &Canvas, lamp: Lamp, out: &mut [u32]) {
        // One table entry for each pair of light step and tone: resolve is then a lookup.
        let mut table = [0u32; STEPS * TONES];
        for step in 0..STEPS {
            table[step * TONES] = self.halo[step];
            for tone in 1..TONES {
                let lifted = (0..step + lamp.burst).fold(tone, |t, _| self.lift[t] as usize);
                table[step * TONES + tone] = self.color[lifted];
            }
        }
        let gain = lamp.gain as f32;
        let w = cv.w as usize;
        let rows = cv.tone.chunks_exact(w).zip(cv.light.chunks_exact(w)).zip(out.chunks_exact_mut(w));
        for (y, ((tone, light), out)) in rows.enumerate() {
            let jitter: [f32; 4] = std::array::from_fn(|x| (0.5 + (threshold(x as i64 + cv.ox, y as i64 + cv.oy) - 0.5) * lamp.grain) as f32);
            for (x, ((&tone, &l), out)) in tone.iter().zip(light).zip(out).enumerate() {
                let step = if l <= 0.0 { 0 } else { ((l * gain * 3.0 + jitter[x & 3]) as usize).min(STEPS - 1) };
                *out = table[step * TONES + (tone & 15) as usize];
            }
        }
    }
}
