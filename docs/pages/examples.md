# Worked examples

These examples use SI units and show common pipe calculations.

## Estimate the gas-filled part of a pipe

A water and steam stream has mass quality 0.1. The liquid density is 958.35 kg/m³ and the gas density is 0.5975 kg/m³. The viscosities are 2.82e-4 Pa s and 1.227e-5 Pa s.

```rust
use ricemath_fluid_twophase::{Phases, zivi_void_fraction};
let phases = Phases::new(958.35_f64, 0.5975, 2.82e-4, 1.227e-5)?;
println!("{:.6}", zivi_void_fraction(0.1, phases)?);
# Ok::<(), ricemath_fluid_twophase::Error>(())
```

```python
import pyrmathfluidtwophase as fluid
phases = fluid.Phases(958.35, 0.5975, 2.82e-4, 1.227e-5)
print(f"{fluid.zivi_void_fraction(0.1, phases):.6f}")
```

Printed result: `0.938366`.

The gas fills about 94 percent of the pipe cross-section under this model.

## Estimate a single-fluid pressure loss

A fluid with density 500 kg/m³ moves at mass flux 300 kg/(m² s) in a pipe with 0.05 m inside diameter. Use Darcy friction factor 0.02.

```rust
use ricemath_fluid_twophase::friction_gradient;
println!("{:.1} Pa/m", friction_gradient(0.02_f64, 300.0, 0.05, 500.0)?);
# Ok::<(), ricemath_fluid_twophase::Error>(())
```

```python
import pyrmathfluidtwophase as fluid
print(f"{fluid.friction_gradient(0.02, 300.0, 0.05, 500.0):.1f} Pa/m")
```

Printed result: `36.0 Pa/m`.

The pressure drops by about 36 Pa for each metre of pipe.

## Convert quality to void fraction with slip

A water and steam stream has mass quality 0.1. The gas moves twice as fast as the liquid. Use the same phase properties as above.

```rust
use ricemath_fluid_twophase::{Phases, slip_void_fraction};
let phases = Phases::new(958.35_f64, 0.5975, 2.82e-4, 1.227e-5)?;
println!("{:.6}", slip_void_fraction(0.1, phases, 2.0)?);
# Ok::<(), ricemath_fluid_twophase::Error>(())
```

```python
import pyrmathfluidtwophase as fluid
phases = fluid.Phases(958.35, 0.5975, 2.82e-4, 1.227e-5)
print(f"{fluid.slip_void_fraction(0.1, phases, 2.0):.6f}")
```

Printed result: `0.988902`.

The faster gas occupies nearly 99 percent of the pipe cross-section.
