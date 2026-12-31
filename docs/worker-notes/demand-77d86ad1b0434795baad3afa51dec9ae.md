Fix the reported Pyright error in tools/check_assistant.py without changing checker behavior.
Read the repository rules and inspect the existing checker and focused lint configuration.
Run focused type, lint, and assistant checks; leave the full gate to factory validation.
Reproduced the Pyright attribute-access error, then bound _asdict with getattr before calling it; no lint suppression was added.
Pyright reports zero errors and Ruff passes. All four assistant tests pass for both the checkout ctypes package and the installed pyo3 wheel.
Verified nested record, sequence and scalar conversion directly. Work complete; full gate deferred to factory validation as instructed.
