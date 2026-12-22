// Run after setup.sh --draft <name> --projectile and run.sh, passing out/sheets/<name>.json.
// Exercise the browser loader against the actual export, including relative part and image URLs.
import assert from "node:assert/strict";
import { existsSync, readFileSync } from "node:fs";
import { pathToFileURL } from "node:url";
import { createProjectile, loadProjectile } from "../runtime/beanfx.js";

globalThis.location = pathToFileURL(process.argv[2]);
globalThis.fetch = async url => ({
  ok: true, json: async () => JSON.parse(readFileSync(new URL(url, location), "utf8"))
});
const images = [];
globalThis.Image = class {
  set src(url) {
    images.push(url);
    assert.ok(existsSync(new URL(url)), url);
    this.onload();
  }
};
const asset = await loadProjectile(location);
assert.equal(images.length, 6); // three pairs, no joined sheet
assert.equal(asset.meta.parts.travel.speed, 192);
const near = (x, y) => assert.ok(Math.abs(x - y) < 1e-8, x + " != " + y);
const from = [120, 50], to = [40, 50];
let hits = 0, ends = 0;
const shot = createProjectile(asset, {
  from, to, onImpact(hit, fx) {
    hits++;
    assert.equal(fx.stage, "impact");
    assert.equal(fx.frame, 0);
    assert.equal(hit.sound, "hit_blast");
    near(hit.t, 16 / 24);
    near(fx.frozen, hit.freeze);
    assert.deepEqual([fx.x, fx.y], to);
  }, onEnd() { ends++; }
});
assert.equal(shot.stage, "cast");
assert.equal(shot.flip, true);
near(shot.release, 6 / 24);
near(shot.arrival, 16 / 24);
shot.update(0.25);
assert.equal(shot.stage, "travel");
near(shot.x, 120);
shot.update(0.375);
near(shot.x, 48);
assert.equal(shot.frame, 3); // nine frames into a six-frame loop
assert.equal(hits, 0);
shot.update(1 / 24 + 0.03);
near(shot.frozen, 0.05);
shot.update(0.54);
assert.equal(shot.done, false);
shot.update(0.02);
shot.update(1);
assert.equal(shot.done, true);
assert.equal(hits, 1);
assert.equal(ends, 1);

for (const step of [1 / 60, 0.041, 0.6]) {
  const fx = createProjectile(asset, { from: [0, 0], to: [57.6, 76.8], scale: 2 });
  near(fx.arrival, 0.5);
  for (let t = 0; t < 0.6; t += step) fx.update(Math.min(step, 0.6 - t));
  assert.equal(fx.stage, "impact");
  near(fx.x, 57.6);
  near(fx.y, 76.8);
  near(fx.frozen, 0);
  assert.equal(fx.frame, 0);
}
const close = createProjectile(asset, { from, to: from });
close.update(close.release);
assert.equal(close.stage, "impact");
assert.equal(close.x, from[0]);
assert.throws(() => createProjectile(asset, { from, to, velocity: 0 }), /speed/);
console.log("ok projectile export and playback");
