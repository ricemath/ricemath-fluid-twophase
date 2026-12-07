# Worker notes: TWOPH-REFACTORY-7 (fluidtwophasecgo.go, xll_abi.h, replay.c)

Plan: clear the listed lint v1 findings (go gocritic 23, gcc -Werror 1 each in xll_abi.h and replay.c)
with behaviour unchanged, then lower tools/lint/baseline.txt for those files and keep tools/gate.sh green.
First: read AGENTS.md, baseline.txt, and how gate.sh runs gcc and gocritic.

- started: reading AGENTS.md, baseline, gate lint commands.
