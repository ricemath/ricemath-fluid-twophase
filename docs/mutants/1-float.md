Previously uncaught: 8; killed by this row: 8; equivalent: 0.

The six tests in `tests/mutants_1_float.rs` call the public `Float` trait
explicitly so that inherent float methods cannot bypass the implementations.
Expected values come from exact binary arithmetic and IEEE 754 signed zeros,
not from the implementation's formulas or generated fixture edits.

| Location | Mutation | Observable difference and regression test |
|---|---|---|
| `src/float.rs:108`, `f32::min` | `<` to `<=` | Equal signed zeros compare equal but have different bits, so `f32_min_selects_smaller_value_and_second_signed_zero` detects selection of the first operand instead of the second. |
| `src/float.rs:108`, `f32::min` | `<` to `==` | With operands 1 and 2 the mutant returns 2, which `f32_min_selects_smaller_value_and_second_signed_zero` rejects. |
| `src/float.rs:112`, `f32::max` | `>` to `==` | With operands 2 and 1 the mutant returns 1, which `f32_max_selects_larger_value_and_second_signed_zero` rejects. |
| `src/float.rs:112`, `f32::max` | `>` to `>=` | Equal signed zeros have distinct bits, so `f32_max_selects_larger_value_and_second_signed_zero` detects selection of the first operand instead of the second. |
| `src/float.rs:156-158`, `f64::abs` | Body to `Default::default()` | The absolute value of -2.5 is exactly 2.5, so `f64_abs_preserves_exact_nonzero_magnitude` rejects the mutant's zero. |
| `src/float.rs:161`, `f64::min` | `<` to `<=` | Equal signed zeros have distinct bits, so `f64_min_selects_second_signed_zero` detects selection of the first operand instead of the second. |
| `src/float.rs:165`, `f64::max` | `>` to `>=` | Equal signed zeros have distinct bits, so `f64_max_selects_second_signed_zero` detects selection of the first operand instead of the second. |
| `src/float.rs:180-182`, `f64::is_nan` | Body to `true` | Zero is a number, so `f64_is_nan_distinguishes_numbers_and_infinities` rejects unconditional true. |

There are no equivalent mutants among the eight listed mutations: signed-zero
selection remains observable through `to_bits()` even when numeric equality
holds. No production-code defect was found.

Validation uses cargo-mutants 27.1.0 with offline operation, no shuffle, and
two workers (`-j 2`) to respect the repository's CPU limit.

The baseline sweep reproduced all eight listed misses: 44 mutations tested,
36 caught, eight missed. The final sweep caught all 44, with zero missed,
timed-out, or unviable mutations. An intermediate sweep had build failures;
the final sweep used `TMPDIR="$PWD/target/mutant-tmp"` because the shared
temporary filesystem was nearly full.

All six new tests pass in both default and `no_std` configurations, with a
reported combined runtime of 0.00 seconds. The full `tools/gate.sh` run exits
zero and ends with `GATE GREEN`; it uses
`XDG_CACHE_HOME="$PWD/target/tool-cache"` so Go lint tools have a writable cache.
