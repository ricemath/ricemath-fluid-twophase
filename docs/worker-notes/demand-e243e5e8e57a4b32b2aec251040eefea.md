I will inspect the plan and the existing SIMD dispatch before changing code.
I will add ARM64 kernels that preserve scalar operation order and result bits.
I will check the focused batch tests and the required project gate.
I will keep changes within the assigned scope and record any blocking conflict.
The checkout contains AVX2 dispatch and all ARM64 prerequisites. I added the ARM64 dispatch assertion first and am checking its failure before implementing NEON.
