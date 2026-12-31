Plan: add tools/lint.sh (given text, paths fixed for this repo), gate.d step 40-lint.sh (--all), test tests/lint_script.rs, changelog file.
Gate lint commands stay in the gate (no time to move them safely).
Done: script, gate.d/40-lint.sh, tests/lint_script.rs, changelog; lint --all findings fixed (ada exempt, excel path). Gate lint commands not moved out of gate.sh.
