# demand-3c848f06 notes (attempt fixing post-check findings)
Fix lint findings in tools/oracle/gen_acceleration.py: fluids import (pyright), unused INF, list(base)->base.copy(), in [..]->in (..).
Then run gate.
Applied 4 lint fixes (importlib.metadata for fluids version). Next: regenerate, diff, gate.
Regenerated with ~/.venvs/sverif python: fixtures byte-identical. Running gate.
- 2026-12-07T12:02:54Z launcher: no commit for 60 s; 120 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-3c848f06bbfa4e4c9e24dddd3aaf4c85.md, tests/acceleration.rs, tests/data/acceleration.tsv, tests/data/acceleration_f32.tsv, tests/sverif.rs, tools/oracle/gen_acceleration.py.
- 2026-12-07T12:03:55Z launcher: no commit for 60 s; 181 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-3c848f06bbfa4e4c9e24dddd3aaf4c85.md, tests/acceleration.rs, tests/data/acceleration.tsv, tests/data/acceleration_f32.tsv, tests/sverif.rs, tools/oracle/gen_acceleration.py.
- 2026-12-07T12:04:56Z launcher: no commit for 60 s; 242 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-3c848f06bbfa4e4c9e24dddd3aaf4c85.md, tests/acceleration.rs, tests/data/acceleration.tsv, tests/data/acceleration_f32.tsv, tests/sverif.rs, tools/oracle/gen_acceleration.py.
Gate exit 0, GATE GREEN. Done.
