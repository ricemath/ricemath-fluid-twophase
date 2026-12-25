# Worker notes: TWOPH-TESTS-PASS-WITHOUT-OTHER-PROGRAMS
- Plan: add tests/tool_present/mod.rs helper, gate each test that starts cc/bash/python3 with tool_present, export RICEMATH_REPO_TESTS=1 in tools/gate.sh.
- Retained review failures: gate exit 101, clippy eprintln/expect, missing Cargo.toml in gate path, measured_c build errors in capi tests.
- Not running the whole gate (time limit); running focused tests only.
