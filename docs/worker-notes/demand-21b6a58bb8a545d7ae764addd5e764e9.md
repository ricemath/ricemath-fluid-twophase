Plan: rewrite .github/workflows/ci.yml gate job to run in the shared image (digest as given), full checkout, safe.directory; reduce gate-setup.sh to Cargo.lock fetch; update gate-prerequisites.mjs cases; check other gate jobs in release.yml/release-ci.yml.
Why: task says only .github/workflows files change; tools/gate.sh untouched.
- 13:19 wrote ci.yml and gate-setup.sh (proven text). Next: update gate-prerequisites.mjs cases 335/361/410.
- 13:19 node tests: fixed pip regex and expected cargo lines; rerunning
- 13:20 node tests pass (see final)
- 13:20 final: 82/82 node tests pass; gate.sh untouched; no other workflow runs gate.sh. Committing.
