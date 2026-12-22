# Contributing

Issues and pull requests are welcome. All text in the repo is English; effect ids and file names
(`van_tien`, `phat_no_hoa_lien`) stay as they are.

## Setup

```
git config core.hooksPath .githooks                  # gitleaks on every commit (the repo is public)
bash plugins/beanfx/skills/beanfx/setup.sh           # builds the beanfx binary into .beanfx/bin (needs cargo)
```

## Where to edit

| change | place |
|---|---|
| the drawing kit, export and checks, sound, preview page, gate | `plugins/beanfx/skills/beanfx/kit/src/` (one Rust crate; `kit/API.md` lists the modules) |
| the skill and its knobs | `plugins/beanfx/skills/beanfx/` (`SKILL.md` is the short core every run loads; detail goes in `craft.md`, `light.md`, `caster.md`, `export.md`, `pixelfx.md`, `knobs/`) |
| eval cases | `plugins/beanfx/evals/<case>/` (`prompt.md`, `graders/`) |
| the browser runtime | `plugins/beanfx/skills/beanfx/runtime/beanfx.js`, then copy it to `docs/beanfx.js` and paste it into `tools/preview.html` between the RUNTIME START and RUNTIME END markers (`export ` removed); `cargo test` in `kit/` checks the copy |

Each draft keeps its own copy of the kit, so a kit fix does not change a
finished effect. To see which drafts are behind, and to move one to the current kit:

```
bash plugins/beanfx/skills/beanfx/setup.sh --kit-status
bash plugins/beanfx/skills/beanfx/setup.sh --draft <name> --refresh-kit   # then run the draft and compare its output
```

## Tests

```
(cd plugins/beanfx/skills/beanfx/kit && cargo test --locked)   # the crate's unit and integration tests
node plugins/beanfx/skills/beanfx/tests/test_runtime.mjs       # the browser runtime
claude plugin validate plugins/beanfx && claude plugin validate .
agy plugin validate --strict plugins/beanfx
# the skill end to end (spends tokens). The eval refuses a plugin folder that holds hard links, and cargo's
# kit/target has them, so run it on a copy. Each run gets a fresh home folder and cannot read ~/.rustup, so the
# draw cases (tag draw) pass only where cargo runs without a per-user toolchain (a system install); the
# brief-only case (tag brief) runs anywhere:
rsync -a --exclude target --exclude results plugins/beanfx /tmp/beanfx-eval/ && (cd /tmp/beanfx-eval/beanfx && \
  claude plugin eval . --tag brief --ablation none --allow-tools Bash Write Edit WebSearch WebFetch)
```

A kit change comes with a test in the matching module or in `kit/tests/`. Give each test a name that says what
should hold, and put values in the failure message.

Every change also shows before and after. `kit/tests/snapshot.rs` runs fixed effects through the runner and
compares a hash of every file it writes with `kit/tests/fixtures/snapshots/<case>.txt`, written by the kit before
the change:

- A change that should not alter output (speed, a refactor) passes the snapshots unchanged. For a new fast path,
  also test it against the slow path it replaces (the snapshots run every case at 1 and at 4 threads).
- A change that alters output on purpose re-blesses (`BEANFX_BLESS=1 cargo test --locked --test snapshot`), and
  the commit names the files that changed and why.
- A new feature adds a case, blessed on the commit that brings it, plus a test against what it should equal
  before the feature (the `variants` case: no variants and an identity variant both give the plain sheet).
- To bless a case on the old kit, run the test file in a `git worktree` of the commit before the change and copy
  the `.txt` over. CI runs the same tests under `cargo llvm-cov` and fails below
85 percent line coverage (`.github/workflows/tests.yml`).

## Media

Images and video are gitignored; only `docs/media/*.gif` and `docs/demo/*.png` are tracked, and every byte
committed there stays in the history. Keep a gif under 5 MB (fewer frames or a smaller scale before more colours),
add one only when a page links it, and remove one that nothing links any more. CI fails when `docs/` passes
8 MB. Other previews belong on the site.

## Releases

1. Move the "Unreleased" notes in `CHANGELOG.md` under a new `## <version>` heading.
2. Set the same version in `plugins/beanfx/plugin.json` and `plugins/beanfx/.claude-plugin/plugin.json`.
3. Merge to `main`, then `git tag v<version> && git push origin v<version>`. The release workflow checks the tag
   against `plugin.json` and publishes a GitHub release with that section of the changelog.
   Where tags cannot be pushed, run the release workflow by hand on `main` (Actions, release, Run workflow): it
   creates the tag `v<version>` from `plugin.json` on that commit and publishes the same release.
