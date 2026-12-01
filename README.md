# ricemath-fluid-twophase

Gas-liquid two-phase flow in pipes in Rust for `f32` and `f64`: the homogeneous model (void fraction,
density, McAdams viscosity), void fraction correlations (slip ratio, Zivi, Chisholm, Smith, Armand,
Lockhart-Martinelli, drift flux, Rouhani-Axelsson), the Lockhart-Martinelli method with Chisholm's
constant, Friedel's multiplier, the Muller-Steinhagen-Heck gradient and the quantities of the
separated-flow model. `no_std`, no allocation, no unsafe code, results bit-identical on every platform
(all transcendental math through `libm`).

## Status: release 0.1 is ready for the owner, nothing published

The 31 functions of release 0.1 are written. Nothing is on crates.io yet; the crate has
`publish = false`. The owner does the first publish (`docs/release-checklist-0.1.md`).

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

A void fraction correlation takes the same inputs:

```rust
use ricemath_fluid_twophase::{Phases, homogeneous_void_fraction, smith_void_fraction};

let p = Phases::new(958.35_f64, 0.5975, 2.82e-4, 1.227e-5).unwrap();
let smith = smith_void_fraction(0.1, p).unwrap();
// With slip between the phases the void fraction is not above the homogeneous one.
assert!(smith <= homogeneous_void_fraction(0.1, p).unwrap());
```

The crate is unit-neutral: give the inputs of one call in one consistent set of units (for example SI:
kg/m^3, Pa s, kg/(m^2 s), m, N/m, m/s^2, Pa/m, J/kg). Quality, void fraction, slip ratio, multipliers and
the Martinelli parameter have no unit. Fluid properties are inputs; the crate has no property tables.

## Functions

The input rules are checked; a broken rule gives `InvalidInput`. "Phases" means the rules of
`Phases::new`. No published correlation range is checked. The last two columns are the largest route O
error over the fixture rows, from `docs/validation-report.json`, in units of `eps * scale` of the row
(`eps` of the type; see `PLAN.md`, design point C9).

| Function | What it gives | Input rules | f64 | f32 |
|---|---|---|---|---|
| `homogeneous_void_fraction` | Homogeneous void fraction | x in [0, 1]; Phases | 0.6292 | 0.8251 |
| `homogeneous_density` | Homogeneous density | x in [0, 1]; Phases | 0.8928 | 0.8132 |
| `mcadams_viscosity` | McAdams viscosity | x in [0, 1]; Phases | 0.9151 | 0.8108 |
| `lockhart_martinelli_xtt` | Lockhart-Martinelli parameter Xtt | x in [0, 1]; Phases; `NoValue` at x = 0 | 7.183 | 13.78 |
| `slip_void_fraction` | Void fraction from a slip ratio | x in [0, 1]; slip > 0; Phases | 1.452 | 1.445 |
| `zivi_void_fraction` | Void fraction, Zivi slip ratio | x in [0, 1]; Phases | 0.9702 | 1.487 |
| `chisholm_void_fraction` | Void fraction, Chisholm slip ratio | x in [0, 1]; Phases | 1.680 | 1.304 |
| `smith_void_fraction` | Void fraction, Smith slip ratio | x in [0, 1]; Phases | 1.662 | 1.586 |
| `armand_void_fraction` | Void fraction, Armand's factor | x in [0, 1]; Phases | 1.277 | 0.9596 |
| `lockhart_martinelli_void_fraction` | Void fraction from the Lockhart-Martinelli parameter | x in [0, 1]; Phases | 5.228 | 20.86 |
| `drift_flux_void_fraction` | Void fraction, drift-flux model | x in [0, 1]; mass_flux > 0; c0 >= 1; drift_velocity >= 0; Phases | 0.9786 | 1.093 |
| `rouhani_axelsson_void_fraction` | Void fraction, Rouhani and Axelsson | x in [0, 1]; mass_flux, sigma, g > 0; Phases | 1.655 | 1.199 |
| `martinelli_parameter` | Martinelli parameter | dp_liquid >= 0; dp_gas > 0 | 0.8777 | 0.9343 |
| `chisholm_liquid_multiplier` | Chisholm's liquid multiplier | martinelli > 0; c >= 0 | 0.7379 | 0.9552 |
| `chisholm_gas_multiplier` | Chisholm's gas multiplier | martinelli >= 0; c >= 0 | 0.9950 | 0.8918 |
| `lockhart_martinelli_gradient` | Lockhart-Martinelli frictional gradient | dp_liquid, dp_gas, c >= 0 | 0.9219 | 0.8067 |
| `friedel_multiplier` | Friedel's liquid-only multiplier | x in [0, 1]; sigma, mass_flux, diameter, f_liquid_only, f_gas_only, g > 0; Phases | 1.775 | 4.650 |
| `two_phase_froude_number` | Froude number of the homogeneous mixture | mass_flux >= 0; others > 0 | 0.9477 | 0.8233 |
| `two_phase_weber_number` | Weber number of the homogeneous mixture | mass_flux >= 0; others > 0 | 0.9487 | 0.8902 |
| `friction_gradient` | Single-phase frictional gradient f G^2 / (2 D rho) | darcy_f, diameter, density > 0; mass_flux >= 0 | 0.6646 | 0.4319 |
| `muller_steinhagen_heck_gradient` | Muller-Steinhagen-Heck gradient | x in [0, 1]; dp_liquid_only, dp_gas_only >= 0 | 0.9095 | 1.004 |
| `void_weighted_density` | Void-weighted density | alpha in [0, 1]; Phases | 0.9262 | 0.7989 |
| `momentum_density` | Momentum density | x in [0, 1]; alpha in (0, 1); Phases | 1.610 | 1.204 |
| `hydrostatic_gradient` | Hydrostatic gradient | alpha in [0, 1]; g > 0; sin_angle in [-1, 1]; Phases | 0.8370 | 0.7117 |
| `gas_velocity` | True gas velocity | x in [0, 1]; alpha in (0, 1); mass_flux >= 0; Phases | 0.9653 | 1.084 |
| `liquid_velocity` | True liquid velocity | x in [0, 1]; alpha in (0, 1); mass_flux >= 0; Phases | 0.8459 | 0.6542 |
| `superficial_gas_velocity` | Superficial gas velocity | x in [0, 1]; mass_flux >= 0; Phases | 0.9274 | 0.5293 |
| `superficial_liquid_velocity` | Superficial liquid velocity | x in [0, 1]; mass_flux >= 0; Phases | 0.7994 | 0.7475 |
| `equilibrium_quality` | Equilibrium quality from the enthalpy (not clamped) | enthalpies finite; h_gas > h_liquid | 0.000 | 0.07407 |
| `slip_quality` | Quality from a void fraction and a slip ratio | alpha in [0, 1]; slip > 0; Phases | 1.175 | 1.323 |
| `slip_ratio` | Slip ratio | x and alpha in (0, 1); Phases | 1.979 | 0.7580 |

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.
