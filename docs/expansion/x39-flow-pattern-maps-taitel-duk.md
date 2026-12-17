# X39: search for missing functions (flow-pattern maps, Beggs-Brill and others)

Search method: each name searched in `src/`, `spec/`, `PLAN.md` and `PROVENANCE.md` (case-insensitive).
No function of the six groups exists in `src/`. `PLAN.md` line 64 lists them as "Not in 0.1".

Owner decision on this row: accept the doc only. All six groups are left out for 0.1 per `PLAN.md` line 64.
The owner also accepted model-arithmetic reference tests and Baker as coordinates only, for a later row.
Nothing else is changed in this row (no `src/`, `tests/` or `tools/` change).

| Group | Status | Reason and evidence |
|---|---|---|
| Taitel-Dukler map | left out | No hit in `src/`. `PLAN.md` line 64: flow-pattern maps are not in 0.1. |
| Baker map | left out | No hit in `src/`. `PLAN.md` line 64. Only coordinates may be built later; no Baker regime lookup, because no licensed source for the region boundaries exists (owner decision 107fa514 as given in the task text; that id is not recorded in this repository). |
| Beggs-Brill | left out | No hit in `src/`. `PLAN.md` line 64. |
| Thom (table-based) | left out | `PLAN.md` line 64: table-based methods are not in 0.1; no table with a clear licence is available. |
| Boiling and condensation heat transfer | left out | `PLAN.md` lines 64-65: not in 0.1. |
| Critical (choked) flow and two-phase fittings | left out | `PLAN.md` lines 64-65: not in 0.1. |

Why a later build row needs more than this row can do: it must register a public module in `src/lib.rs`
(`AGENTS.md` section 3.1), get fixtures from `tools/oracle` generators (section 2), and read the papers
(section 4); none of these is possible in this row.
