# Numbers with an uncertainty

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/pages/under-construction.md#vb)

Read this page after you can make the plain calls of the [other guides](index.md). A plain call needs nothing from this page.

## When to use it

Use it when your inputs are measured and you want to know how far the result can be wrong. Give each measured input as a pair: the value and its standard deviation (`std_dev`). The call returns the value and the `std_dev` of the result.

A standard deviation is the usual size of the error of a measurement. About two thirds of repeated measurements fall within one standard deviation of the value. A standard deviation of 0 means that the input is exact. It has the unit of its input. For a temperature it is a difference of temperature.

## Without uncertainty nothing changes

- A plain call has the same name, arguments, types and errors as before.
- A plain call gives the same bits and is not slower.
- No new argument is needed and nothing more has to be installed.

The value of an uncertain result has the same bits as the plain result.

## One worked example

The most used function is `homogeneous_void_fraction`. The plain call and the uncertain call are side by side. The plain call comes first.

### Plain call

```rust
use ricemath_fluid_twophase::{Phases, homogeneous_void_fraction};
let phases = Phases::new(1000.0_f64, 1.0, 1e-3, 1.8e-5).unwrap();
let alpha = homogeneous_void_fraction(0.01, phases).unwrap();
println!("void fraction {alpha:.4}");
```

It prints:

```text
void fraction 0.9099
```

### Uncertain call

The change is small: each input is a measured number (value, `std_dev`), in the order of the plain function. Here the quality `x` is 0.01 with a standard deviation of 0.002, and the phase properties are exact.

```rust
use ricemath_fluid_twophase::Phases;
use ricemath_fluid_twophase::basic::homogeneous_void_fraction_u;
use ricemath_fluid_twophase::uncertain::Measured;
let exact = Measured::exact;
let phases = Phases::new_u(exact(1000.0_f64), exact(1.0), exact(1e-3), exact(1.8e-5)).unwrap();
let x = Measured::new(0.01, 0.002).unwrap();
let alpha = homogeneous_void_fraction_u(x, phases).unwrap();
println!("void fraction {:.4} +/- {:.4}", alpha.value, alpha.std_dev);
```

It prints:

```text
void fraction 0.9099 +/- 0.0166
```

### In the other languages

Each language has the same two calls. The uncertain call uses the same name, or the same name with the ending `_u` (Rust, COBOL), `U` (Go) or `_U` (Excel):

| Language | Plain call | Uncertain call |
|---|---|---|
| Java | `FluidTwophase.thomVoidFraction(0.3, 20.0)` | `FluidTwophase.thomVoidFraction(new Measured(0.3, 0.003), new Measured(20.0, 0.2))` |
| C# | `FluidTwophase.ThomVoidFraction(0.3, 20.0)` | `FluidTwophase.ThomVoidFraction(new Measured(0.3, 0.003), new Measured(20.0, 0.2))` |
| Python | `fluid.zivi_void_fraction(0.1, phases)` | `fluid.zivi_void_fraction(Measured(0.1, 0.01), phases)` |

For JavaScript, Perl and MATLAB the inputs count as independent: the call takes no correlation matrix. See the page of each language for its own example.

## A warning

If the value plus or minus 2 standard deviations of an input leaves its range, you get the full result and the warning `near_limit`. The warning names the input. It is not a failure. A value outside the range is an error, as in the plain call.

Near a corner (a place where the formula changes but the result is continuous) the result has the same warning and the larger standard deviation of the two sides.

### A warning

```rust
use ricemath_fluid_twophase::Phases;
use ricemath_fluid_twophase::basic::homogeneous_void_fraction_u;
use ricemath_fluid_twophase::uncertain::Measured;
let exact = Measured::exact;
let phases = Phases::new_u(exact(1000.0_f64), exact(1.0), exact(1e-3), exact(1.8e-5)).unwrap();
let x = Measured::new(0.001, 0.001).unwrap();
let alpha = homogeneous_void_fraction_u(x, phases).unwrap();
println!("void fraction {:.4} +/- {:.4}", alpha.value, alpha.std_dev);
if let Some(warning) = alpha.warning {
    println!("warning: {warning}");
}
```

It prints:

```text
void fraction 0.5003 +/- 0.2503
warning: near_limit: x
```

In C# the warning is `near_limit` in `Warnings` of the result, and `ToString()` shows it. In Java the warning is `near_limit` on the result and one `System.Logger` WARNING. In Python, R and the other languages it is a field of the result that names the input.

## An output that is unavailable

At a jump (the formula changes and the value steps) or where the slope is infinite, that output is unavailable. The call says why and names the input. Other outputs of the same call are normal. A function with one output gives an error.

What to do: give that input a standard deviation of 0, move the nominal value away from the edge, or use the plain call.

## Correlated inputs

Without a correlation matrix the inputs are independent. If two inputs move together (for example two readings of one sensor), give the correlation matrix to the `_propagate` form. The variance of the result is the sum over i and j of `g[i] g[j] u[i] u[j] r[i][j]`: `g` are the partial derivatives, `u` the standard deviations and `r` the correlation matrix.

## The method is first order

The result uses the slope of the function at the nominal point. It is a good estimate when the function is nearly straight over two standard deviations. It does not show a skewed spread.

## Release notes

This page is new. Plain calls are the same as in the earlier versions.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
