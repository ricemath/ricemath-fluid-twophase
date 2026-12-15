Plan: add Ada packages Gradient and Separated (generic over Real and Phases) under ada/src.
Then add Part6_Tests (fixture replay f32/f64 plus ported unit tests) and register it in test_runner.
Follow the Rust order of checks and the Go port; logs come from Float_Helpers (Ln in Long_Float for Gronnerud).
Step 1: wrote the four package files.
