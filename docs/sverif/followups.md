KEY_TAIL: SVERIF-FIX-1-GO-CGO-MISSING-FUNCTIONS
TITLE: Fluidtwophase SVERIF fix 1: add the 16 missing functions to the Go cgo binding
SIZE: m
DEPENDS_ON: none
TEXT: Finding F1 (D5.8). go/cgo/fluidtwophasecgo.go lacks 16 of the 47 functions (list in docs/sverif/report.md). Add each one with its f64 and f32 form and a replay test over tests/fixtures/ and tests/data/. Turns on the ignored test `cgo_exposes_every_function` in tests/sverif.rs (remove its `#[ignore]`). Files it may change: go/cgo/, tests/sverif.rs. Pass when: `cargo test --offline --test sverif -- --ignored` passes and `tools/gate.sh` exits 0 with last line GATE GREEN.
CRITERIA:
1. Given go/cgo, when `go test ./...` runs in go/cgo, then each of the 47 functions has a replay over the fixtures in float64 and float32.
2. Given the ignored test `cgo_exposes_every_function`, when its ignore is removed and `cargo test --offline --test sverif` runs, then it passes.
3. Given a bad quality x (NaN), when each new cgo function is called, then it returns an error that matches `ErrInvalidInput`.

KEY_TAIL: SVERIF-FIX-2-ROOT-EXPORTS-AND-DOCS
TITLE: Fluidtwophase SVERIF fix 2: root re-exports, PLAN.md and dod.md count mismatches
SIZE: m
DEPENDS_ON: none
TEXT: Findings F2 (D1.4, D3.11) and F3 (D1.5) and F4 (SKIPPED statements). Re-export the 16 module-only functions at the crate root, or state their module paths in the crate docs. Align PLAN.md with the 47 functions (adjustment 4) and correct the D3.11 example and the spec count in docs/sverif/dod.md. Wire the gen_*.py oracles into tools/sverif/fresh_points.py and run the SKIPPED checks of docs/sverif/report.md that need no network. Files it may change: src/lib.rs, PLAN.md, docs/sverif/, tools/sverif/fresh_points.py, tests/sverif.rs. Pass when: `tools/gate.sh` exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given a one-line `use ricemath_fluid_twophase::<name>;` for each of the 47 names, when `cargo test --offline --test sverif` runs, then all compile.
2. Given docs/sverif/dod.md and PLAN.md, when read, then both state 14 spec files and 47 functions and list no function as not in 0.1 that a spec marks implemented.
3. Given tests/sverif/generated/fresh_points.tsv, when it is made again, then it has rows for all 47 functions and every row passes in f64 and f32.
