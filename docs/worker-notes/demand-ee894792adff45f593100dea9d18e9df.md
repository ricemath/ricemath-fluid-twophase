Plan: add function numbers 5-9, 17, 18, 24-30, 36-46 to wasm/src/lib.rs and a table in docs/wasm.md.
Done: calls, native tests (f64, f32, errors, bad count), gate GREEN, wasm release build (200.1K, 204,9xx bytes not recorded exactly).
docs/wasm.md did not exist on this base, so it was created with the full table.
The imports check with node was refused by the permission layer; not run here.
