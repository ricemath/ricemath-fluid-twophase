# Worker notes: demand-897cdfbacc5b45dd935f41edaf17b7e9

Gate red: maturin wheel holds `_native_pyo3/_native_pyo3.abi3.so`, gate wants `pyrmfluidtwophase/_native_pyo3.*`.
Cause: pure-Rust layout ignores the dotted module-name; no python-source with package `pyrmfluidtwophase`.
Plan: set `python-source = ".."` in python/pyo3/pyproject.toml (mixed layout), rebuild, run gate.
- Edited pyproject.toml; next: run maturin build and the gate.
- 2026-12-07T20:51:58Z launcher: no commit for 60 s; 120 s elapsed. Files changed so far: docs/worker-notes/demand-897cdfbacc5b45dd935f41edaf17b7e9.md, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, python/pyo3/pyproject.toml, python/pyo3/src/lib.rs.
- Ran tools/gate.sh: GATE GREEN (the wheel now holds pyrmfluidtwophase/_native_pyo3.abi3.so; the pyo3 pytest passed). Done.
