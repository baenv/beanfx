//! The indexed canvas (`ix`), its settings (`knob`) and an indexed effect through the runner.

mod common;

use beanfx::bl::{hop, Blast, Debris, Dust};
use beanfx::dr::{self, Aura, Canvas, Effect, Layer, Part, Spec, Variant};
use beanfx::ix::{self, *};
use beanfx::ndarray::{s, Array3};
use beanfx::{ex, img, knobs, serde_json::Value};
use std::path::{Path, PathBuf};

const FPS: f64 = 12.0;
const DARK: u8 = 1;
const PALE: u8 = 2;
const WHITE: u8 = 3;
const FROST: [&str; 6] = ["#102040", "#4080c0", "#e0f8ff", "#102041", "#204060", "#305070"];

fn ramp() -> Ramp {
    let mut lift = [0; TONES];
    lift[1..4].copy_from_slice(&[PALE, WHITE, WHITE]);
    Ramp::new(&[0x401020, 0xE06030, 0xFFF0C0], [0x802030, 0xC04030, 0xF08040], lift)
}

const LAMP: Lamp = Lamp { gain: 1.0, grain: 0.5, burst: 0 };

knobs! {
    /// A disc over a halo; `at` moves it to the edge.
    Disc {
        seed: u64 = 7, "Seed", "Look", 0..99 e-0, "", "[]";
        at: f64 = 24.0, "Where", "Shape", 0..480 e-1, "px", "[]";
        size: f64 = 8.0, "Size", "Shape", 10..120 e-1, "px", "[]";
    }
}

/// What to break: nothing, or light on the runner's own canvas.
struct Fx(Disc, bool);

impl Effect for Fx {
    fn spec(&self) -> Spec {
        let mut sp = Spec::new("disc", 48, 48, 8, FPS);
        sp.indexed = true;
        sp.trim = None;
        sp.hits = vec![ex::hit(2, FPS, Default::default())];
        sp.ramp = ramp().hexes();
        sp.variants = vec![Variant::new("frost", &FROST, &["#000000", "#ffffff"])];
        sp.caster_foot = Some([24.0, 40.0]);
        sp.aura = Some(Aura { frames: 8, w: 48, h: 48, pivot: [24.0, 40.0] });
        sp.parts = vec![Part::new("cut", 8, 40, 40, [4.0, 4.0], [20.0, 20.0], "target")];
        sp
    }

    fn draw(&self, cv: &mut Canvas, f: usize, _seed: u64, layer: Layer) -> Result<(), String> {
        let k = self.0;
        let r = k.size * (1.0 - f as f64 / 8.0);
        match layer {
            // a ring of light and a bar behind, a disc with its own light in front: their pixels meet on one sheet
            Layer::Behind | Layer::AuraBack => cv.indexed(&ramp(), |cv| {
                cv.line(pt(24.0 - r, 26.0), pt(24.0 + r, 26.0), DARK);
                cv.shine(pt(24.0, 24.0), 14.0, 9.0, 0.7);
                LAMP
            }),
            Layer::Effect | Layer::AuraFront => {
                cv.indexed(&ramp(), |cv| {
                    cv.dot(pt(k.at, 24.0), r, PALE);
                    cv.shine(pt(24.0, 24.0), 9.0, 14.0, 0.9);
                    LAMP
                });
                if self.1 {
                    cv.glow(24.0, 24.0, 5.0, 0.5);
                }
            }
            Layer::Caster => cv.ellipse(24.0, 30.0, 4.0, 9.0, [0.3, 0.3, 0.4], 1.0),
        }
        Ok(())
    }
}

fn draft(tag: &str) -> PathBuf {
    let dir = common::tmpdir(tag);
    std::fs::create_dir_all(dir.join("src")).unwrap();
    std::fs::write(dir.join("src/main.rs"), "// a test draft\n").unwrap();
    dir
}

fn run(fx: &Fx, dir: &Path, args: &[&str]) -> Result<u8, String> {
    dr::run(fx, dir, &args.iter().map(|a| a.to_string()).collect::<Vec<_>>())
}

fn hex_of(p: &[u8]) -> String {
    format!("#{:02x}{:02x}{:02x}", p[0], p[1], p[2])
}

/// The colours of a sheet, clear left out.
fn colours(a: &Array3<u8>) -> std::collections::BTreeSet<[u8; 4]> {
    a.as_standard_layout().as_slice().unwrap().chunks(4).filter(|p| p[3] > 0).map(|p| [p[0], p[1], p[2], p[3]]).collect()
}

