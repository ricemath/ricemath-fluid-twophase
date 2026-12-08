# Worker notes demand-c8ff7a176eda4c0b9c6cee2cb21bfb8b
- Plan: run the owner's rename script at repo root (git mv pyrm* paths, perl rename in tracked files), add gate step Python: package name prefix is pyrmath to tools/gate.sh, run tools/gate.sh.
- Why: rename pyrm to pyrmath as owner ordered; gate must stay green.
- Ran rename script; grep for old prefix is empty. Added gate step before Python lint v1. Running gate next.
