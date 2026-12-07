# Worker notes: TWOPH-PYTHON-PYO3-PYRMFLUIDTWOPHASE-1

Plan: new cargo package python/pyo3 (cdylib, pyo3 abi3-py311, module pyrmfluidtwophase._native_pyo3),
exception classes mirroring python/pyrmfluidtwophase/_errors.py, a root workspace exclude, a gate step
that builds with maturin and runs the tests. pyo3 0.27.1 and 0.30.1 are in the offline cargo cache;
maturin is installed; pytest-bdd is NOT installed, so the feature file documents the scenarios and
python/tests/test_bdd_pyo3_errors.py proves each one as a plain pytest test named after the scenario.
- read gate.sh, Cargo.toml, _errors.py; next: read capi status mapping.
- built python/pyo3 (pyo3 0.27.1 offline), clippy -D warnings and fmt clean; ruff check/format clean on python/.
- tests and gate pyo3 step written; maturin and python3 runs need approval in this session, so the pytest file and the gate step were NOT run here.
- last: next run must execute tools/gate.sh (step "Python: pyo3 ...") to prove the six scenarios.