#[test]
fn an_indexed_effect_ships_one_palette_sheet_of_the_ramps_colours() {
    let dir = draft("indexed_full");
    let fx = Fx(Disc::default(), false);
    // the light still on in the last frame is the test's own doing; nothing else may fail
    run(&fx, &dir, &[]).unwrap();
    let sheets = dir.join("out/sheets");
    let sheet = img::read(sheets.join("disc.png")).unwrap();
    let own = ramp().hexes();
    for c in colours(&sheet) {
        assert!(own.contains(&hex_of(&c)), "{c:?} is no colour of the ramp");
    }
    for f in ["disc", "disc_frost", "disc_cut", "disc_aura_back", "disc_aura_front"] {
        let file = std::fs::read(sheets.join(format!("{f}.png"))).unwrap();
        assert_eq!(file[25], 3, "{f}: a PNG with a palette");
        assert!(!sheets.join(format!("{f}_light.png")).exists() && !sheets.join(format!("{f}_color.png")).exists(), "{f}: one sheet");
        let js: Value = beanfx::serde_json::from_str(&std::fs::read_to_string(sheets.join(format!("{f}.json"))).unwrap()).unwrap();
        assert!(js["meta"]["beanfx"].get("blend_light").is_none(), "{f}: no light to add");
    }
    // a part cut from the sheet's window holds the same pixels, dither included
    let part = img::read(sheets.join("disc_cut.png")).unwrap();
    let (a, b) = (sheet.slice(s![6..42, 6..42, ..]), part.slice(s![2..38, 2..38, ..]));
    assert_eq!(a, b, "the part is the sheet's own pixels");
    // the variant maps every colour to its own
    let frost = img::read(sheets.join("disc_frost.png")).unwrap();
    for (p, q) in sheet.as_slice().unwrap().chunks(4).zip(frost.as_standard_layout().as_slice().unwrap().chunks(4)) {
        assert_eq!(p[3], q[3]);
        if p[3] > 0 {
            assert_eq!(hex_of(q), FROST[own.iter().position(|h| *h == hex_of(p)).unwrap()]);
        }
    }
}

#[test]
fn a_drawing_cut_by_the_cell_and_light_on_the_wrong_canvas_are_caught() {
    let dir = draft("indexed_bad");
    let edge = Fx(Disc { at: 3.0, ..Disc::default() }, false);
    assert_eq!(run(&edge, &dir, &["quick"]), Ok(1));
    let e = run(&Fx(Disc::default(), true), &dir, &["quick"]).unwrap_err();
    assert!(e.contains("shine") && e.contains("frame 0"), "{e}");
}

#[test]
fn the_glow_takes_scale_the_light() {
    let fx = Fx(Disc::default(), false);
    let lit = |gain: f64| {
        let mut cv = Canvas { gain, ..Canvas::new(48, 48) };
        fx.draw(&mut cv, 0, 7, Layer::Behind).unwrap();
        cv.cel().col.slice(s![.., .., 3]).iter().map(|&a| a as u64).sum::<u64>()
    };
    assert!(lit(0.6) < lit(1.0) && lit(1.0) < lit(1.3));
    assert_eq!(run(&fx, &draft("indexed_glow"), &["glow"]), Ok(0));
}

#[test]
fn knobs_are_read_held_in_range_and_listed() {
    let read = |a: &[&str]| Disc::from_args(a.iter().map(|s| s.to_string()));
    let (k, rest) = read(&["size=99", "look", "at=10.26", "3"]).unwrap();
    assert_eq!((k.seed, k.at, k.size), (7, 10.3, 12.0));
    assert_eq!(rest, ["look", "3"]);
    assert!(read(&["siz=1"]).unwrap_err().contains("seed, at, size"));
    assert!(read(&["size=big"]).unwrap_err().contains("not a number"));
    assert_eq!(Disc::read(&k.row()), k);
    assert_eq!(Disc::read(&[f64::NAN]).seed, 0);
    let list: Vec<Value> = beanfx::serde_json::from_str(Disc::JSON).unwrap();
    assert_eq!(list.len(), Disc::KNOBS.len());
    assert_eq!((list[1]["hi"].as_f64(), list[1]["step"].as_f64(), list[1]["start"].as_f64()), (Some(48.0), Some(0.1), Some(24.0)));
}

