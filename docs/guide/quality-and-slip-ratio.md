# Compute equilibrium quality, flow quality and slip ratio
Equilibrium (thermodynamic) quality comes from specific enthalpy (J/kg). Mass quality `x`, gas void fraction `alpha` and slip ratio `S` (gas velocity / liquid velocity), all unitless, convert into each other with the phase densities.
## Compute quality from enthalpy and convert it with a slip ratio
```rust
use ricemath_fluid_twophase::{
    Error, Phases, equilibrium_quality, slip_quality, slip_ratio, slip_void_fraction,
};

// Illustrative specific enthalpies in J/kg: flow, saturated liquid, saturated gas.
let x_e = equilibrium_quality(620e3_f64, 400e3, 2600e3)?;
println!("equilibrium quality {x_e:.4}");

let phases = Phases::new(958.35_f64, 0.5975, 2.82e-4, 1.227e-5)?; // kg/m^3, Pa s.
let x = x_e.clamp(0.0, 1.0); // The crate does not clamp.
let alpha = slip_void_fraction(x, phases, 5.0)?; // Slip ratio u_g / u_l = 5.
println!("void fraction {alpha:.4}");
println!("quality {:.4}", slip_quality(alpha, phases, 5.0)?);
println!("slip ratio {:.4}", slip_ratio(x, alpha, phases)?);

match slip_ratio(0.0, alpha, phases) {
    Ok(slip) => println!("slip {slip}"),
    Err(Error::InvalidInput { name, reason }) => println!("bad {name}: {reason}"),
    Err(error) => return Err(error),
}
Ok::<(), Error>(())
```
Run it in a function returning `Result<(), Error>`. It prints: equilibrium quality 0.1000, void fraction 0.9727, quality 0.1000, slip ratio 5.0000, bad x: must be greater than 0 and less than 1.
## Choose the conversion

| You have | You want | Function |
|---|---|---|
| enthalpy, `h_liquid`, `h_gas` | equilibrium quality | `equilibrium_quality` |
| `x`, `S` | `alpha` | `slip_void_fraction` |
| `alpha`, `S` | `x` | `slip_quality` |
| `x`, `alpha` | `S` | `slip_ratio` |

## Check the inputs and their ranges
All finite. A value outside the valid range returns `InvalidInput` with the argument name.

| Input | Unit | Valid range |
|---|---|---|
| `enthalpy`, `h_liquid`, `h_gas` | J/kg | any finite value, `h_gas > h_liquid` |
| `x`, `alpha` | unitless | [0, 1]; (0, 1) for `slip_ratio` |
| `slip` | unitless | > 0 |
| `phases` | kg/m³, Pa s | > 0, `rho_gas < rho_liquid`, `mu_gas <= mu_liquid` |

## Handle errors
`Error::InvalidInput { name, reason }` names the first bad argument; `h_gas <= h_liquid` is reported as `h_gas`. `Error::NoValue` means the result is not finite in the chosen type. `Error` is non-exhaustive, so keep a catch-all arm.
## Check the accuracy
Worst error in [the validation report](../validation-report.json), f64 / f32, in machine epsilon times the fixture row's scale (not a percentage, no comparison with measurements):
`equilibrium_quality` 0 / 0.074 (its scale includes the rounding of the two enthalpy differences); `slip_void_fraction` 1.5 / 1.4; `slip_quality` 1.2 / 1.3; `slip_ratio` 2.0 / 0.76.
## Avoid pitfalls
- Equilibrium quality is below 0 for subcooled liquid and above 1 for superheated gas. Other functions reject those values.
- All three enthalpies need one unit and one reference state: do not mix J/kg and kJ/kg.
- Close enthalpies lose digits by subtraction, more so in `f32`.
- Slip ratio 1 is the homogeneous model; a larger slip ratio gives a smaller void fraction.
- The crate has no property tables: supply saturation enthalpies and densities yourself.
## Related
[Void fraction correlations](void-fraction-and-mixture-properties.md) (they choose `S` for you), [phase velocities](separated-flow-density-and-phase-velocities.md), [frictional gradient](two-phase-frictional-pressure-gradient.md). Specs: [flow](../../spec/flow.yaml), [basic](../../spec/basic.yaml).
