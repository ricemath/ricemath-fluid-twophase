Will inspect the existing gate and repository rules, then require its declared tools and targets.
Will add isolated prerequisite and workflow pinning regression cases, preserving repository-file guards.
Will update only authorized old optional-tool assertions if needed, then run focused tests and the full gate.
Existing prerequisite suite passes all 49 cases; found the remaining Excel test still asserts optional-tool skips. Running that failure before updating only its required-tool expectations.
