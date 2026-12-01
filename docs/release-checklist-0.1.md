# Release checklist 0.1.0 (owner)

Nothing is published. The factory does not publish, push or tag. These steps are for the owner.

## Steps for the first publish

1. Decide the open decisions below.
2. Remove `publish = false` (and its comment) from `Cargo.toml`.
3. Run `tools/gate.sh`; the last line must be `GATE GREEN`. Commit the change.
4. Run `cargo package --offline --locked --list` and compare it with the list below.
5. Run `cargo publish --dry-run`.
6. Run `cargo publish`.
7. Tag the published commit `v0.1.0`.

## Package file list

**This is not the output of `cargo package`.** The command
`cargo package --offline --locked --list --allow-dirty` needed a permission approval in the authoring
session and was not run. The list below was made by hand from `git ls-files` (`Cargo.toml` has no
`include` or `exclude`), plus this file and the files that Cargo adds. Step 4 gives the real list.

- `.cargo_vcs_info.json` (added by Cargo)
- `.cargo/config.toml`
- `.gitignore`
- `AGENTS.md`
- `CHANGELOG.md`
- `CITATION.cff`
- `CLAUDE.md`
- `Cargo.lock`
- `Cargo.toml`
- `Cargo.toml.orig` (added by Cargo)
- `LICENSE-APACHE`
- `LICENSE-MIT`
- `NOTICE`
- `PLAN.md`
- `PROVENANCE.md`
- `README.md`
- `deny.toml`
- `docs/release-checklist-0.1.md`
- `docs/validation-report.json`
- `docs/worker-notes/` (session notes, if they are still in the tree)
- `examples/validation_report.rs`
- `rust-toolchain.toml`
- `spec/basic.yaml`
- `spec/chisholm.yaml`
- `spec/flow.yaml`
- `spec/friedel.yaml`
- `spec/gradient.yaml`
- `spec/separated.yaml`
- `spec/void_drift.yaml`
- `spec/void_slip.yaml`
- `src/basic.rs`
- `src/chisholm.rs`
- `src/error.rs`
- `src/float.rs`
- `src/flow.rs`
- `src/friedel.rs`
- `src/gradient.rs`
- `src/lib.rs`
- `src/phases.rs`
- `src/separated.rs`
- `src/void_drift.rs`
- `src/void_slip.rs`
- `tests/basic.rs`
- `tests/chisholm.rs`
- `tests/common/mod.rs`
- `tests/fixtures.rs`
- `tests/fixtures/MANIFEST`
- `tests/fixtures/values.tsv`
- `tests/fixtures/values_f32.tsv`
- `tests/flow.rs`
- `tests/friedel.rs`
- `tests/gradient.rs`
- `tests/replay_guard.rs`
- `tests/separated.rs`
- `tests/void_drift.rs`
- `tests/void_slip.rs`
- `tools/check_fixtures.py`
- `tools/check_specs.py`
- `tools/gate.sh`
- `tools/lint/baseline.txt`
- `tools/lint/check_lints.py`
- `tools/lint/clang-tidy.yaml`
- `tools/lint/clippy.toml`
- `tools/lint/ruff-baseline.toml`
- `tools/lint/ruff.toml`
- `tools/lint/tsconfig.lint.json`
- `tools/oracle/README.md`
- `tools/oracle/formulas.py`
- `tools/oracle/gen_fixtures.py`
- `tools/oracle/mirror.py`

By this list, `tests/fixtures/` and `tools/` are both in the package (to be confirmed by step 4). The
fixture files are about 1.3 MB on disk (uncompressed). The owner decides if the package holds them.

## Owner decisions

- Unchecked ranges (`PLAN.md`, design point C4): no correlation range is checked in 0.1. The published
  ranges were not read; a value outside them is extrapolated.
- Unchecked coefficients (design point C8): the coefficients are the commonly quoted forms; no paper was
  read.
- Friedel and `fluids` (adjustment 3): `fluids.Friedel` gives values about 0.3 % away from the form used
  here. The cause is not known.
- Package content: keep or exclude `tests/fixtures/` and `tools/`; also `CLAUDE.md`, `AGENTS.md` and
  `docs/worker-notes/`.
- `PLAN.md` lists its other adjustments to the plan row as owner choices to confirm.

## Open points

From `PLAN.md`, "Not measured or not done in the seed", still open:

- The coefficients of design point C8 are not checked against a paper; Friedel disagrees with `fluids`.
- No comparison with measured void fractions or pressure drops.
- The MSRV (1.85) is declared and kept by clippy's `incompatible_msrv` lint; no 1.85 toolchain build.
- No CI workflow file (an owner step). No C ABI, WebAssembly or other language binding.
- Speed is not measured.

The first point of that section (no crate code met the stub tolerances) is closed: the functions exist
and the gate replays their fixtures.
