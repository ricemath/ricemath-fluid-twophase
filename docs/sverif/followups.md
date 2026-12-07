KEY_TAIL: SVERIF-FIX-R4-1-DOC-SPEC-TEXT-MATCH
TITLE: Fluidtwophase SVERIF fix R4-1: function docs and specs agree on citation, range note and formula
SIZE: m
DEPENDS_ON: none
TEXT: Finding F4 of docs/sverif/report.md (open part of statement D6.4). No ignored test to turn on; `d6_4_docs_and_specs_name_the_same_functions` checks the names only. Add a check in tests/sverif.rs that, for each of the 47 functions, reads the `citations`, `range_note` and `formula:` fields of its spec/*.yaml file and the doc comment of the function in src/, and compares them after a stated normalisation (case, white space, notation of powers and subscripts). A difference that the normalisation cannot remove is a new finding with a known-case list; do not change src/ or spec/ in this row. Update the D6.4 row and F4 in docs/sverif/report.md.
Files it may change: tests/sverif.rs, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the 47 functions, when the new D6.4 check runs, then each function doc names the citation of its spec file.
2. Given the 47 functions, when the new D6.4 check runs, then each function doc states the range note of its spec file, or the function is in a known-case list that names a new finding.
3. Given the formula field of each spec, when it is compared with the doc after the stated normalisation, then they agree or the function is in a known-case list that names a new finding.
4. Given docs/sverif/report.md, when it is read, then D6.4 has no open part, or the open part names the new finding.

KEY_TAIL: SVERIF-FIX-R4-2-EXPECTED-VALUES-AND-OTHER-DOCS
TITLE: Fluidtwophase SVERIF fix R4-2: expected values of the function tests and the names in the excel, matlab and perl docs
SIZE: m
DEPENDS_ON: none
TEXT: Finding F4 of docs/sverif/report.md (open parts of statements D7.2 and D5.12). No ignored test to turn on; `d7_2_tests_replay_fixtures` checks only that each function test file uses tests/common/, and `binding_docs_name_47_functions` does not read docs/excel.md, docs/excel-xll.md, docs/matlab.md or docs/perl.md. Add a check in tests/sverif.rs that each function test file takes its expected values from a fixture file or from a stated route P (a comment that names the property or inverse pair), and never calls the function under test to make its own expected value. Add a check that each function name in the excel, matlab and perl docs is one of the 47 spec names (in the case rule of that doc). Update D7.2, D5.12 and F4 in docs/sverif/report.md.
Files it may change: tests/sverif.rs, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each function test file of tests/, when the new D7.2 check runs, then no expected value is made by a call of the function under test, except a stated route P.
2. Given docs/excel.md, docs/excel-xll.md, docs/matlab.md and docs/perl.md, when the new D5.12 check runs, then each function name they give is one of the 47 spec names.
3. Given `cargo test --offline --test sverif`, when it runs, then the new checks pass in under 5 seconds each.
4. Given docs/sverif/report.md, when it is read, then D7.2 and D5.12 have no open part, or the open part names a new finding.
