Will update the release workflow to use the organization registry token within the publish step.
Will strengthen the release-workflow checker and prove misplaced tokens fail before changing the workflow.
Will preserve all other workflow checks and run the focused Node test plus tools/gate.sh.
The merged change already supplies the requested token workflow and negative tests; a new cross-job regression failed as expected, and the checker now bounds each job separately. Next run all prerequisite tests and the gate.
All 60 prerequisite tests pass, including existing job-level/second-step token rejection and the new different-job regression; the full offline gate is progressing through repository checks.
The gate passed Rust clippy and C, JavaScript, Python, and shell lint checks; Rust tests are running, with no failures reported. The release workflow itself already matches the owner-required form.
Default-feature Rust tests and fixture validation completed successfully; the gate is now testing no_std mode. No further source edits are needed.
Rust tests continue to pass in no_std mode; waiting for the remaining cross-target and binding checks in the full gate.
The gate passed Rust/no_std tests, rustdoc, microcontroller builds, and C smoke/replay checks (8,546 fixture rows); Go checks are next.
The gate stopped in staticcheck because its default cache is read-only. Rerunning the unchanged gate with XDG_CACHE_HOME under target/ so tool caches are writable; no project setting is changed.
The gate rerun passed prerequisite tests and lints again and is progressing through cached Rust tests, using only an invocation-local writable cache override.
The rerun reached Go staticcheck with writable cache storage after repeating Rust, rustdoc, microcontroller, and C checks successfully.
Go lint (0 issues), race tests, benchmarks, and cross builds passed. The gate then stopped at git archive piped into tar; investigating the sandbox Git archive capability without changing the gate.
Confirmed the Git shim alters binary archive output, while /usr/bin/git archive produces a valid tar. Rerunning the full gate with a shell-local function selecting /usr/bin/git for archive only, plus writable caches; repository configuration stays unchanged.
The third full-gate invocation is progressing through cached Rust tests with both environment workarounds active; all focused tests remain green and no source changes followed them.
Both environment workarounds succeeded: Go standalone archive tests passed, and WebAssembly replay verified 8,546 rows and 940 fresh points. Continuing through the remaining bindings.
The gate next stopped at npm pack because ~/.npm is read-only. Adding an invocation-local npm_config_cache under target/ and repeating the full gate; no source/test failure is involved.
- 2026-12-15T02:27:01Z launcher: no commit for 60 s; 766 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, docs/worker-notes/demand-7accc749d38949e9a1eaed5e012542ba.md.
The fourth full-gate run passed the repeated prerequisite/lint/Rust checks and reached C validation, now with writable npm and XDG caches and valid binary Git archive output.
Wasm package examples now pass with the npm cache override; Python ctypes checks passed (137 tests, 5 skipped) and 940 fresh-point checks passed. The gate is building pyo3 next.
The pyo3 wheel built successfully; 232 pyo3 tests and both fresh-environment wheel suites passed. Perl syntax and lint checks are progressing.
Perl passed 34,854 checks and its standalone package test; MATLAB/Octave passed generation, lint, package checks, and an 8,546-row replay. Excel and XLL remain.
Excel passed all 37 tests and its build; XLL cross-build and lint passed. The final Wine harness could not create its server under read-only /run/user/1000. Retrying with a private writable XDG_RUNTIME_DIR under target/ in addition to the prior environment overrides.
The final retry is progressing through cached checks with a private Wine runtime directory; the prior run reached the final harness without any code/test failure.
- 2026-12-15T02:33:05Z launcher: no commit for 60 s; 1131 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, docs/worker-notes/demand-7accc749d38949e9a1eaed5e012542ba.md.
The retry has passed Go, wasm, and ctypes validation again and reached cached pyo3 checks. Source edits remain limited to the release-workflow checker and its regression test.
Pyo3 (232 tests), fresh wheel checks, and Perl (34,854 checks) passed again; waiting for MATLAB, Excel, and final Wine harness verification.
MATLAB/Octave checks and the 8,546-row replay passed again; the gate reached Excel and will then exercise the Wine harness with the private runtime directory.
Final: all requested workflow behavior is present, and the checker now rejects a publish command/token moved into a different job; all 60 focused prerequisite tests pass. Full gate passed every stage before the final XLL Wine harness, which remains blocked because Wine insists on creating /run/user/1000/wine/server-802-15c1a65 on a read-only filesystem even with XDG_RUNTIME_DIR redirected. No GATE GREEN was observed. No publishing, Git writes, or protected-path edits were performed; the launcher must rerun the final harness in an environment with writable Wine runtime storage.
