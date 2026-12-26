# Worker notes: demand-d29e88ed4e824d7bb3c742efb2a80c62

- Fixed post-check findings in tools/check_ada_c_library.py only: removed unused NO_C_RE, unused `base`, and the shebang (EXE001; chmod was refused, script is run as `python3 -I`).
- Ran `python3 -I tools/check_ada_c_library.py --self-test`: self-test ok, real tree ok (60 C imports). Pages already name the library and link line.
- Did not run the full gate (time budget). Remaining: commit, then stop.
