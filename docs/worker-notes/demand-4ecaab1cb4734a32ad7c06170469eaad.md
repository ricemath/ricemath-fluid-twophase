Plan: add Ada packages Gradient and Separated (generic over Real and Phases) under ada/src.
Then add Part6_Tests (fixture replay f32/f64 plus ported unit tests) and register it in test_runner.
Follow the Rust order of checks and the Go port; logs come from Float_Helpers (Ln in Long_Float for Gronnerud).
Step 1: wrote the four package files.
- 2026-12-15T11:12:45Z launcher: no commit for 60 s; 241 s elapsed. Files changed so far: ada/src/ricemath_fluid_twophase-gradient.adb, ada/src/ricemath_fluid_twophase-gradient.ads, ada/src/ricemath_fluid_twophase-separated.adb, ada/src/ricemath_fluid_twophase-separated.ads, ada/tests/src/part6_tests.adb, ada/tests/src/part6_tests.ads, ada/tests/src/test_runner.adb, docs/worker-notes/demand-4ecaab1cb4734a32ad7c06170469eaad.md.
