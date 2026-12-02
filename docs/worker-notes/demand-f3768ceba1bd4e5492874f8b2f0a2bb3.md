Implement the assigned C ABI workspace crate and its status/pointer contract.
Read the repository plan and rules before changing implementation files.
Write unit tests first, verify the missing-crate failure, then implement thin wrappers.
Run focused Rust tests and the declared gate; leave git writes to the launcher.
Tests written first: focused command failed because capi did not exist. Added workspace metadata and the thin C boundary; next compile and lint.
Focused f64/f32 tests pass. Clippy identified const MSRV and test safety-comment issues; replaced newer const API and clarified the comments before the full gate.
