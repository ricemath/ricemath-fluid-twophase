# Worker notes demand-897cdfbacc5b45dd935f41edaf17b7e9

Plan: the gate is red in the python/pyo3 step: "no matching package named indoc" in offline mode.
Reproduce the pyo3 gate step commands one at a time, find which command resolves deps
against the crates.io index (offline) and fails, fix the cause in python/pyo3 (lock/manifest), rerun.
- start: reproduce pyo3 steps.
- cause: local cargo cache has pyo3 0.30.1, not 0.27.1/indoc/unindent. Pinned pyo3 =0.30.1, lock refreshed offline; pyo3 clippy clean, fmt clean.
- next: full tools/gate.sh run (maturin build + pyo3 pytest).
