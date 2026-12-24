# Notes demand-aa599ed2
- Plan: replace .github/workflows/release.yml with given text; fix docs mentioning gate in release.yml or CARGO_REGISTRY_TOKEN; run tools/gate.sh.
- release.yml rewritten. Next: update checkReleaseWorkflow in gate-prerequisites.mjs (gate runs it via node --test).
- mjs checkReleaseWorkflow updated; running node test then gate
- node test passes after fixing step regex; running tools/gate.sh
