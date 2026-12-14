Will update the Go module path and make its tests work from a module-only copy.
Will preserve the generated fixture bytes and keep repository checks strict in the gate.
Will add the explicit C API build tag and verify focused Go checks before the full gate.
Updated imports, build tags, fixture copies and repository helpers; the new module assertion failed against the old declaration as expected.
