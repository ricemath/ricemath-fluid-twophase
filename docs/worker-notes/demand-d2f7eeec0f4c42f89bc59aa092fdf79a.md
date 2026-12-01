Repair the documentation checker function-count budget without changing its contract.
Inspect repository rules and the existing checker, then consolidate one helper.
Run checker self-tests and the configured gate; preserve all documentation checks.
The graph index has no symbols; inspected the checker and gate directly. Consolidate attached-doc parsing and heading extraction to remove one function.
Merged heading extraction into attached-doc parsing; removed one function. All eight documentation regression tests pass, and the checker accepts all 36 public functions. Running the full gate next.
Complete: removed one checker helper (five functions to four), preserving all eight regression scenarios. Full tools/gate.sh passed with final GATE GREEN, including rustdoc warnings-as-errors, no_std tests and the microcontroller build. No outstanding work.
