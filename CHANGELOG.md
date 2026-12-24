# Changelog

Versions follow `plugins/beanfx/.claude-plugin/plugin.json`. A release is a tag `v<version>` on `main`; see
`CONTRIBUTING.md`.

## 2.7.0

The indexed style, now the one the brief recommends, and smaller PNG files (2026-12-24). Effects drawn as before keep every
pixel.

- New style "indexed" (`knobs/style.md`): a pixel holds the number of a tone and light lifts it up its ramp, so a frame holds
  at most 15 tones and 3 colours of halo and nothing is blended. `Spec.indexed`, `Canvas::indexed` and the module `ix`;
  `setup.sh --draft <name> --indexed` writes a starter. Such an effect ships one sheet, a PNG with a palette, with no light
  or colour sheet. The checks hold it to its colours and report a drawing or a light cut at the edge of the cell.
- Fire and smoke for the indexed style: `Canvas::fire` and `Canvas::smoke` draw a list of `Puff`s as one mass, in flat bands of
  heat or as lit billows that thin by holes. The module `bl` gives what a blow throws: `Blast`, `Dust` and `Debris`.
- The brief recommends indexed when the style is open (`knobs/style.md`), and soft for bloom, haze, translucent things, a
  project whose effects ship a light sheet, and the projectile starter. `setup.sh` without `--indexed` writes a soft draft as before.
- `knobs!` (module `knob`) declares an effect's settings once; `dr::main_knobs` makes each a `name=value` argument.
- Every PNG is packed better, with the same pixels: the sheets, strips and contact sheet of one 288x244 effect went from
  14.5 to 6.1 MB. A full run of that effect takes about 1.5 s longer.
- New dependency: `libm`, so an indexed effect draws the same bits on every machine and in wasm.
- `run.sh` finds the compiled kit again with Rust 1.100, whose cargo keeps libraries in another folder. It printed
  "can't find crate for `beanfx`" and fell back to the slower cargo build.
- The snapshot tests hash the pixels of a PNG instead of its bytes; kit 2.6.0 wrote the hashes the new kit has to match.

## 2.6.0

Faster `--fast` drafts, projectile starter, Antigravity/Codex support, and allocation-free light passes (2026-12-22).

- Add `/beanfx --fast`, an editable projectile starter and `run.sh` for reusing the compiled kit on new drafts.
- Check split projectile timings and anchors. The browser runtime and Control preview now play single-hit
  projectiles at the actual target distance. Ground strikes can use caster-relative offsets.
- Add an optional Godot check against a host game's phase planner, packed sheets and catalog.
- Support Antigravity and Codex via root `plugin.json`, `.agents` marketplace and `AGENTS.md`.
- Speed up `lt::bands` (~4x) and `lt::steps` (~1.3x) by removing per-frame `mgrid`/`checker`/`bayer4` heap
  allocations while keeping byte-identical output.

## 2.5.0

Shorter runs for long, caster to target effects (2026-11-24).

- `Layer::Behind`: the part of the effect behind the character (a ring at the back, a halo). The sheet is `Behind`
  then `Effect` on one canvas, the same bytes as drawing both in `Effect`; the previews draw it under the caster.
- `Spec.parts` (`dr::Part`) and `Effect::part`: the runner writes, checks and lists cast, travel and impact sheets
  beside the aura parts. The default `part` crops the sheet, so only a part on its own clock needs code. A
  `parts` object in `Spec.extra` now joins the runner's parts instead of replacing the aura parts.
- `cargo run --release -q -- quick`: the sheet's checks and light measure only, no previews, gif, parts, page or
  reseeds, for the fix loop.
- The gate without Jev lists each knob's `stated` and `applies` questions (`questions`), so the model decides from
  one output and opens only the files of the knobs it asks, instead of reading all 18.
- `SKILL.md`: look at the risky frames (hits, the widest, the last) before the first full run, and use `quick` while
  fixing. New snapshot case `halo`; every earlier case is unchanged.

## 2.4.0

The phases knob: how a cast's time splits, with timing recommendations (2026-11-24).

