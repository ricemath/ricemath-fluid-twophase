I will inspect the pinned base workflow and C test layout to find the current platform coverage gap.
I will update each platform job to run the complete C package test set and add a regression check for workflow coverage.
I will run the focused regression check and the native C package command with a fresh target directory.
The workflow now builds and tests the C package in native, musl and emulated jobs; the coverage test discovers Rust test files and rejects a workflow with those commands removed.
A first formatting check found one extra blank line. The fresh-target native build and test is compiling now; next I will format and inspect the focused test results.
