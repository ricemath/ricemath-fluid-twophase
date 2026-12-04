I will inspect the gate and repository rules, then add prerequisite regression coverage before changing gate behavior.
The gate will require its declared tools and Rust targets before any build and verify workflow action hashes.
I will preserve repository-file guards, remove missing-tool skip paths, and run focused tests and the project gate.
