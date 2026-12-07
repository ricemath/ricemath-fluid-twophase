# Worker notes: TWOPH-SVERIF-FIX-R3-4 acceleration fixture rows
- Plan: extend tools/oracle/gen_acceleration.py to emit >=10 rows per function (f64 and f32) with oracle, k, version header.
- Run the generator to regenerate tests/data/acceleration*.tsv (no typed values), update MANIFEST.
- Empty F9_FUNCTIONS in tests/sverif.rs, update report.md F9, run tools/gate.sh until GATE GREEN.
- generator rewritten (24 value rows + error rows per function), run with ~/.venvs/sverif (no fluids installed anywhere: header says so). Next: Rust replay + sverif.
- tests/acceleration.rs replay f64/f32 passes. Next: sverif F9_FUNCTIONS empty.
- report updated; gate failed on rustfmt, ran cargo fmt, rerunning gate.
