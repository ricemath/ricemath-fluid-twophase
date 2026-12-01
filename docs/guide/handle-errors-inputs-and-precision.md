# Handle errors, check inputs and choose f32, f64 or no_std

Find out why a two-phase flow calculation returned an error (invalid input, NaN, infinite value or no finite result), and choose single (`f32`) or double (`f64`) precision, also for `no_std` embedded Rust.

## Match invalid input and no-value errors

```rust
use ricemath_fluid_twophase::{
    Error, Phases, lockhart_martinelli_xtt, two_phase_froude_number,
};

// Gas density above liquid density is rejected.
match Phases::new(1.0_f64, 1000.0, 1e-3, 1.8e-5) {
    Err(Error::InvalidInput { name, reason }) => println!("bad {name}: {reason}"),
    other => println!("{other:?}"),
}
let phases = Phases::new(1000.0_f64, 1.0, 1e-3, 1.8e-5)?;
match lockhart_martinelli_xtt(0.0, phases) {
    Err(Error::NoValue { reason }) => println!("no value: {reason}"),
    other => println!("{other:?}"),
}
// The same large mass flux overflows f32 but not f64.
let single = two_phase_froude_number(1e25_f32, 1000.0, 0.05, 9.81);
let double = two_phase_froude_number(1e25_f64, 1000.0, 0.05, 9.81);
println!("f32 ok: {}, f64 ok: {}", single.is_ok(), double.is_ok());
Ok::<(), Error>(())
```

Run it in a function returning `Result<(), Error>`. It reports `bad rho_gas`, a `no value` reason, then `f32 ok: false, f64 ok: true`.

## Read the error variants

- `Error::InvalidInput { name, reason }`: an input is NaN, infinite or outside its domain. Inputs are checked in argument order and `name` is the first that fails.
- `Error::NoValue { reason }`: the inputs are valid but the quantity has no finite value, such as Xtt at `x = 0`.
- `Error` is non-exhaustive: keep a catch-all arm. It implements `Display` and `core::error::Error`.

## Choose units and precision

Give all inputs of one call in one consistent unit set, for example SI. Functions accept `f32` and `f64` through the sealed `Float` trait: write `1000.0_f32` or `1000.0_f64`.

## Build without the standard library

Set `default-features = false` on the dependency. The crate allocates nothing and sends transcendental math through `libm`, so results are bit-identical on every platform.

## Avoid pitfalls

- No published correlation validity range is checked: a returned value can be an extrapolation ([PLAN.md](../../PLAN.md), design point C4).
- Input ranges differ by function; see each page in the [guide index](index.md) and the specs linked from [citations](citations-and-licence.md).
