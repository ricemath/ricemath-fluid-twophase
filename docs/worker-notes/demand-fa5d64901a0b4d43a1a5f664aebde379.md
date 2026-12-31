I will inspect the worked examples test and related page checks to locate why packaged crate tests fail.
I will keep edits within the task scope and preserve package-test behavior.
I will run focused checks for changed files; full gate is excluded by the run instructions.
The repository test passed. The unpacked crate reproduced the reported failure before the fix mechanism was applied; package test now passes with a missing-folder skip.
Next I will check formatting, lint, and the final scoped diff.
Full doc_examples suite passed (63 tests); formatting and clippy checks passed. Cargo package test passed with the documented absent-folder guard.
Final check: confirm scoped changes and report gate limitation from session instructions.
