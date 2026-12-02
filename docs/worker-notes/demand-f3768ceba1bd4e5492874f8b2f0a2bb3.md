Implement the assigned C ABI workspace crate and its status/pointer contract.
Read the repository plan and rules before changing implementation files.
Write unit tests first, verify the missing-crate failure, then implement thin wrappers.
Run focused Rust tests and the declared gate; leave git writes to the launcher.
Tests written first: focused command failed because capi did not exist. Added workspace metadata and the thin C boundary; next compile and lint.
Focused f64/f32 tests pass. Clippy identified const MSRV and test safety-comment issues; replaced newer const API and clarified the comments before the full gate.
Workspace clippy passes without lint exceptions. Gate fixture/spec/lint checks and workspace tests pass; gate is now checking core no_std, docs, and firmware. Also checking capi no_std on the installed firmware target.
Gate finished GATE GREEN; capi no_std firmware build passed (unsupported cdylib output omitted by Cargo). Final diff stays within named metadata edits; reducing assertion repetition to keep the row within 400 added lines.
Implementation and required tests are complete; final checks cover unchanged metadata scope, 400-line limit, focused tests, clippy, and the full gate. No manual git writes or publishing.
Final gate exited 0 with GATE GREEN; all capi tests pass, metadata diffs are exact, and the complete row adds 400 lines across three new files. Ready for launcher handoff.
