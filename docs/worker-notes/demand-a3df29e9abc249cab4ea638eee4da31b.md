# Worker notes: TWOPH-REFACTORY-7 (fluidtwophasecgo.go, xll_abi.h, replay.c)

Plan: clear the listed lint v1 findings (go gocritic 23, gcc -Werror 1 each in xll_abi.h and replay.c)
with behaviour unchanged, then lower tools/lint/baseline.txt for those files and keep tools/gate.sh green.
First: read AGENTS.md, baseline.txt, and how gate.sh runs gcc and gocritic.

- started: reading AGENTS.md, baseline, gate lint commands.
- go/cgo: 22 paramTypeCombine sites fixed (same types, no signature change); go vet, go test ./cgo and golangci-lint (repo config) pass. Remaining 2 gocritic uncheckedInlineErr hits are cgo-position false positives (garbled names).
- xll_abi.h: clean under the gate's mingw v1 flags; native gcc only hits the intended #error Windows guard, kept.
- replay.c: orphan copy of harness.c, not compiled alone or by the gate; fix needs a deletion or a harness.c change -> NEEDS_OWNER.json.
- last: stopping with an owner question; baseline.txt has no lines for these files.
