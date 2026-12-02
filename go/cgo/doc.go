// Package fluidtwophasecgo provides the Rust flow results through the C library.
// The pure Go package fluidtwophase is the default; this optional package needs
// cgo, a C compiler, the capi header, and target/release/libricemath_fluid_twophase_capi.a.
// Build the library first with cargo build --release -p ricemath-fluid-twophase-capi.
// Functions use float64, or float32 with the F32 suffix, and reuse
// fluidtwophase.Phases, InvalidInputError, and NoValueError. Results have Rust's bits.
// Only functions declared by the C header are covered (31 flow functions and
// the phase constructor, each in both precisions). The following remain pure Go only:
// AccelerationPressureChange
// BaroczyVoidFraction
// ChisholmBCoefficient
// ChisholmBGradient
// ChisholmBMultiplier
// DixVoidFraction
// DriftFluxQuality
// FauskeVoidFraction
// GregoryScottVoidFraction
// GronnerudGradient
// GronnerudMultiplier
// HomogeneousAccelerationPressureChange
// HuqLothVoidFraction
// NicklinWilkesDavidsonVoidFraction
// RouhaniAxelsson2VoidFraction
// TotalSuperficialVelocity
// abs
// cbrt
// checkBetween
// checkFinite
// checkFlowInputs
// checkFluxInputs
// checkFraction
// checkNonNegative
// checkPositive
// driftFraction
// driftScale
// epsilon
// finiteValue
// fmax
// fmin
// fromF64
// froudeUnchecked
// is32
// isFinite
// isNaN
// lowGammaB
// powf
// sqrt
// toF64
// weberUnchecked
// With cgo disabled this package contains documentation only.
package fluidtwophasecgo
