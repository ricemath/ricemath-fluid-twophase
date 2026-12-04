Previously uncaught: 3; killed by this row: 3; equivalent: 0.

The regression tests are in `tests/mutants_2_chisholm_flow.rs`, for both
`f32` and `f64`; no production source changes are needed.

| Location | Mutation | Observable distinction |
|---|---|---|
| `src/chisholm.rs:297`, `chisholm_b_multiplier` | `\|\|` to `&&` | At zero quality with minimum-positive liquid gradient and maximum gas gradient, the original returns exactly one before arithmetic, while the mutant overflows the squared gradient ratio and returns `NoValue`. |
| `src/flow.rs:111`, `drift_flux_quality` | `>` to `>=` | Densities two and one, distribution coefficient two, zero drift and void fraction one-half give exactly unit quality, which the original accepts and the mutant rejects. |
| `src/gradient.rs:150`, `gronnerud_multiplier` | `/` to `*` in the logarithm argument | A positive subnormal Froude number with an overflowing reciprocal makes the original return `NoValue`, while the mutant takes the logarithm of the finite Froude number and returns a finite value. |

There are no equivalent mutants among these three. In exact arithmetic,
`log(1 / Fr)` and `log(Fr)` have opposite signs and equal squares; floating-point
reciprocal overflow breaks that equivalence. The tests use velocity `2^-513`
for `f64` and `2^-65` for `f32`, with unit liquid density, gravity and diameter,
giving positive Froude numbers `2^-1026` and `2^-130`, respectively.

This also exposes a numerical limitation at `src/gradient.rs:150`: valid inputs
can return `NoValue` through an intermediate reciprocal overflow even though
the mathematical logarithm and multiplier are finite. The tests record the
current observable error behavior; this tests-only row leaves the method
unchanged.

With cargo-mutants 27.1.0, the initial full sweep tested 243 mutants in these
three modules: 3 missed, 191 caught and 49 unviable. With the regression tests,
the same command tested 243 mutants: 194 caught and 49 unviable, with no
misses or timeouts. Each of the three previously missed mutants is now caught.
A verification sweep with cargo-mutants 27.1.0 and `-j 2` (the repository CPU
limit) reproduced those totals in 23 minutes, with no misses or timeouts.

All six regression tests pass in under one second collectively, including in
no_std mode; formatting and clippy also pass. In a restricted checkout, run the
gate with a writable cache directory:

```sh
XDG_CACHE_HOME="$PWD/target/cache" nice -n 10 tools/gate.sh
```

Without this environment variable, Go staticcheck can stop the gate while
trying to write its cache outside the checkout. The current XLL harness already
includes `<stddef.h>` and converts relative path separators before
`LoadLibraryW`. With the writable cache, the gate exits zero and ends with
`GATE GREEN`. The Windows Rust target is not installed here, so the gate skips
XLL cross-build, lint and Wine harness checks; this run does not verify the
previously reported `LoadLibraryW` error 126.

Given zero quality and an extreme gradient ratio, when the B multiplier is
called, then it returns exactly one (`chisholm_liquid_limit_f32` and
`chisholm_liquid_limit_f64`); equal-gradient cases exercise the other shortcut.

Given the exactly representable pure-gas void fraction, when drift-flux quality
is calculated, then unit quality succeeds and an excessive void fraction returns
`NoValue` (`drift_flux_gas_limit_f32` and `drift_flux_gas_limit_f64`).

Given a positive subnormal Froude number whose reciprocal overflows, when
Gronnerud's multiplier is calculated, then it returns `NoValue`
(`gronnerud_reciprocal_overflow_f32` and `gronnerud_reciprocal_overflow_f64`).
