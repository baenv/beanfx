//! Starter on the indexed canvas: a bud that opens, bursts into leaves and sparks, and thins out. Few colours, light as
//! steps of the ramp, every setting a knob. Replace the drawing; keep the shape of the file.
//! Run: cargo run --release -q (out/, exit 1 on a failed check); `look 5 9`, `quick`; a knob by name: `leaves=12`.
use beanfx::dr::{Canvas, Effect, Layer, Spec};
use beanfx::ix::{self, *};
use beanfx::{ex, knobs};

const FPS: f64 = 20.0;
const FRAMES: usize = 18;
const HIT: usize = 5;
const MIDDLE: Pt = pt(36.0, 36.0);

// Tones by number, dark to bright. From SPARK up a tone is light itself and takes no outline.
const INK: u8 = 1;
const DEEP: u8 = 2;
const MID: u8 = 3;
const LIT: u8 = 4;
const CORE: u8 = 5;
const SPARK: u8 = 6;

knobs! {
    /// The settings: the command line, the JSON and the tests read this one list.
    Bloom {
        seed: u64 = 7, "Seed", "Look", 0..999 e-0, "", "[]";
        glow: f64 = 1.0, "Glow", "Look", 0..200 e-2, "x", "[]";
        leaves: u64 = 9, "Leaves", "Shape", 4..16 e-0, "", "[]";
        reach: f64 = 23.0, "Reach", "Shape", 14..25 e-0, "px", "[]";
    }
}

fn ramp() -> Ramp {
    // The tone each tone becomes under one step of light: ink stays, so a lit shape keeps its lines.
    let mut lift = [0; TONES];
    for (t, to) in [(INK, INK), (DEEP, MID), (MID, LIT), (LIT, CORE), (CORE, CORE), (SPARK, CORE)] {
        lift[t as usize] = to;
    }
    Ramp::new(&[0x3A1024, 0x8A2438, 0xE0582C, 0xFFB03C, 0xFFF6CC, 0xFFD87A], [0x8A2438, 0xE0582C, 0xFFB03C], lift)
}

impl Bloom {
    /// The moment `f` on an empty canvas, and how to light it.
    fn draw(&self, cv: &mut ix::Canvas, f: f64) -> Lamp {
        let after = f - HIT as f64;
        let mut lamp = Lamp { gain: self.glow, grain: 0.5, burst: 0 };
        if after < 0.0 {
            let u = ease_out(span(f, -1.0, HIT as f64 - 1.0));
            cv.dot(MIDDLE, 1.0 + 5.0 * u, MID);
            cv.dot(pt(MIDDLE.x - 1.0, MIDDLE.y - 1.0), 0.8 + 2.6 * u, LIT);
            cv.outline(INK, SPARK);
            cv.shine(MIDDLE, 14.0 * u, 14.0 * u, 0.7 * u);
            return lamp;
        }
        let fade = span(after, 4.0, (FRAMES - HIT - 1) as f64);
        cv.keep = 1.0 - 0.96 * ease_in(fade);
        for i in 0..self.leaves {
            let turn = TAU * (i as f64 + between(self.seed, i, 0, -0.25, 0.25)) / self.leaves as f64;
            let far = self.reach * ease_out(span(after, -1.0, 7.0)) * between(self.seed, i, 1, 0.7, 1.0);
            let len = far.min(10.0) * (1.0 - 0.7 * fade);
            let (s, c) = sin_cos(turn);
            let stalk = pt(MIDDLE.x + c * (far - len), MIDDLE.y + s * (far - len));
            cv.leaf(stalk, turn + 0.5 * fade, len, len * 0.42, Leaf { lit: LIT, shade: if i % 2 == 0 { MID } else { DEEP }, rim: NONE });
        }
        if after < 5.0 {
            cv.dot(MIDDLE, 6.0 * (1.0 - after / 5.0), CORE);
        }
        cv.outline(INK, SPARK);
        for i in 0..self.leaves * 2 {
            let (s, c) = sin_cos(TAU * chance(self.seed, i, 2));
            let life = between(self.seed, i, 3, 0.4, 1.0) * (FRAMES - HIT) as f64;
            let far = self.reach * 1.1 * ease_out(span(after, 0.0, life)) * between(self.seed, i, 4, 0.5, 1.0);
            if after < life {
                cv.put((MIDDLE.x + c * far).round() as i64, (MIDDLE.y + s * far).round() as i64, SPARK);
            }
        }
        let power = 1.0 - span(after, 0.0, 9.0);
        cv.shine(MIDDLE, 30.0, 30.0, 1.1 * power * power);
        lamp.burst = (after < 1.0) as usize;
        lamp
    }
}

impl Effect for Bloom {
    fn spec(&self) -> Spec {
        let mut sp = Spec::new(env!("CARGO_PKG_NAME"), 72, 72, FRAMES, FPS);
        sp.indexed = true;
        sp.seed = self.seed;
        sp.ramp = ramp().hexes();
        sp.trim = None;
        sp.states = vec![("open".into(), [0, HIT as i64 - 1]), ("burst".into(), [HIT as i64, FRAMES as i64 - 1])];
        sp.hits = vec![ex::hit(HIT as i64, FPS, Default::default())];
        sp
    }

    fn draw(&self, cv: &mut Canvas, f: usize, seed: u64, layer: Layer) -> Result<(), String> {
        if layer == Layer::Effect {
            let one = Bloom { seed, ..*self };
            cv.indexed(&ramp(), |cv| one.draw(cv, f as f64));
        }
        Ok(())
    }
}

#[cfg(not(test))]
fn main() -> std::process::ExitCode {
    beanfx::dr::main_knobs(Bloom::from_args(std::env::args().skip(1)), env!("CARGO_MANIFEST_DIR"))
}
