# ricemath-fluid-twophase

Gas-liquid two-phase flow in pipes in Rust for `f32` and `f64`: the homogeneous model (void fraction,
density, McAdams viscosity), void fraction correlations (slip ratio, Zivi, Chisholm, Smith, Armand,
Lockhart-Martinelli, drift flux, Rouhani-Axelsson), the Lockhart-Martinelli method with Chisholm's
constant, Friedel's multiplier, the Muller-Steinhagen-Heck gradient and the quantities of the
separated-flow model. `no_std`, no allocation, no unsafe code, results bit-identical on every platform
(all transcendental math through `libm`).

## Status: started, nothing published

The repository is seeded: the shared API, the `Phases` type, the homogeneous model with `Xtt` and the
slip void fraction, the oracle fixtures of every planned function and the gate. The SkyBuild factory
writes the other functions row by row (`PLAN.md`). Nothing is on crates.io; the crate has
`publish = false`.

Every function is checked against an mpmath oracle at 70 digits (two independent calculations that must
agree), against the Python package `fluids` (where it has the relation) or numpy in float64, and by
properties (void fractions rise with the quality, limits at the qualities 0 and 1, inverse pairs). The
published validity ranges of the correlations are not checked in release 0.1, and some coefficients are
not yet checked against their papers (`PLAN.md`, design points C4 and C8).

```rust
use ricemath_fluid_twophase::{Phases, homogeneous_void_fraction, lockhart_martinelli_xtt};

// Water and steam at 1 bar: rho_l, rho_g in kg/m^3, mu_l, mu_g in Pa s.
let p = Phases::new(958.35_f64, 0.5975, 2.82e-4, 1.227e-5).unwrap();
let alpha = homogeneous_void_fraction(0.1, p).unwrap(); // 0.994...
let xtt = lockhart_martinelli_xtt(0.1, p).unwrap(); // 0.2468...
```

The crate is unit-neutral: give the inputs of one call in one consistent set of units (for example SI:
kg/m^3, Pa s, kg/(m^2 s), m, N/m, m/s^2, Pa/m, J/kg). Quality, void fraction, slip ratio, multipliers and
the Martinelli parameter have no unit. Fluid properties are inputs; the crate has no property tables.

## Functions

The release row fills this table (function, what it gives, stated range, measured agreement).

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.
