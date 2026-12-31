I will resolve the retained C number-forms package-test failure in the existing implementation.
First I will read the repository plan and rules, then inspect the failing coverage test and package checks.
I will preserve the number-form behavior and use focused tests through mw-test where available.
The full gate is reserved for merge testing by the run instructions.
The failing test invokes a repository-only generator from the published Rust package, which has no tools/ or capi/. I will skip this check only when the C binding sources are absent; checkout coverage remains mandatory.
The test now skips only when capi/ is absent, as in the Rust archive. mw-test's automatic Python selection selected unrelated files, so focused Rust runs use --full to preserve the explicit test list. The package archive was built successfully for an isolated regression check.