- New knob `knobs/phases.md`: how a cast's time splits into wind-up, release, travel, impact and recovery, asked
  after `timing` for a cast, swing or caster to target effect. Four options (snappy, heavy charge, instant,
  cinematic) with seconds and frames, an ASCII timeline, and timing recommendations (wind-up at least 3 frames and
  a short hold, a 1 to 2 frame release, travel from distance over speed, player skills under about 1 s to the
  impact, longer tells for enemies). The split goes into `Spec.windup` and `Spec.poses`. The gate now has 18 knobs.
- The release workflow also runs by hand on `main`: it creates the tag `v<version>` from `plugin.json` and
  publishes the release, for when tags cannot be pushed (`CONTRIBUTING.md`).

## 2.3.0

Faster draft runs, palette variants, particles, marks and parts (2026-11-24).

- The runner draws frames on every core (`dr::par`): the main frames, the previews and the three `check_seeds`
  seeds. A 108-frame draft ran in 8 s instead of 19 s on 4 cores; the output is byte-identical at any thread count
  (`BEANFX_THREADS=1` runs on one thread). `dr::main` now takes `&(dyn Effect + Sync)`; `Rig` caches its frames
  behind a `Mutex` (`frames` returns `Arc`).
- `pfx::gif` indexes each frame at 1x and scales the indices (the same bytes, scale squared less work; a frame of
  more than 256 colours keeps the scaled median cut), and compresses the frames on every core.
- Palette variants: `Spec.ramp` and `Spec.variants` (`dr::Variant`) write a recoloured sheet per variant with
  `pfx::recolour`, a gradient map from the effect's ramp; the JSON lists them under `variants`. Colours off the
  ramp (smoke, rock) keep theirs, and a variant that leaves most of the colour unchanged prints a note, not a failure. `knobs/palette.md`
  offers "one ramp plus colour variants".
- `knobs/loop.md`: a fourth option, "one-shot that leaves a mark", for a blast that settles on a held residue.
- Before/after tests: `kit/tests/snapshot.rs` hashes every file the runner writes for four fixed effects. `calm`
  and `busy` were blessed on kit 2.2.0, so they prove the parallel runner and the 1x gif indexing left every byte
  as it was (both cases also run at 1 and 4 threads); `variants` checks that a sheet with variants and an identity
  variant both equal the plain sheet. `CONTRIBUTING.md` makes a before/after test part of every change.
- `pfx::recolour` keeps each pixel's offset from the ramp, so a ramp mapped onto itself changes nothing (the
  identity test found blends snapped onto the ramp line).
- `beanfx palette [dir]` (module `hp`) reads the project the skill runs in: a palette file (GIMP .gpl, JASC .pal,
  .hex) means a locked palette; otherwise the palettes of its Aseprite files and the colours of its pixel-art PNGs
  (each file weighs the same, a background fill and photos left out, drafts and beanfx outputs never read). It
  prints ramps in the game's own colours by family (warm, green, cool, purple, neutral). `knobs/palette.md` and
  `SKILL.md`: the recommended palette option comes from it, so an effect matches the game it goes into; a locked
  palette also recommends stepped light. Tests in `kit/tests/palette.rs`, with a JSON snapshot.
- New module `mo`, pure in time: `fly` (exponential drag), `fly_ground`
  (bounce and rest), `cycle`, `spark` (a streak as long as its speed), `flame` (cools down its ramp), `smoke`
  (three discs that swell and thin) and `burst` (fire that cools into smoke); then `chunks` (debris that tumbles,
  rests and kicks up `dust`), `brands` (burning chunks whose small fires die to embers), `scorch` (a floor mark that
  cools from white-hot to soot and holds) and `landed_at`.