/// A canvas after `draw`, as RGBA numbers, and the pixels it lost.
fn shot(lamp: Lamp, draw: impl Fn(&mut ix::Canvas)) -> (Vec<u32>, u32) {
    let (mut tone, mut light, mut out) = (vec![9; 400], vec![9.0; 400], vec![0; 400]);
    let mut cv = ix::Canvas::new(20, 20, &mut tone, &mut light);
    draw(&mut cv);
    ramp().resolve(&cv, lamp, &mut out);
    (out, cv.lost)
}

#[test]
fn light_lifts_tones_and_outlines_and_fades_stay_in_the_ramp() {
    let r = ramp();
    let middle = |lamp, draw: &dyn Fn(&mut ix::Canvas)| shot(lamp, draw).0[10 * 20 + 10];
    let dot = |cv: &mut ix::Canvas| cv.dot(pt(10.0, 10.0), 3.0, DARK);
    let lit = |cv: &mut ix::Canvas| {
        dot(cv);
        cv.shine(pt(10.0, 10.0), 9.0, 9.0, 0.34);
    };
    assert_eq!(middle(LAMP, &|_| {}), 0, "a new canvas is empty whatever the buffers held");
    assert_eq!(middle(LAMP, &dot), r.color[DARK as usize]);
    assert_eq!(middle(LAMP, &lit), r.color[PALE as usize], "one step of light is one step up the ramp");
    assert_eq!(middle(Lamp { burst: 2, ..LAMP }, &dot), r.color[WHITE as usize]);

    let edged = |cv: &mut ix::Canvas| {
        cv.dot(pt(10.0, 10.0), 3.0, PALE);
        cv.put(3, 3, WHITE);
        cv.outline(DARK, WHITE);
    };
    let (out, lost) = shot(LAMP, edged);
    assert_eq!((out[10 * 20 + 14], out[3 * 20 + 4], lost), (r.color[DARK as usize], 0, 0), "light itself takes no outline");

    let filled = |keep: f64| {
        let (out, _) = shot(LAMP, |cv| {
            cv.keep = keep;
            cv.dot(pt(10.0, 10.0), 6.0, PALE);
        });
        out.iter().filter(|&&c| c != 0).count()
    };
    assert!(filled(1.0) > filled(0.5) && filled(0.5) > filled(0.1) && filled(0.0) == 0);
    assert!(shot(LAMP, |cv| cv.dot(pt(1.0, 10.0), 3.0, PALE)).1 > 0, "a cut is counted");
}

#[test]
fn curves_and_chance_keep_their_ends() {
    for e in [ease_in, ease_out, ease_both, overshoot] {
        assert!(e(0.0).abs() < 1e-9 && (e(1.0) - 1.0).abs() < 1e-9);
    }
    assert_eq!((swell(0.0, 0.3, 0.3), swell(0.5, 0.3, 0.3), swell(1.0, 0.3, 0.3)), (0.0, 1.0, 0.0));
    assert_eq!((span(5.0, 0.0, 10.0), span(3.0, 4.0, 4.0), span(4.0, 4.0, 4.0)), (0.5, 0.0, 1.0));
    assert!((0..200).all(|i| (2.0..3.0).contains(&between(1, i, 0, 2.0, 3.0))));
    let b = Bend { a: pt(0.0, 0.0), b: pt(5.0, 0.0), c: pt(10.0, 0.0) };
    assert!((b.reach() - 10.0).abs() < 1e-9 && b.at(1.0) == pt(10.0, 0.0) && b.heading(0.5) == 0.0);
    assert_eq!(toward(pt(0.0, 0.0), pt(0.0, 2.0)), PI / 2.0);
    assert!((lerp(2.0, 4.0, 0.5), cos(0.0), sin(0.0), exp(0.0)) == (3.0, 1.0, 0.0, 1.0));
}

