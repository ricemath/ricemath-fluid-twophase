// Package fluidtwophase provides gas-liquid two-phase flow quantities in pipes.
// It ports the Rust crate ricemath-fluid-twophase of the same repository.
// The package is pure Go and uses only the standard library.
//
// The package calculates void fractions, slip ratios, qualities,
// superficial and phase velocities, mixture densities and viscosities,
// friction pressure gradients, two-phase multipliers, dimensionless numbers,
// and acceleration and hydrostatic pressure changes.
// It has 47 flow functions and the constructor [NewPhases].
//
// # Units
//
// Inputs of each call use one consistent set of units, for example SI:
// kg/m^3, Pa s, kg/(m^2 s), m, N/m, m/s^2, Pa/m, and J/kg.
// Qualities, void fractions, slip ratios, multipliers, and the Martinelli
// parameter are dimensionless.
//
// # Types
//
// [Float] is the type set of the number types: float32 and float64,
// and types that are defined on them.
// [Phases] holds the density and viscosity of the liquid and of the gas.
// Make a value of it with [NewPhases].
// All number arguments and the Phases value of one call have the same type.
//
// # Errors
//
// Each function returns a result and an error.
// Check the error before you use the result.
// An [InvalidInputError] names the first wrong argument.
// A [NoValueError] says that the result has no finite value.
// Test them with errors.Is and the values [ErrInvalidInput] and [ErrNoValue].
// Read their fields with errors.As.
//
// # Examples
//
// See [SlipVoidFraction] and the examples of this package for complete code.
// The file README.md of the module folder and the file docs/go.md of the
// repository have more.
package fluidtwophase
