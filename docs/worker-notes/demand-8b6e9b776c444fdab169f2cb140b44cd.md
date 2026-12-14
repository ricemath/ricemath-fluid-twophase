Will update the Go module path and make its tests work from a module-only copy.
Will preserve the generated fixture bytes and keep repository checks strict in the gate.
Will add the explicit C API build tag and verify focused Go checks before the full gate.
Updated imports, build tags, fixture copies and repository helpers; the new module assertion failed against the old declaration as expected.
Focused pure Go tests and vet ran; added regression coverage for missing repository files/directories and mismatched fixture copies.
Go regression tests pass. Lint found subprocess warnings; used stdin for the gate fragment and documented the current-test-binary exception. Lint caches need a writable temporary location.
