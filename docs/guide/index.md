# Two-phase flow how-to guides: which function do I need?

Task pages for gas-liquid pipe flow in Rust: void fraction (holdup of gas), mixture properties, pressure gradient (Pa/m), phase velocities (m/s) and quality.

## What you can compute

- [Void fraction and mixture properties](void-fraction-and-mixture-properties.md): gas volume fraction by several correlations, homogeneous density and McAdams viscosity.
- [Frictional pressure gradient](two-phase-frictional-pressure-gradient.md): pressure drop per metre by Lockhart-Martinelli, Friedel and Muller-Steinhagen-Heck.
- [Separated-flow density and phase velocities](separated-flow-density-and-phase-velocities.md): momentum density, hydrostatic gradient, true and superficial velocities.
- [Quality and slip ratio](quality-and-slip-ratio.md): equilibrium quality from enthalpy and conversions between quality, void fraction and slip ratio.

## Get started and check results

- [Install and homogeneous void fraction](install-and-homogeneous-void-fraction.md): add the crate and run a first calculation.
- [Errors, inputs and precision](handle-errors-inputs-and-precision.md): error variants, units, `f32`, `f64` and `no_std`.
- [Accuracy and validation](accuracy-and-validation.md): what the validation report measures and what it does not.
- [Citations and licence](citations-and-licence.md): the recorded source of each correlation and the licence.
- [Numbers with an uncertainty](numbers-with-an-uncertainty.md): give a measured value and its standard deviation and get the standard deviation of the result.

The [function table in the README](../../README.md#find-a-function-by-quantity) lists every function by quantity.

## Which function do I need?

| Question or synonym | Page |
|---|---|
| Gas holdup, liquid holdup (1 - void fraction), Zivi, Smith, Rouhani, drift flux | [Void fraction](void-fraction-and-mixture-properties.md) |
| Two-phase density or viscosity | [Mixture properties](void-fraction-and-mixture-properties.md) |
| Two-phase pressure drop, friction multiplier, Martinelli parameter, Froude or Weber number | [Frictional gradient](two-phase-frictional-pressure-gradient.md) |
| Static head, gravitational or hydrostatic pressure gradient, momentum density | [Separated flow](separated-flow-density-and-phase-velocities.md) |
| Superficial velocity, volumetric flux, actual gas or liquid velocity | [Phase velocities](separated-flow-density-and-phase-velocities.md) |
| Steam quality, dryness fraction, vapor quality, slip ratio | [Quality and slip](quality-and-slip-ratio.md) |
| How do I install it? No-slip (homogeneous) model | [Install](install-and-homogeneous-void-fraction.md) |
| Why `InvalidInput` or `NoValue`? Embedded or single precision | [Errors and precision](handle-errors-inputs-and-precision.md) |
| How accurate is it? Was it validated? | [Accuracy](accuracy-and-validation.md) |
| Which paper? Can I use it in my product? | [Citations and licence](citations-and-licence.md) |
| How wrong can the result be? Standard deviation, error bars, correlated inputs | [Numbers with an uncertainty](numbers-with-an-uncertainty.md) |
