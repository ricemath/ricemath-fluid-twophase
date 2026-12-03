I will fix the reported replay-test type and style findings without changing replay behavior.
I will inspect the repository plan and the existing test before editing.
I will run the focused Python checks and the declared project gate.
The launcher owns commits; all work will remain as files in this checkout.
Added ReplayRow field types; dictionary unions lost TypedDict information, so mutation checks now use typed copies. Ruff, format, Pyright and Refurb pass; running the Python suite against regenerated native results next.
Focused Python suite passed: 118 tests in 0.85 seconds, including native replay and missing-variable failure. Starting tools/gate.sh; no replay behavior changes were needed.
Reference stream contains 8,406 rows (END 8406); replay test remains below 400 lines. Gate has passed fixture checks, formatting, Clippy and lint-standard self-tests and is running C checks.
