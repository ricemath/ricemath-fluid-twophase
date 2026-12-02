// Package fluidtwophase provides gas-liquid two-phase flow quantities in pipes.
// It ports the Rust crate ricemath-fluid-twophase in this repository.
// Inputs of each call use one consistent set of units, for example SI:
// kg/m^3, Pa s, kg/(m^2 s), m, N/m, m/s^2, Pa/m, and J/kg.
// Qualities, void fractions, slip ratios, multipliers, and the Martinelli
// parameter are dimensionless.
package fluidtwophase

// Version is the library version.
const Version = "0.1.0"

// Float is a supported floating-point type.
type Float interface{ ~float32 | ~float64 }
