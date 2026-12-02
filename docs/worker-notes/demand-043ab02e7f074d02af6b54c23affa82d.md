I will inspect the repository plan and existing Go API before changing the four task files.
I will add checked examples and documentation checks first, then write the user document and README paragraph.
I will verify output-drift detection and run the declared gate, without changing the plan or generated fixtures.
The Go parity map contains all 47 functions. I am checking fixture placement and gate commands before adding the failing document tests.
Added the document checks before the document; the initial focused test is running. DriftFluxQuality has no values.tsv row, so its example uses the first valid flow_2.tsv row, matching the existing Go replay.
Both document tests failed as expected with the document absent. Added all five examples, the API and usage document, and exactly the requested README paragraph; focused race tests are running.
Formatting is applied and lint is running. The document explicitly records the alternate drift-quality fixture and includes the shared tolerance bounds and FMA rounding rule.
The first example build exposed goimports dropping the import whose path ends in /go; an explicit fluidtwophase alias fixes it. Redirected golangci-lint cache to writable /tmp and reran focused checks.
All five examples and both document tests pass under the race detector; golangci-lint reports zero issues. Changing the documented slip output made the test fail at docs/go.md:254 with actual and expected text, then the original document was restored. The full gate is running.
The full gate has passed fixture integrity, specs, formatting, lint checks and C analysis, and is now compiling the Rust tests. Final review is limited to verifying documented fixture names and scope.
Final review corrected the drift replay filename to drift_2.tsv; the Go acceleration functions are covered by property tests, so their data tables are not listed as Go replays. Rust workspace tests passed and the gate is testing no_std mode.
The gate passed Rust standard/no_std tests, rustdoc, microcontroller builds, C smoke checks and both C example link modes. It has reached the Go build, vet, formatting, lint, race and cross-build checks.
The first full gate stopped when staticcheck tried to write its cache outside the writable checkout. I will rerun the unchanged gate with XDG_CACHE_HOME in /tmp, keeping all tool caches writable without changing repository configuration.
With writable caches, staticcheck and golangci-lint passed, all Go race tests passed, and the gate reached the five target cross builds. The README change remains exactly the requested paragraph.
Finished: tools/gate.sh exited 0 with final line GATE GREEN, including all five Go cross builds. The requested documentation, five examples, two document tests and README paragraph are complete; the deliberate output-drift failure was verified and restored. No fixtures, implementation files or gate configuration were changed.
