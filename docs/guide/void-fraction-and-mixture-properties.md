# Compute void fraction and two-phase mixture properties from quality
Gas void fraction (gas volume or area fraction, unitless), homogeneous mixture density (kg/m³) and McAdams viscosity (Pa s) of gas-liquid pipe flow come from the quality `x` (gas mass fraction) and the phase properties. Methods: homogeneous, Zivi, Chisholm, Smith, Armand, Lockhart-Martinelli, Zuber-Findlay drift flux and Rouhani-Axelsson (Steiner's form).
## Compute the void fraction by each method
```rust
use ricemath_fluid_twophase::{
    Error, Phases, armand_void_fraction, chisholm_void_fraction, drift_flux_void_fraction,
    homogeneous_density, homogeneous_void_fraction, lockhart_martinelli_void_fraction,
    lockhart_martinelli_xtt, mcadams_viscosity, rouhani_axelsson_void_fraction,
    smith_void_fraction, zivi_void_fraction,
};

// Water and steam: densities in kg/m^3, viscosities in Pa s.
let phases = Phases::new(958.35_f64, 0.5975, 2.82e-4, 1.227e-5)?;
let x = 0.1; // Gas mass quality.
let sigma = 0.0589; // Surface tension, N/m.
let mass_flux = 300.0; // kg/(m^2 s).
let g = 9.80665; // m/s^2.

println!("homogeneous {:.4}", homogeneous_void_fraction(x, phases)?);
println!("Zivi {:.4}", zivi_void_fraction(x, phases)?);
println!("Chisholm {:.4}", chisholm_void_fraction(x, phases)?);
println!("Smith {:.4}", smith_void_fraction(x, phases)?);
println!("Armand {:.4}", armand_void_fraction(x, phases)?);
let alpha = lockhart_martinelli_void_fraction(x, phases)?;
println!("Lockhart-Martinelli {alpha:.4}");
let alpha = rouhani_axelsson_void_fraction(x, phases, sigma, mass_flux, g)?;
println!("Rouhani-Axelsson {alpha:.4}");
let alpha = drift_flux_void_fraction(x, phases, mass_flux, 1.2, 0.25)?; // C0, m/s.
println!("drift flux {alpha:.4}");
println!("density {:.4} kg/m^3", homogeneous_density(x, phases)?);
println!("viscosity {:.4e} Pa s", mcadams_viscosity(x, phases)?);

match lockhart_martinelli_xtt(0.0, phases) {
    Ok(xtt) => println!("Xtt {xtt}"),
    Err(Error::NoValue { reason }) => println!("Xtt has no value: {reason}"),
    Err(error) => return Err(error),
}
Ok::<(), Error>(())
```
Run it in a function returning `Result<(), Error>`. It prints: homogeneous 0.9944, Zivi 0.9384, Chisholm 0.9335, Smith 0.9388, Armand 0.8284, Lockhart-Martinelli 0.9061, Rouhani-Axelsson 0.8948, drift flux 0.8253, density 5.9417 kg/m^3, viscosity 8.8172e-5 Pa s, then the `Xtt` message.
## Check the inputs and their ranges
SI units shown; any consistent set works. A value outside the valid range returns `InvalidInput` with the argument name.

| Input | Unit | Valid range (all finite) |
|---|---|---|
| `x` | unitless | [0, 1] |
| `rho_liquid`, `rho_gas` | kg/m³ | > 0, `rho_gas < rho_liquid` |
| `mu_liquid`, `mu_gas` | Pa s | > 0, `mu_gas <= mu_liquid` |
| `sigma`, `g` | N/m, m/s² | > 0 |
| `mass_flux` | kg/(m² s) | > 0 |
| `c0`, `drift_velocity` | unitless, m/s | `c0 >= 1`, `drift_velocity >= 0` |

`slip_void_fraction` also takes a `slip` ratio > 0: see [quality and slip ratio](quality-and-slip-ratio.md).
## Handle errors
`Error::InvalidInput { name, reason }` names the first bad argument: correct that input. `Error::NoValue { reason }` means no finite result: `lockhart_martinelli_xtt` at `x = 0` or above the type's largest value; also possible from the drift-flux and Rouhani-Axelsson functions. `Error` is non-exhaustive, so keep a catch-all arm.
## Check the accuracy
Worst error against the fixtures in [the validation report](../validation-report.json), f64 / f32. The unit is machine epsilon times the fixture row's scale. It is not a percentage and not an agreement with experiments.
homogeneous 0.63 / 0.83; density 0.89 / 0.81; McAdams 0.92 / 0.81; Xtt 7.2 / 14; Zivi 0.97 / 1.5; Chisholm 1.7 / 1.3; Smith 1.7 / 1.6; Armand 1.3 / 0.96; Lockhart-Martinelli void 5.2 / 21; drift flux 0.98 / 1.1; Rouhani-Axelsson 1.7 / 1.2.
## Avoid pitfalls
- `x` is a mass fraction, not the void fraction and not a percentage.
- Viscosity is dynamic (Pa s), not kinematic; mPa s values must be converted.
- Armand gives 0.833, not 1, at `x = 1`.
- No published correlation range is checked: outside it, results are extrapolated. Coefficients are the commonly quoted forms; the papers were not read ([spec](../../spec/void_slip.yaml)).
## Related
[Frictional pressure gradients](two-phase-frictional-pressure-gradient.md), [phase velocities](separated-flow-density-and-phase-velocities.md), [quality and slip ratio](quality-and-slip-ratio.md). Formulas and citations: [basic](../../spec/basic.yaml), [void_slip](../../spec/void_slip.yaml), [void_drift](../../spec/void_drift.yaml).