#[test]
fn a_png_reads_back_the_same_with_and_without_a_palette() {
    let dir = common::tmpdir("indexed_png");
    let write = |name: &str, frame: &Array3<u8>, palette: bool| {
        let o = ex::Write { palette, ..Default::default() };
        ex::write(&dir, name, &vec![frame.clone()], FPS, [0.0, 0.0], false, o).unwrap();
        let file = dir.join(format!("{name}.png"));
        assert_eq!(img::read(&file).unwrap(), *frame, "{name}");
        std::fs::read(&file).unwrap()
    };
    // 256 colours with alpha, a clear one that still has a colour among them; then one more
    let full = Array3::from_shape_fn((16, 17, 4), |(y, x, c)| if x == 16 { [0, 0, 0, 0][c] } else { [(y * 16 + x) as u8, 3, 9, (y * 16 + x) as u8][c] });
    let mut few = full.clone();
    few.slice_mut(s![.., 16, ..]).assign(&full.slice(s![.., 0, ..]));
    assert_eq!(write("few", &few, true)[25], 3);
    assert_eq!(write("plain", &few, false)[25], 6);
    assert_eq!(write("over", &full, true)[25], 6, "257 colours stay RGBA");
}

/// The tones a painter leaves on an empty 64 x 64 cell.
fn painted(paint: impl FnOnce(&mut ix::Canvas)) -> Vec<u8> {
    let (mut tone, mut light) = (vec![0; 64 * 64], vec![0.0; 64 * 64]);
    let mut cv = ix::Canvas::new(64, 64, &mut tone, &mut light);
    paint(&mut cv);
    assert_eq!(cv.lost, 0);
    tone
}

fn count(tone: &[u8], what: impl Fn(u8) -> bool) -> usize {
    tone.iter().filter(|&&t| what(t)).count()
}

const FUME: Fume = Fume { lump: pt(5.0, 4.0), drift: pt(0.0, 0.0), rough: 0.6, seed: 3 };

fn cloud(life: f64) -> Vec<Puff> {
    [(26.0, 34.0, 11.0), (36.0, 30.0, 9.0), (41.0, 37.0, 6.0)].map(|(x, y, r)| Puff { at: pt(x, y), r, life }).to_vec()
}

#[test]
fn a_fire_is_hottest_inside_and_cools_as_its_life_runs_out() {
    let tones = [1, 2, 3, 4, 5];
    let fire = |life: f64| painted(|cv| cv.fire(&cloud(life), &FUME, &tones));
    let hot = fire(1.2);
    assert!(count(&hot, |t| t == 5) > 60, "a white core");
    // from the middle of the big lump to its rim the bands only cool, apart from the grain
    let clean = Fume { rough: 0.0, ..FUME };
    let row = painted(|cv| cv.fire(&cloud(1.2)[..1], &clean, &tones));
    let out: Vec<u8> = (26..40).map(|x| row[34 * 64 + x]).collect();
    assert!(out.windows(2).all(|w| w[0] >= w[1]) && out[0] == 5 && out[13] == NONE, "{out:?}");
    let sizes: Vec<usize> = [1.2, 0.8, 0.5, 0.2].iter().map(|&l| count(&fire(l), |t| t != NONE)).collect();
    assert!(sizes.windows(2).all(|w| w[0] > w[1]), "it shrinks while it cools: {sizes:?}");
    assert_eq!(count(&fire(0.5), |t| t == 5), 0, "no white left in a cool fire");
    assert_eq!(count(&fire(0.0), |t| t != NONE), 0);
}

#[test]
fn smoke_is_lit_from_above_and_opens_holes_until_nothing_is_left() {
    let smoke = |life: f64| painted(|cv| cv.smoke(&cloud(life), &FUME, &[1, 2, 3, 4]));
    let whole = smoke(1.0);
    // the mean row of the light tones lies above that of the dark ones
    let row = |what: fn(u8) -> bool| {
        let at: Vec<usize> = (0..whole.len()).filter(|&i| what(whole[i])).map(|i| i / 64).collect();
        at.iter().sum::<usize>() as f64 / at.len() as f64
    };
    assert!(row(|t| t >= 3) + 4.0 < row(|t| t == 1 || t == 2));
    let mut last = whole;
    for life in [0.8, 0.6, 0.4, 0.2, 0.0] {
        let now = smoke(life);
        assert!(now.iter().zip(&last).all(|(&n, &l)| n == NONE || l != NONE), "a hole never closes");
        assert!(count(&now, |t| t != NONE) < count(&last, |t| t != NONE).max(1), "life {life}");
        last = now;
    }
    assert_eq!(count(&last, |t| t != NONE), 0);
}

#[test]
fn a_drift_of_eight_lumps_closes_the_loop() {
    let at = |n: f64| painted(|cv| cv.fire(&cloud(1.0), &Fume { drift: pt(-5.0 * n, 4.0 * n), ..FUME }, &[1, 2, 3, 4, 5]));
    assert_eq!(at(0.0), at(8.0));
    assert_ne!(at(0.0), at(4.0));
}

