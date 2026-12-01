Will document the 14 requested public functions using crate specs and current implementations.
Keep signatures, behavior, fixtures, and tests unchanged; add runnable rustdoc examples.
Check intra-doc links, run focused doctests, then run the declared project gate.
Checked specs and implementations; CodeGraph index contains no symbols, so used direct source reads.
Added all 14 documentation blocks with SI units, domain/error details, root-path doctests, and related links; running focused checks next.
Focused doctests: 38 passed. Full tools/gate.sh passed with GATE GREEN, including no_std and rustdoc warnings denied.
Final review: all 14 requested functions have ordered sections, Usage stays within eight lines, and source changes are rustdoc only; no signatures, behavior, tests, or fixtures changed.
