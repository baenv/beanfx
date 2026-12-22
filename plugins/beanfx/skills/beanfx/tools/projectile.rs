//! One side-view shot. Positions are sockets (hand to hit point), in pixels, y down.
//! The same drawings and clock drive the joined preview and the three game sheets.
use beanfx::dr::{self, hex, Canvas, Effect, Layer, Part, Spec};
use beanfx::{ex, serde_json::json};
use std::f64::consts::TAU;

const FPS: f64 = 24.0;
const CAST: usize = 6;
const FLIGHT: usize = 10; // preview distance / speed * fps
const CYCLE: usize = 6; // travel art loops independently of range
const IMPACT: usize = 12;
const RANGE: usize = 80;
const HIT: usize = CAST + FLIGHT;
const PALETTE: [&str; 4] = ["#672048", "#f44524", "#ffb32e", "#fffaad"];

pub(crate) struct Shot;

fn paint(cv: &mut Canvas, stage: &str, f: usize, seed: u64, x: f64) {
    let y = 32.0;
    let [dark, rim, hot, core] = PALETTE.map(hex);
    let radius = match stage {
        "cast" => {
            let t = f as f64 / (CAST - 1) as f64;
            for i in 0..7 {
                let a = TAU * i as f64 / 7.0 + t;
                let d = 17.0 * (1.0 - t);
                cv.line(
                    [x + d * a.cos(), y + d * a.sin()],
                    [x + 0.75 * d * a.cos(), y + 0.75 * d * a.sin()],
                    hot,
                    1.0,
                );
            }
            if f == CAST - 1 {
                0.8
            } else {
                2.0 + 6.0 * t
            }
        }
        "travel" => {
            let t = TAU * f as f64 / CYCLE as f64;
            for i in -2..=2 {
                let dy = i as f64 * 2.0;
                let len = 23.0 - 2.0 * dy.abs() + 3.0 * (t + dy).sin();
                cv.thick([x - len, y + dy], [x, y + dy], 1.1, if i == 0 { hot } else { rim }, 1.0);
            }
            6.0 + t.cos()
        }
        "impact" => {
            let t = f as f64 / (IMPACT - 1) as f64;
            let d = 5.0 + 19.0 * dr::ease_out(t);
            for i in 0..14 {
                if t > 0.6 + dr::hash01(seed, i) * 0.4 {
                    continue;
                }
                let a = TAU * (i as f64 + 0.35 * dr::hash01(seed + 1, i)) / 14.0;
                let r = d * (0.65 + 0.35 * dr::hash01(seed + 2, i));
                let p = |s: f64| [x + s * a.cos(), y + s * a.sin()];
                cv.thick(p(r * t), p(r), 1.6 - t, if i % 2 == 0 { hot } else { rim }, 1.0);
                cv.glow(p(r)[0], p(r)[1], 3.0, 0.4 * (1.0 - t));
            }
            0.8 + 10.0 * (1.0 - t).powi(2)
        }
        _ => unreachable!(),
    };
    for (k, c) in [(1.0, dark), (0.9, rim), (0.72, hot), (0.48, core)] {
        cv.ellipse(x, y, radius * k, radius * k, c, 1.0);
    }
    cv.glow(x, y, radius * 1.6, 0.30);
}

impl Effect for Shot {
    fn spec(&self) -> Spec {
        let mut sp = Spec::new(env!("CARGO_PKG_NAME"), RANGE + 64, 64, HIT + IMPACT, FPS);
        sp.pivot = [32.0, 32.0];
        sp.light_ramp = PALETTE.map(String::from).to_vec();
        sp.trim = None;
        sp.states = vec![
            ("cast".into(), [0, CAST as i64 - 1]),
            ("travel".into(), [CAST as i64, HIT as i64 - 1]),
            ("impact".into(), [HIT as i64, sp.n as i64 - 1]),
        ];
        sp.poses = vec![
            ex::pose(0.0, "windup", ""),
            ex::pose(CAST as f64 / FPS, "release", "snap"),
        ];
        sp.hits = vec![ex::hit(
            HIT as i64,
            FPS,
            ex::Hit {
                weight: Some("blast".into()),
                ..Default::default()
            },
        )];
        sp.target = Some(json!({"x": RANGE, "react": "knockback"}));
        let part = |key, n, anchor| Part::new(key, n, 64, 64, [0.0, 0.0], sp.pivot, anchor);
        let mut travel = part("travel", CYCLE, "travel");
        travel.looped = true;
        travel.more = json!({"speed": RANGE as f64 * FPS / FLIGHT as f64});
        sp.parts = vec![part("cast", CAST, "caster"), travel, part("impact", IMPACT, "target")];
        sp
    }

    fn draw(&self, cv: &mut Canvas, f: usize, seed: u64, layer: Layer) -> Result<(), String> {
        if layer != Layer::Effect {
            return Ok(());
        }
        if f < CAST {
            paint(cv, "cast", f, seed, 32.0);
        } else if f < HIT {
            let t = (f - CAST) as f64 / FLIGHT as f64;
            paint(cv, "travel", (f - CAST) % CYCLE, seed, 32.0 + RANGE as f64 * t);
        } else {
            paint(cv, "impact", f - HIT, seed, 32.0 + RANGE as f64);
        }
        Ok(())
    }

    fn part(&self, cv: &mut Canvas, key: &str, f: usize, seed: u64) -> Result<(), String> {
        paint(cv, key, f, seed, 32.0);
        Ok(())
    }
}

#[cfg(not(test))]
fn main() -> std::process::ExitCode {
    dr::main(&Shot, env!("CARGO_MANIFEST_DIR"))
}
