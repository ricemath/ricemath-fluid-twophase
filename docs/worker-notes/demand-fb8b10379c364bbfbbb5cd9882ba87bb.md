# demand-fb8b10379c364bbfbbb5cd9882ba87bb
Task TWOPH-SVERIF-FIX-R2-4: add property tests for SKIPPED D4 statements in tests/sverif.rs and update docs/sverif/report.md.
Plan: read report D4 section, read tests/sverif.rs, write tests, run cargo test --test sverif, then gate.
- read report, dod, tests; writing new tests D4.1-D4.17 in tests/sverif.rs
- 3 fails were conditioning at ratio 1600 and open alpha domain; fixed bounds, rerun
- report updated; running tools/gate.sh
