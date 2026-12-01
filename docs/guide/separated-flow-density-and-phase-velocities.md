# Compute separated-flow density, hydrostatic gradient and phase velocities
For gas-liquid pipe flow at a known void fraction, compute the void-weighted (mixture) density and momentum density (kg/m³), the hydrostatic or gravitational pressure gradient (Pa/m), the true phase velocities and the superficial velocities (m/s) of the separated-flow model.
## Compute densities and velocities from quality and void fraction
```rust
use ricemath_fluid_twophase::{
    Error, Phases, gas_velocity, hydrostatic_gradient, liquid_velocity, momentum_density,
    superficial_gas_velocity, superficial_liquid_velocity, void_weighted_density,
    zivi_void_fraction,
};

let phases = Phases::new(958.35_f64, 0.5975, 2.82e-4, 1.227e-5)?; // kg/m^3, Pa s.
let x = 0.1; // Gas mass quality.
let mass_flux = 300.0; // kg/(m^2 s).
let alpha = zivi_void_fraction(x, phases)?; // Gas volume fraction.

println!("alpha {alpha:.4}");
let density = void_weighted_density(alpha, phases)?;
println!("density {density:.3} kg/m^3");
let momentum = momentum_density(x, alpha, phases)?;
println!("momentum density {momentum:.3} kg/m^3");
let dp = hydrostatic_gradient(alpha, phases, 9.80665, 1.0)?; // Vertical, upward.
println!("hydrostatic {dp:.1} Pa/m");
println!("u_g {:.3} m/s", gas_velocity(x, alpha, phases, mass_flux)?);
let u_l = liquid_velocity(x, alpha, phases, mass_flux)?;
println!("u_l {u_l:.3} m/s");
let j_g = superficial_gas_velocity(x, phases, mass_flux)?;
let j_l = superficial_liquid_velocity(x, phases, mass_flux)?;
println!("j_g {j_g:.3} m/s, j_l {j_l:.3} m/s");

match momentum_density(0.0, 0.0, phases) {
    Ok(density) => println!("{density} kg/m^3"),
    Err(Error::InvalidInput { name, reason }) => println!("bad {name}: {reason}"),
    Err(error) => return Err(error),
}
Ok::<(), Error>(())
```
Run it in a function returning `Result<(), Error>`. It prints: alpha 0.9384, density 59.628 kg/m^3, momentum density 31.697 kg/m^3, hydrostatic 584.8 Pa/m, u_g 53.507 m/s, u_l 4.571 m/s, j_g 50.209 m/s, j_l 0.282 m/s, bad alpha: must be greater than 0 and less than 1.
## Check the inputs and their ranges
All finite. A value outside the valid range returns `InvalidInput` with the argument name.

| Input | Unit | Valid range |
|---|---|---|
| `x` | unitless | [0, 1] |
| `alpha` | unitless | [0, 1] for density and hydrostatic; (0, 1) for momentum density and true velocities |
| `phases` | kg/m³, Pa s | > 0, `rho_gas < rho_liquid`, `mu_gas <= mu_liquid` |
| `mass_flux` | kg/(m² s) | >= 0 |
| `g` | m/s² | > 0 |
| `sin_angle` | unitless | [-1, 1]; positive is upward flow |

## Handle errors
`Error::InvalidInput { name, reason }` names the first bad argument: at a single-phase end, skip the functions that need `alpha` in (0, 1). `Error::NoValue` means the result is not finite in the chosen type. `Error` is non-exhaustive, so keep a catch-all arm.
## Check the accuracy
Worst error in [the validation report](../validation-report.json), f64 / f32, in machine epsilon times the fixture row's scale (not a percentage, no comparison with measurements):
void-weighted density 0.93 / 0.80; momentum density 1.6 / 1.2; hydrostatic 0.84 / 0.71; gas velocity 0.97 / 1.1; liquid velocity 0.85 / 0.65; superficial gas 0.93 / 0.53; superficial liquid 0.80 / 0.75.
## Avoid pitfalls
- Pass the sine of the inclination, not the angle in degrees or radians. Horizontal is 0.
- `hydrostatic_gradient` is signed: negative for downward flow.
- A true velocity (phase area) differs from a superficial velocity (full pipe area).
- `mass_flux` is the total mass flux `G`, not a mass flow rate in kg/s.
- A computed `alpha` can round to exactly 0 or 1, especially in `f32`; the open-interval functions then return `InvalidInput`.
- The momentum density gives the accelerational pressure change `G² (1/rho'_out - 1/rho'_in)`.
## Related
[Void fraction methods](void-fraction-and-mixture-properties.md), [frictional gradient](two-phase-frictional-pressure-gradient.md), [slip ratio](quality-and-slip-ratio.md). The specs record Collier and Thome, Convective Boiling and Condensation (not read): [separated](../../spec/separated.yaml), [flow](../../spec/flow.yaml).