#[test]
fn a_blast_starts_white_turns_to_smoke_and_ends_above_its_floor() {
    let blast = Blast { at: pt(32.0, 30.0), floor: 44.0, size: 0.6, seed: 7 };
    let hot = |age: f64| blast.fire(age).iter().filter(|p| p.r > 0.0).map(|p| p.life).fold(0.0, f64::max);
    assert!(hot(0.0) > 1.5 && hot(0.2) < hot(0.0) && blast.fire(0.6).iter().all(|p| p.r <= 0.0), "white, cooler, out");
    assert!(blast.smoke(0.0).is_empty() && blast.smoke(0.3).len() == 12);
    for age in [0.0, 0.1, 0.4, 0.7, 0.99] {
        let puffs = blast.fire(age).into_iter().chain(blast.smoke(age)).map(|p| p.at.y);
        let streaks = blast.streaks(age).into_iter().flat_map(|s| [s.tail.y, s.head.y]);
        assert!(puffs.chain(streaks).all(|y| y <= 44.0), "nothing below the floor at {age}");
    }
    assert!(blast.fire(1.0).is_empty() && blast.smoke(1.0).is_empty() && blast.streaks(1.0).is_empty() && blast.fire(-0.1).is_empty());
}

#[test]
fn a_throw_bounces_lower_each_time_and_rests() {
    assert_eq!((hop(0.0), hop(9.0)), ((0.0, 0.0), (0.0, 1.0)));
    let top = |from: f64, to: f64| (0..=50).map(|i| hop(lerp(from, to, i as f64 / 50.0)).0).fold(0.0, f64::max);
    assert!((top(0.0, 1.0) - 1.0).abs() < 1e-9 && top(1.0, 1.45) < 0.25 && top(1.45, 1.65) < top(1.0, 1.45));
    let way: Vec<f64> = (0..=40).map(|i| hop(i as f64 * 0.05).1).collect();
    assert!(way.windows(2).all(|w| w[0] <= w[1]), "it never slides back");
}

#[test]
fn stones_fly_up_land_within_reach_and_crumble() {
    let side = Debris { at: pt(100.0, 50.0), flat: 0.0, reach: 40.0, up: 30.0, r: 5.0, n: 12, seed: 3 };
    assert!(side.chunks(0.12).iter().any(|c| c.at.y < 38.0), "some fly high");
    let rest = side.chunks(0.69);
    assert!(rest.iter().all(|c| c.at.y > 46.0 && c.at.y <= 50.0 && (c.at.x - 100.0).abs() <= 40.0), "all lie on the floor");
    assert!(side.chunks(0.97).iter().zip(&rest).all(|(a, b)| a.r < b.r) && side.chunks(1.0).is_empty());
    // On a tilted floor they spread in depth and come far ones first.
    let tilted = Debris { flat: 0.45, ..side }.chunks(0.69);
    assert!(tilted.windows(2).all(|w| w[0].at.y <= w[1].at.y + 3.0) && tilted[0].at.y < 45.0 && tilted[11].at.y > 52.0);
    let ring = Dust { at: pt(100.0, 50.0), flat: 0.0, reach: 30.0, r: 4.0, n: 9, seed: 3 };
    assert!(ring.puffs(0.0).is_empty() && !ring.puffs(0.3).is_empty() && ring.puffs(1.0).is_empty());
    assert!(ring.puffs(0.3).iter().all(|p| p.at.y < 50.0 && (p.at.x - 100.0).abs() <= 30.0));
}

#[test]
fn a_stone_is_lit_from_the_upper_left_whichever_way_it_turns() {
    for i in 0..12 {
        let stone = Chunk { at: pt(32.0, 32.0), r: 9.0, turn: i as f64 * 0.5, seed: i };
        let tone = painted(|cv| cv.chunk(&stone, [1, 2, 3]));
        let row = |t: u8| {
            let at: Vec<usize> = (0..tone.len()).filter(|&p| tone[p] == t).map(|p| p / 64).collect();
            at.iter().sum::<usize>() as f64 / at.len() as f64
        };
        assert!(row(3) < row(1), "turn {i}: light above dark");
        assert!((90..420).contains(&count(&tone, |t| t != NONE)));
    }
}
