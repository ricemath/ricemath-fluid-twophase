# demand-3c848f06 notes (attempt fixing post-check findings)
Fix lint findings in tools/oracle/gen_acceleration.py: fluids import (pyright), unused INF, list(base)->base.copy(), in [..]->in (..).
Then run gate.
Applied 4 lint fixes (importlib.metadata for fluids version). Next: regenerate, diff, gate.
Regenerated with ~/.venvs/sverif python: fixtures byte-identical. Running gate.
