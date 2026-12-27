I will inspect the pinned base workflow and C test layout to find the current platform coverage gap.
I will update each platform job to run the complete C package test set and add a regression check for workflow coverage.
I will run the focused regression check and the native C package command with a fresh target directory.
The workflow now builds and tests the C package in native, musl and emulated jobs; the coverage test discovers Rust test files and rejects a workflow with those commands removed.
A first formatting check found one extra blank line. The fresh-target native build and test is compiling now; next I will format and inspect the focused test results.
The fresh-target C package build and full C package test suite passed, including measured_c, propagate_c, and the workflow coverage regression test; rustfmt and diff whitespace checks also passed.
I did not start release-ci.yml because this run is offline, and I did not run the full tools/gate.sh because its median runtime exceeds the session budget; the factory is responsible for the full gate.
Final: changes are complete and ready for the factory gate.
