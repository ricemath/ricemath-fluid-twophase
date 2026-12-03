I will fix the reported replay-test type and style findings without changing replay behavior.
I will inspect the repository plan and the existing test before editing.
I will run the focused Python checks and the declared project gate.
The launcher owns commits; all work will remain as files in this checkout.
Added ReplayRow field types; dictionary unions lost TypedDict information, so mutation checks now use typed copies. Ruff, format, Pyright and Refurb pass; running the Python suite against regenerated native results next.
