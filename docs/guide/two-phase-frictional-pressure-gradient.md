# Compute the two-phase frictional pressure gradient (pressure drop per metre)
The frictional pressure gradient (Pa/m) of gas-liquid pipe flow is available by Lockhart-Martinelli with Chisholm's constant C, by Friedel's liquid-only multiplier and by Muller-Steinhagen and Heck. Multiply by the pipe length for a pressure drop only where the flow state is uniform over that length.
## Compute the gradient by three methods
```rust
use ricemath_fluid_twophase::{
    CHISHOLM_C_TT, Error, Phases, friction_gradient, friedel_multiplier,
    lockhart_martinelli_gradient, muller_steinhagen_heck_gradient,
};

let phases = Phases::new(958.35_f64, 0.5975, 2.82e-4, 1.227e-5)?; // kg/m^3, Pa s.
let x = 0.1; // Gas mass quality.
let (mass_flux, diameter) = (300.0, 0.05); // kg/(m^2 s), m.
let (sigma, g) = (0.0589, 9.80665); // N/m, m/s^2.
let (f_l, f_g) = (0.02, 0.025); // Darcy factors, illustrative; compute your own.
let (rho_l, rho_g) = (phases.rho_liquid(), phases.rho_gas());

// Lockhart-Martinelli: each phase alone, at its own mass flux.
let dp_l = friction_gradient(f_l, mass_flux * (1.0 - x), diameter, rho_l)?;
let dp_g = friction_gradient(f_g, mass_flux * x, diameter, rho_g)?;
let dp = lockhart_martinelli_gradient(dp_l, dp_g, CHISHOLM_C_TT)?;
println!("Lockhart-Martinelli {dp:.2} Pa/m");

// Friedel and Muller-Steinhagen-Heck: the whole flow as one phase.
let liquid_only = friction_gradient(f_l, mass_flux, diameter, rho_l)?;
let gas_only = friction_gradient(f_g, mass_flux, diameter, rho_g)?;
let phi = friedel_multiplier(x, phases, sigma, mass_flux, diameter, f_l, f_g, g)?;
println!("Friedel {:.2} Pa/m", phi * liquid_only);
let dp = muller_steinhagen_heck_gradient(x, liquid_only, gas_only)?;
println!("Muller-Steinhagen-Heck {dp:.2} Pa/m");

match friction_gradient(f_l, mass_flux, 0.0, rho_l) {
    Ok(dp) => println!("{dp} Pa/m"),
    Err(Error::InvalidInput { name, reason }) => println!("bad {name}: {reason}"),
    Err(error) => return Err(error),
}
Ok::<(), Error>(())
```
Run it in a function returning `Result<(), Error>`. It prints: Lockhart-Martinelli 1905.58 Pa/m, Friedel 2517.64 Pa/m, Muller-Steinhagen-Heck 7323.63 Pa/m, bad diameter: must be greater than 0. The methods give different answers; the crate does not say which fits your flow.
## Check the inputs and their ranges
All finite. A value outside the valid range returns `InvalidInput` with the argument name.

| Input | Unit | Valid range |
|---|---|---|
| `x` | unitless | [0, 1] |
| `phases` | kg/m³, Pa s | > 0, `rho_gas < rho_liquid`, `mu_gas <= mu_liquid` |
| `mass_flux` | kg/(m² s) | > 0 (Friedel); >= 0 (`friction_gradient`, Froude, Weber) |
| `diameter`, `density`, `sigma`, `g` | m, kg/m³, N/m, m/s² | > 0 |
| `darcy_f`, `f_liquid_only`, `f_gas_only` | unitless | > 0 |
| `dp_liquid`, `dp_gas`, `dp_liquid_only`, `dp_gas_only` | Pa/m | >= 0 (`martinelli_parameter` needs `dp_gas > 0`) |
| `c`, `martinelli` | unitless | >= 0 (liquid multiplier needs `martinelli > 0`) |

## Handle errors
`Error::InvalidInput { name, reason }` names the first bad argument in argument order. `Error::NoValue` means the result is not finite in the chosen type: rescale inputs or use `f64`. `Error` is non-exhaustive, so keep a catch-all arm.
## Check the accuracy
Worst error in [the validation report](../validation-report.json), f64 / f32, in machine epsilon times the fixture row's scale (not a percentage, no comparison with measured pressure drops):
`friction_gradient` 0.66 / 0.43; Lockhart-Martinelli gradient 0.92 / 0.81; `martinelli_parameter` 0.88 / 0.93; liquid multiplier 0.74 / 0.96; gas multiplier 1.0 / 0.89; Friedel multiplier 1.8 / 4.7; Froude 0.95 / 0.82; Weber 0.95 / 0.89; Muller-Steinhagen-Heck 0.91 / 1.0.
## Avoid pitfalls
- `dp_liquid` is the liquid flowing alone at `G (1 - x)`; `dp_liquid_only` is the whole flow as liquid at `G`. Do not swap them.
- `friction_gradient` takes a Darcy factor, not a Fanning factor. Friedel uses only the ratio of its two factors, so both must follow one convention.
- Pick C by liquid then gas regime: `CHISHOLM_C_TT` 20, `CHISHOLM_C_VT` 12, `CHISHOLM_C_TV` 10, `CHISHOLM_C_VV` 5 (T turbulent, V viscous).
- In `f32`, a liquid multiplier at `X = 1e-30`, or Froude and Weber numbers at `G = 1e20`, return `NoValue`.
- No published range is checked; results outside it are extrapolated. Friedel's coefficients are the commonly quoted ones; `fluids` 1.3.1 differs by about 0.3 % ([spec](../../spec/friedel.yaml)).
## Related
[Void fraction](void-fraction-and-mixture-properties.md), [separated-flow density](separated-flow-density-and-phase-velocities.md) (hydrostatic gradient), [quality](quality-and-slip-ratio.md). Specs: [chisholm](../../spec/chisholm.yaml), [friedel](../../spec/friedel.yaml), [gradient](../../spec/gradient.yaml).
