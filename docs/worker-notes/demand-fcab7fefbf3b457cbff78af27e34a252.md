Plan: add capi/build.rs (SONAME/install_name), Linux SONAME test in capi/tests/, workflow checks in c-release.yml, docs+changelog line. Run only focused tests, not full gate.
12:09 build.rs, soname test, workflow steps, c-api.md line, CHANGELOG Unreleased line next. focused tests only.
12:10 edits done (build.rs, soname test, workflow, docs, changelog). running focused tests.
12:10 cdylib not built by cargo test; test now runs cargo build --lib itself. retrying.
