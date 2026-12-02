Review the existing Go documentation changes and the 400-line budget finding.
Reduce duplication within the authorized example and documentation files while preserving behavior.
Run focused Go checks and tools/gate.sh; record verification and remaining limitations.
Reflowed the document and simplified marked-example extraction; rerunning Go tests from go/ after correcting the working directory.
Focused race tests passed; reducing parser boilerplate further while retaining all five examples and both document tests.
Reduced the task files to 387 lines including the README addition; full gate is running, with output-mutation validation next.
Output mutation failed at the expected document line and was restored. Gate reached Go lint but staticcheck cache was read-only; rerunning with a writable temporary cache.
Completed: focused race tests pass; output mutation names the changed line; full gate with temporary XDG_CACHE_HOME ends GATE GREEN; task files plus notes remain below 400 lines.
