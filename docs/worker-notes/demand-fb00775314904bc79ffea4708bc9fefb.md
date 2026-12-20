Removed the NOLINT in excel-xll/tests/harness.c by renaming the included test file docs.c to docs.h (git mv) and updating the one mention in docs/excel-xll.md.
Baseline line for harness.c removed. check_lints, clang-tidy, cppcheck and a mingw syntax check pass. The full gate (wine) was not run here.
