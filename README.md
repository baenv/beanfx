<h1><img src="docs/media/logo.png" width="294" alt="beanfx"></h1>

Pixel-art effects drawn as code. Describe an effect, and the `/beanfx` skill for Claude Code, Antigravity and Codex draws it in Rust
and exports a sprite sheet with JSON that any engine plays.

<p>
  <img src="docs/media/caster_staff_thien_kiep.gif" width="26%" alt="Heavenly tribulation cast by the staff caster">
  <img src="docs/media/caster_sword_thap_tram.gif" width="26%" alt="Ten-slash combo on the sword caster">
  <img src="docs/media/caster_sword_suc_dia_thanh_thon.gif" width="45%" alt="The sword caster cuts a space rift, runs into it and steps out of a second rift ahead">
</p>

**[Live demo and gallery](https://beanfx.vhbien000.workers.dev/)** 

## Install

**Claude Code**

```
/plugin marketplace add baenv/beanfx
/plugin install beanfx@beanfx
```

**Antigravity**

```
agy plugin install https://github.com/baenv/beanfx/tree/main/plugins/beanfx
```

**Codex**

```
codex plugin marketplace add baenv/beanfx
codex plugin add beanfx@beanfx
```

Needs Rust (cargo, from https://rustup.rs). The first run builds the `beanfx` binary into `.beanfx/bin/` in your
project. Each draft is a small Rust crate that links the skill's kit (drawing, sheet export and checks, sound,
preview page).

## Use

```
/beanfx a fire burst, 64x64, side view, one-shot, strong glow
/beanfx a bronze bell drops and tolls three times, 224x208, side view, style: indexed
/beanfx path/to/reference.png make this a looping aura
/beanfx --fast side-view firebolt, charge 6 frames, fly 80 px at 192 px/s, 24 fps
```

Use `--fast` for a first playable version. It picks defaults for open art choices, skips optional research and
draws in one pass with full export checks. The standard workflow asks about open choices and researches the subject.
Both write the effect to `drafts/<name>/` and reuse the compiled kit when possible.

- `src/main.rs`: the effect as code; edit it and run `cargo run --release` again
- `out/sheets/<name>.png` and `.json`: the sprite sheet and its JSON, the files a game loads
- `out/<name>.html`: a preview page that opens with a double click

Two game characters ship with the plugin (a sword caster and a staff caster, side and top-down), so an effect can
be drawn on a real sprite: pick "Game character" when the skill asks about a caster.

## Examples

These three, in the soft style, ran on Claude Sonnet 5.5. Each time is one run, from the prompt to the first finished sheet, without
the wait for usage limits. Average first pass: about 8 min.

### Five element sword array

<img src="https://raw.githubusercontent.com/baenv/beanfx/media/example_sword_array.gif" width="60%" alt="Five element sword array">

Five swords appear in the generating order, shadow swords join, and all strike the centre. Generation time: about 16 min, including four rounds of brief questions.

```
/beanfx five element sword array, an ultimate: five main swords summoned one by one in the generating order,
shadow swords, all converging into a finisher hit. effect area 256x240, 6 s.
view: top-down 3/4. style: painterly HD, no outline.
palette: pale jade xianxia (low saturation, white only at the hottest core), light #12262a #3f7a72 #bfe6d4 #ffffff.
glow: strong. clarity: hazy. 24 fps.
caster: nghich_tien_kiem_topdown with a body aura. no sound.
```

### Moon cleaving blade

<img src="https://raw.githubusercontent.com/baenv/beanfx/media/example_moon_cleaver.gif" width="60%" alt="Moon cleaving blade">

A green dragon crescent blade cuts a hanging moon in two. Generation time: about 3 min, or 8 min with two upgrade rounds.

```
/beanfx moon cleaving blade
view: top-down 3/4. style: painterly HD, no outline.
palette: pale jade xianxia (low saturation, white only at the hottest core), light #12262a #3f7a72 #bfe6d4 #ffffff.
glow: strong. clarity: hazy. 24 fps.
caster: nghich_tien_kiem_topdown with a body aura. no sound.
```

### Rain calling

<img src="https://raw.githubusercontent.com/baenv/beanfx/media/example_rain_calling.gif" width="60%" alt="Rain calling">

Wind brings the clouds, lightning strikes, jade rain falls. Generation time: about 6 min, or 10 min with two upgrade rounds.

```
/beanfx rain calling
view: top-down 3/4. style: painterly HD, no outline.
palette: pale jade xianxia (low saturation, white only at the hottest core).
glow: strong. clarity: hazy. 24 fps.
caster: nghich_tien_kiem_topdown with a body aura. no sound.
```

## Two styles

An effect is drawn in one of two styles. The skill recommends indexed when your brief leaves the style open; write
`style: indexed` or `style: soft` to choose. Below, the same two effects in both, with the same shapes and motion.
Both were drawn directly on the kit, with all five phases: windup, release, travel, impact and recovery.

### Soul-quelling bell

<img src="https://raw.githubusercontent.com/baenv/beanfx/media/example_bell.gif" width="100%" alt="A bronze bell forms over a seal, drops, tolls and breaks up, in the soft style on the left and the indexed style on the right">

### Raging wave

<img src="https://raw.githubusercontent.com/baenv/beanfx/media/example_wave.gif" width="100%" alt="A swell rises, curls into a barrel, crashes and drains away, in the soft style on the left and the indexed style on the right">

| | indexed | soft |
|---|---|---|
| Look | crisp pixels, flat tones, light in steps | smooth shading, bloom, haze |
| Colours a frame, bell and wave | 8 and 8 | about 1,600 and 1,400 |
| Files to load | one PNG with a palette | a colour sheet and an additive light sheet |
| Size, bell and wave | 148 kB and 109 kB | 1,445 kB and 1,111 kB |

Colours are the median over the frames. Pick soft for bloom, mist and translucent things.

## Play it in a game

```js
import { loadFx, createFx } from "./beanfx.js";   // runtime/beanfx.js in the skill
const fx = createFx(await loadFx("fx/fire_burst.json"), { x: 160, y: 140 });
// each frame: fx.update(dt); fx.draw(ctx);
```

For a split projectile, copy the entire `out/sheets/` folder. Try **Control** in the preview and click
near and far targets. The game can use those same parts and timing.

```js
import { loadProjectile, createProjectile } from "./beanfx.js";
const bolt = await loadProjectile("fx/firebolt.json");
const shot = createProjectile(bolt, {
  from: [40, 90], to: [180, 90], onImpact: () => target.takeDamage(10)
});
// each tick, in seconds
shot.update(dt);
shot.draw(ctx);
```

Phaser reads the JSON with `load.aseprite`. More:
[the JSON fields](docs/output-json.md) · [engines and porting](plugins/beanfx/skills/beanfx/porting.md)

## More

[Contributing](CONTRIBUTING.md) · [Changelog](CHANGELOG.md) · MIT, see `LICENSE`

The light layer learns from [pixelfx](https://github.com/patch-gg/pixelfx) (MIT, Patch); beanfx reimplements it in
Rust and ships no pixelfx code.