- New module `pt`: `ring` and `ring_glow` cut into far and near halves for a ring round a body, `crystal` with a
  sweeping glint, `edge_depth` and `frost` (frost from a body's edge inward, icicles under it). `cs::stepped` poses
  limbs on a slower beat. An edge failure now says how many px, on which sides, and the box the drawing fills.
  Tests in `kit/tests/parts.rs` and the `marks` snapshot case; the earlier snapshots are unchanged.
- `beanfx check <sheet.json>` and `beanfx sfx <sheet.json>`: the kit's checks and sound synthesis on an exported
  sheet, without a draft (exit 0 clean, 1 a check failed, 2 an error). Contributed by @newjordan in #7.
- `beanfx sfx --out <dir>` with another folder now saves the sound block into the sheet's own JSON, with the track
  and cue paths pointing into that folder.

## 2.2.1

Drawing rules learnt on solid bodies and hazy light (2026-11-14).

- `SKILL.md` and `craft.md`: a solid body (stone, wood, bone, metal) keeps its material's mid to dark value, with
  the palest tone as a highlight only; a part that grows over the focal point leaves it showing through gaps; a
  mass that forms is built by its pieces landing (`dv::scatter`), never faded or scaled in.
- `light.md` and `SKILL.md`: balanced and hazy clarity get the scene pool on the first pass, so the cover lands in
  its row; a solid body round a lit core keeps its clarity row.
- `kit/API.md`: a worked caster with aura parts and a cast landing `RANGE` px in front; `lt::Steps` caps colours at
  48 a frame; argument types for `flash_at` and `hash01`.

## 2.2.0

A short `SKILL.md` core with reference files, and an eval suite (2026-11-13).

- `SKILL.md` is a short core (about 200 lines, from 615): the run in order with the one-pass rule first, the brief,
  drawing once, delivery and follow-ups. The detail moved, word for word, into reference files a run reads only
  when it needs them: `craft.md`, `light.md`, `caster.md`, `export.md`, `pixelfx.md`; what a run writes and checks
  is in `kit/DRAFTS.md`, and the trace from a reference image in `research.md`.
- New eval suite `plugins/beanfx/evals/` for `claude plugin eval`: a brief-only case and three draw cases that grade
  the sheet, the preview page, the number of draft runs and the suggested upgrades. The draw cases need cargo
  reachable from the eval's fresh home folder (`CONTRIBUTING.md`).
- Doc fixes from a test run on the short core: `Spec.caster_foot`, `dr::Aura`, the aura first and last frame rule,
  `vnoise` and `put` units in `kit/API.md`, and a light measure that still misses after one retune becomes a
  suggested upgrade.

## 2.1.1

One generate pass, then suggested upgrades (2026-11-13).

- `/beanfx` generates one pass from the brief: write the draft, run it, fix only failing checks or a missing or
  cut-off part, then deliver with 3 to 5 suggested upgrades. The look-fix loop, benchmark passes, shape takes and
  glow takes become upgrades the owner picks. Glow is asked with the other knobs.

## 2.1.0

The draft runner: a draft holds only the effect (2026-11-13).

- New kit module `dr`. A draft fills a `Spec` and implements `Effect::draw` on a `Canvas` (shapes, shade maps, the
  mockup caster and additive light in world px); `dr::main` writes the previews, strips, gif, contact sheet, sheet,
  JSON, aura parts and preview page and runs every check. A new draft drops from about 1000 lines to a few hundred,
  so writing it costs far fewer output tokens.
- Quick looks without the full run: `cargo run --release -q -- look <frames>`, `-- glow` (three gain takes),
  `-- bench <id>`.
- `kit/API.md` lists the signatures a draft calls, so a draft is written without reading the kit source.
- The `setup.sh --draft` starter runs on `dr` (36 lines). Existing drafts keep their pinned kit and run as before.
- Fix: every draft's kit built into one `libbeanfx` in the shared `.beanfx/target` (cargo names a path crate by
  its path relative to the draft, `kit` for all), so a draft could link another draft's kit and cargo called it
  fresh. `setup.sh --draft` now names each draft's kit package `beanfx-<draft>` (library name still `beanfx`, so
  draft code is unchanged); run it once on an existing draft to apply it. `--kit-status` ignores that name line.

## 2.0.0

Everything in Rust; Python leaves the plugin (2026-11-13).

- The drawing kit is the Rust crate in the skill's `kit/` (library `beanfx` plus the `beanfx` binary). The Python
  modules keep their short names as Rust modules (`fl`, `fk`, `lt`, `pfx`, `cs`, `tg`, `rig`, `rf`, `dv`, `fc`,
  `ex`, `sfx`), `img` replaces PIL and `np` and `rng` give the numpy behaviour the drafts relied on, bit for bit
  on macOS arm64. Keyword arguments became options structs with `Default`.
