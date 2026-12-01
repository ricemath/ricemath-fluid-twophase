Plan: write 4-6 how-to pages in docs/guide/ for the first README task groups, using file names README links.
Why: task TWOPH-DOCS-HOW-TO-GUIDES-PART-1; numbers only from spec/ and validation report; each rust block gets a test in tests/doc_examples.rs.
- turn 2: reading README, specs.
- Added one test per block, ran them, copied printed values into 4 pages; added a page/test match check.
- A heredoc command was refused; used Edit/Write instead. cargo is at ~/.cargo/bin.
- Gate failed once (clippy similar_names), renamed variables; tools/gate.sh then ended GATE GREEN.
- Left for the owner: README still says the guide pages are not present (README is outside this row's files).
- Last line: work complete; committing.
