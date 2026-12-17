# X39: search for missing functions (flow-pattern maps, Beggs-Brill and others)

Search method: each name searched in `src/`, `spec/`, `PLAN.md` and `PROVENANCE.md` (case-insensitive).
No function of the six groups exists in `src/`. `PLAN.md` line 64 lists them as "Not in 0.1".

- Taitel-Dukler map: not built in this task. No hit in `src/`. Blocked, see below.
- Baker map (coordinates only): not built in this task. No hit in `src/`. No Baker regime lookup is to be written (no licensed source for the region boundaries; owner decision 107fa514 as given in the task text; that id is not recorded in this repository). Blocked, see below.
- Beggs-Brill: not built in this task. No hit in `src/`. Blocked, see below.
- Thom (table-based): left out. `PLAN.md` line 64: table-based methods are not in 0.1, and no table with a clear licence is on the machine.
- Boiling and condensation heat transfer: left out. `PLAN.md` lines 64-65: not in 0.1.
- Critical (choked) flow and two-phase fittings: left out. `PLAN.md` lines 64-65: not in 0.1.

## Blocked

1. `AGENTS.md` section 3.1: a function row adds nothing to `src/lib.rs`, so a new public module cannot be registered.
2. `AGENTS.md` section 2: fixtures come only from `tools/oracle` generators, and a row may not change `tools/` or `tests/fixtures/`. The mpmath reference values of the task cannot be made in this row.
3. `AGENTS.md` section 4: the papers (Taitel and Dukler 1976, Baker 1954, Beggs and Brill 1973) are not on this offline machine. No equation or locator may be written from memory.
