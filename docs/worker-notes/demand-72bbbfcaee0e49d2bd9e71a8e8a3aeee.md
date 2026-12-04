Implement the 22 Excel wrappers and bit-exact fixture replay within the named Excel files.
Write and run the replay test before adding wrappers, then run the declared project gate.
Preserve generated fixtures, the wasm wrapper, dependencies, and existing task scope.
The inherited commit already contains the wrappers and replay implementation; checking correctness and formatting before the full gate.
Confirmed replay fails when RESULTS is unset; wasm release build passes and native fixture stream generation is in progress.