- A draft is now a small Cargo crate: `drafts/<name>/Cargo.toml`, `src/main.rs` and its pinned `kit/`, run with
  `cargo run --release -q`. Drafts share one build folder in `.beanfx/target`, so the kit builds once per project.
- `setup.sh` no longer makes `.venv`; it builds the binary into `.beanfx/bin/beanfx` (with a `.gitignore` in
  `.beanfx/`) and `--draft <name>` scaffolds a draft crate that runs as written. `--kit-status` and
  `--refresh-kit` work as before.
- The brief gate is `beanfx gate`, with the same JSON. Jev stays optional and is the only part that runs Python.
- Tests are `cargo test` (the Python tests became Rust tests), and CI runs them under `cargo llvm-cov` with an
  85 percent line floor, checks the example draft and runs the runtime test. `pyproject.toml` is gone.
- The old Python example drafts are removed (they stay in the git history); `drafts/hoa_cong_v2` is the one
  example, now in Rust.
- Breaking: Python drafts made with 1.x no longer run with this setup. Keep them on a 1.x install, or redraw them
  as Rust drafts (`setup.sh --draft <name>`; the module names above map one to one, and `kit/API.md` lists the
  conventions).
- Known differences from the Python kit: gifs with more than 256 colours quantise differently from Pillow, and the
  contact and takes label rows use a bitmap font.

## 1.0.0

- The fixed tooling moves to Rust: the `beanfx` binary (the skill's `rust/`) writes the sheets, pages, Aseprite JSON
  and preview page, runs every `ex.check`, synthesises the sound and writes the strip, gif, contact and takes
  previews. `export.py`, `sfx.py` and the `pfx` writers keep their Python API and call it through `kit/bridge.py`,
  so drafts do not change. `setup.sh` builds the binary into `.venv/bin/beanfx` with cargo, so Rust is now a
  requirement. Drafts pinned to an older kit keep running their Python copy. `gate.py` stays Python: it calls the
  Python Jev client and shares its breaker file.

## 0.4.0

Pixel light, and checks for framing and texture size (2026-11-11).

- Pixel light: the light now follows the style. Hard retro cuts it with `light.steps` (four flat tones, a 4x4
  ordered dither only where it fades out, dark below a floor), so a frame keeps to a few dozen colours instead of
  the hundreds a smooth bloom gives; soft and painterly stay smooth, and the owner can swap either way. A prompt
  asking for a pixel feel gets hard retro or stepped light recommended. Feedback from pixel artists was that smooth
  glow over crisp sprites "doesn't check the pixel vibe".
- Colour count: `ex.colours(frame)` counts a frame's distinct colours, every draft prints the median, and
  `ex.check(..., max_colours=N)` flags a frame over N (48 with stepped light).
- Preview page: a `caster.chain` segment with `walk` moves the body over the segment, and one with `portal` cuts
  the body at the first rift line and shows it past the second, so a step through a rift plays with the caster.
  Parts placed with an `offset` are no longer drawn a second time on the body.
- Framing check: `ex.check` now fails a draft whose drawing sits to one side of its cell, so most of every frame
  ships empty (`ex.framing`: the box holding 96 % of the colour, the px to cut from each side and the share of the
  sheet that saves; over a third fails, `trim=None` switches it off). Measured on the 17 examples whose sheets could be read: the
  two arrow rains score 49 and 50 %, every other one 24 % or less.
- Texture budget: `ex.check` fails sheets that decode to more than 128 MB (`ex.memory_mb`; a full 4096 px page each
  for colour and light), with `max_mb` to raise or lift it once the owner accepts the size. `ex.write` still notes
  anything over 64 MB. Existing drafts keep the kit they were drawn with, so none of them changes.
- Craft gates: repeated parts in three sizes and grouped, one field or shade map per mass, one alpha per
  translucent layer, clumped noise for surface texture, the subject centred in its cell.
- `drafts/hoa_cong_v2`: the fire attack redrawn to those gates on the current kit. Seven fire sites in three sizes
  in place of a flame per 6 px column, the big fires between the palisade and the tents so the tents read against
  them, smoke as one shade map at one alpha, clumped holes and embers, and a 240 px cell in place of 320 (41 MB
  decoded, was 55).
- Tests: `test_shapes.py` draws with every helper in `kit/fxkit.py` and `kit/fxlib.py` and with the mockup caster
  (each draws, draws the same twice, keeps to its shades). Coverage 72 to 89 %, with `caster.py` now counted; the
  CI floor moves from 60 to 80 %.
- README demo: Shrinking the Earth (`caster_sword_suc_dia_thanh_thon.gif`) in one row with the two caster gifs.

## 0.3.0

Sound for an effect, optional (2026-11-10).

- Optional sound: `kit/sfx.py` synthesises an effect's sound in numpy from its own JSON (a hit cue per act hit by
  its weight, a charge, whoosh or tail per state by its name, a hum for a bare loop; retro or soft voice; metal,
  lightning, fire, ice, wind or arcane colour), seeded, as WAV next to the sheet with `meta.beanfx.sound`. Asked
  only when the request asks for sound (knob `sound`). The preview page plays each cue on its frame.
