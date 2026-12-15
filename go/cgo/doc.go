// Package fluidtwophasecgo provides the Rust flow results through the C library.
// The pure Go package fluidtwophase is the default; this optional package needs
// cgo, a C compiler, the capi header, and target/release/libricemath_fluid_twophase_capi.a.
// Build the library first with cargo build --release -p ricemath-fluid-twophase-capi.
// Functions use float64, or float32 with the F32 suffix, and reuse fluidtwophase.Phases, InvalidInputError, and NoValueError. Results have Rust's bits.
// Coverage: all 47 flow functions and the phase constructor in both precisions.
// Without both cgo and the ricemath_capi tag, this package contains documentation only.
//
// This package is for tests in a clone of this repository. Build the C library
// first with cargo build --release -p ricemath-fluid-twophase-capi, as the gate does.
// Then run go test -tags ricemath_capi ./cgo/... from go/.
// This package does not work from the module cache.
package fluidtwophasecgo
