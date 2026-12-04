Will inspect the merged XLL work and repository rules, then finish the scoped UDF and replay changes.
Will write failing harness coverage before implementation changes and preserve the existing ABI and gate.
Will run focused XLL checks and tools/gate.sh, recording failures and the replay count.
Inherited all 47 UDF rows and replay implementation; checking registration coverage, stream rejection, and the full gate before choosing fixes.
Initial gate stopped at an inherited lint exception absent from the fixed baseline; testing an exception-free integration. Windows Rust target is missing, so the Wine build cannot yet run.
Clang-tidy confirms replay.c inclusion needs its existing narrow exception. The immutable gate compiles only harness.c, so the required baseline entry is the scoped blocker; no lint rule will be weakened.
Focused mingw -Werror syntax checks passed. Native result generation produced 4,203 f64 and 4,203 f32 rows (END 8406); this is generated stream coverage, not a completed Wine replay.
Cppcheck passed. The full gate also fails the lint-standard repository self-test with the inherited exception present; without it clang-tidy rejects the C include. No permitted source-only fix preserves the required replay.c and fixed gate.
Stopped for owner scope decision in NEEDS_OWNER.json; recommend the one-line baseline count. All inherited source files remain unchanged. Wine replay remains unrun because the Windows Rust target is absent.
