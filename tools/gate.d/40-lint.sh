# Gate step of TWOPH-LINT-SCRIPT-FOR-EACH-LANGUAGE: one lint script for the languages other than Rust and Python.
step "lint of the other languages (tools/lint.sh)"
sh tools/lint.sh --all
