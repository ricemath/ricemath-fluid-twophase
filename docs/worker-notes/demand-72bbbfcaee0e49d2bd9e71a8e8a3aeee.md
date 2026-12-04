Implement the 22 Excel wrappers and bit-exact fixture replay within the named Excel files.
Write and run the replay test before adding wrappers, then run the declared project gate.
Preserve generated fixtures, the wasm wrapper, dependencies, and existing task scope.
The inherited commit already contains the wrappers and replay implementation; checking correctness and formatting before the full gate.
Confirmed replay fails when RESULTS is unset; wasm release build passes and native fixture stream generation is in progress.
Native replay exposed an anchored error regex matching Error.toString instead of Error.message; fixed the assertion. All eight Excel tests now pass; 2,384 f64 lines replay with equal bits or mapped errors.
Focused replay passes in 0.25 seconds; TypeScript, ESLint, and Prettier checks pass. Full project gate is running.
