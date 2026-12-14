Will update the Go module path and make its tests work from a module-only copy.
Will preserve the generated fixture bytes and keep repository checks strict in the gate.
Will add the explicit C API build tag and verify focused Go checks before the full gate.
Updated imports, build tags, fixture copies and repository helpers; the new module assertion failed against the old declaration as expected.
Focused pure Go tests and vet ran; added regression coverage for missing repository files/directories and mismatched fixture copies.
Go regression tests pass. Lint found subprocess warnings; used stdin for the gate fragment and documented the current-test-binary exception. Lint caches need a writable temporary location.
Tagged lint checks pass with writable caches. The full gate stopped in the existing Rust lint self-test; the archive command also returned a non-tar stream. Investigating environment behavior before rerunning.
The lint self-test rejected the new suppression because all exceptions need a protected baseline change. Removed the exception by using a fixed go-test subprocess command instead.
Lint self-test now passes with no new lint exceptions. The launcher git shim corrupts binary archive output; the system git produces a valid archive. Rerunning the full gate with system git selected through PATH and writable caches.
Focused helper tests and tagged golangci-lint pass without exceptions. The full gate has passed Rust tests and reached no_std checks; standalone archive verification is running.
The module-only archive passes list/build/vet/tidy and all tests: 62 passed, 12 repository-only skips. It also builds with cgo enabled without the C API tag. Full gate verification continues.
