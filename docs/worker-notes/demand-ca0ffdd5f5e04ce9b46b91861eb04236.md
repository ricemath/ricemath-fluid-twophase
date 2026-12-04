Implement the MATLAB/Octave documentation and temporary package build/install workflow.
Keep changes within the seven named task files plus this required worker note.
First inspect bindings and gate, then add failing tests, implementation, and checked example.
Run focused Octave tests and the declared full gate; leave git writes to the launcher.
- 2026-12-04T12:25:02Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-ca0ffdd5f5e04ce9b46b91861eb04236.md.
Added documentation and isolated package tests before implementation; initial shell write failed quoting and was replaced by apply_patch.
Both new tests fail on missing task implementation. Added package staging, metadata, and example; fixing cleanup isolation before install tests.
Added full API documentation, checked example output, and README bullet. Read installed Octave package manual; focused tests now exercise temporary installation.
Focused documentation tests pass 2/2, package install/load test passes 1/1, and all new MATLAB lint checks pass. Added archive metadata, licences, INDEX, and checkout-write rejection coverage.
Extended package tests pass 2/2, including metadata/licence/INDEX checks and refusal to create output inside checkout. Full gate has passed initial lint steps and is running Rust tests.
README comparison confirms exactly one added MATLAB bullet. Rust default/no_std tests, doctests, documentation, C smoke, and early gate checks pass; waiting for language-binding checks.
Full gate stopped at Go staticcheck because its default home cache is read-only. Rerunning the same gate with XDG_CACHE_HOME, GOCACHE, and GOLANGCI_LINT_CACHE under the writable temporary directory.
Package code and tests total fewer than 400 lines. Focused tests and lint are green; cache-adjusted full gate is running. No protected source or fixture paths were edited.
Cache-adjusted gate has passed the repeated Rust/C checks and is rebuilding Go analysis caches. All requested files are written and focused Octave tests remain green.
Go staticcheck/golangci report zero issues; Go race tests and benchmark smoke checks pass. Full gate is running cross builds before the MATLAB and other binding stages.
Go cross builds and WebAssembly replay pass (8406 rows); Python binding tests pass (121). Gate continues through Perl and MATLAB checks.
Full MATLAB gate passes: documentation 2/2, package 2/2, existing tests, and 8406-row replay with zero differences; MATLAB build/tests took 23 seconds. Excel passes; final XLL checks are running.
Final gate stopped in Wine because /run/user/1001/wine is read-only. Rerunning with a private writable XDG_RUNTIME_DIR as well as temporary caches; no source changes.
The final rerun uses writable temporary cache and runtime directories. Requested MATLAB tests already pass; waiting for the complete gate including Wine.
Final rerun again passes all MATLAB tests and 8406 replay rows; MATLAB build/tests took 17 seconds. Only final Excel/XLL gate completion remains.
The gate passes every stage through XLL compilation/lint, then Wine still uses read-only /run/user/1001/wine despite XDG_RUNTIME_DIR override. Checking the gate invocation for a supported environment fix.
Final: all seven requested files are complete; README adds exactly one bullet. Documentation/package tests pass 4/4, MATLAB lint passes, all 8406 replay rows match, and the MATLAB gate finishes in 17 seconds. Full gate cannot reach GATE GREEN on this host because the XLL Wine harness requires read-only /run/user/1001/wine; compilation and lint pass. No protected paths were changed to bypass it. Git writes remain with the launcher.