- Voice `real`: metal hits as a blade that lands (a short unpitched burst, a dense chink that dies within a tenth of a second,
  grit), a hit layer with `clash=True` as blade on blade by modal synthesis (bar modes as beating pairs), and thunder from N-waves (crack, rolling
  rumble, sub-boom, echoes). Recordings in the project's `sounds/` (`<element>_<kind>[_<weight>]*.wav`) replace
  the matching cues, trimmed to the hit and pitched by weight, and are listed in `sound.samples`.
- `sfx.volley`: a fall (a blade or arrow tearing the air, swelling to its landing) and a landing for each of many
  projectiles, spread by a seeded jitter, with a gain per layer; metal gather and settle have no ringing tone.
- Every sound starts with two or three takes in `out/sound_takes/` for the owner to pick by ear, with the bell
  and drum misses ruled out first. `porting.md` says how a game plays `meta.beanfx.sound`.

## 0.2.0

Plain questions with pictures (2026-11-10).

- Glow takes: an open glow knob is picked on the drawing. The peak and the frames round it render at subtle,
  medium and strong into `out/glow_takes.png` and `.gif`, then one question asks which. `light.GLOW` holds the
  level table and `pfx.takes` lays out any takes (glow or shape) side by side.
- Every knob file now shows an ASCII preview for its options (view, loop, role, density, placement, clarity, style,
  palette, glow, caster, combo, aura, states, besides size, timing and shape), and an owner new to VFX gets one on
  every question.
- pytest reports each check as its own test (371 of them), not one per script; `tests/checklog.py` records them.
- CI fails when coverage drops under 60% (`fail_under` in `pyproject.toml`; 64% now).
- The published example drafts carry their own kit in `drafts/<name>/kit/` (the same files they were drawn with,
  so their output is byte for byte the same), and the root `kit/` is gone.

## 0.1.0

First public version (2026-11-08 to 2026-11-10).

- `/beanfx` as a standalone Claude Code plugin: an effect drawn in Python from a description or a reference image,
  exported as a sprite sheet with Aseprite-style JSON, strips and gifs.
- The drawing kit (shapes, ramps, additive light, direction fields, derive, export and its checks) and the brief
  knobs with `gate.py`.
- The browser runtime `runtime/beanfx.js`, the preview page and the demo page in `docs/`.
- The kit pinned per draft: `setup.sh --draft <name>` copies it once into `drafts/<name>/kit/`.
- A game character as the caster (`kit/rig.py`), with the placement, aura and combo knobs, and four bundled
  casters: sword and staff, side and top-down.
- gitleaks pre-commit hook and CI scan.
- Tests run under pytest (`pytest --cov` from the repo root); each script still runs alone with python.
- CI runs every test script (`test_rig.py` and `test_preview.py` were missing) and keeps `docs/` under 8 MB.
- `setup.sh --kit-status` lists the drafts whose pinned kit is behind the skill's kit; `setup.sh --draft <name>
  --refresh-kit` copies the current kit into one draft.
- README: demo first, quick start; the layout of the exported JSON in `docs/output-json.md`.
- Removed three preview gifs that no page linked any more (about 8 MB); `docs/` is now 6.5 MB.
- `CONTRIBUTING.md`, this file and a release workflow.
