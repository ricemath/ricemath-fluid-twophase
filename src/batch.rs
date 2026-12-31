//! Batch functions: slices in, slices out, for the functions of the homogeneous model that are
//! a fixed sequence of add, subtract, multiply and divide.
//!
//! Each lane has the same bits, or the same [`Error`], as the scalar function for that
//! element. The [`Phases`] value is shared by all lanes. The output slice holds one
//! `Result` for each lane, so one invalid lane does not stop the others. The functions work
//! in chunks of at most 64 lanes on the stack and allocate nothing.
//!
//! Chosen: `homogeneous_void_fraction`, `homogeneous_density`, `mcadams_viscosity` and
//! `slip_void_fraction` (only add, subtract, multiply and divide). Left out: the Xtt parameter,
//! the Chisholm, Friedel, gradient, drift-flux and slip correlations (time is in `pow`,
//! `sqrt` or `exp`), and the functions of `flow` and `separated` (one or two operations).

mod kernel;

use core::fmt;

use crate::error::Error;
use crate::float::Float;
use crate::phases::Phases;

use kernel::CHUNK;
pub use kernel::batch_kernel;

/// A batch call with slices of different lengths. Nothing is written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum BatchError {
    /// The output slice has a different length from the input slice.
    LengthMismatch {
        /// The length of the input slice.
        expected: usize,
        /// The length of the other slice.
        got: usize,
    },
}

impl fmt::Display for BatchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::LengthMismatch { expected, got } => {
                write!(f, "length mismatch: expected {expected}, got {got}")
            }
        }
    }
}

impl core::error::Error for BatchError {}

fn same_len(expected: usize, got: usize) -> Result<(), BatchError> {
    if expected == got {
        Ok(())
    } else {
        Err(BatchError::LengthMismatch { expected, got })
    }
}

/// Computes gas area share for a list of inputs.
/// Use it to fill a result slice with one batch call.
///
/// The homogeneous void fraction of each quality in `x`, as
/// [`homogeneous_void_fraction`](crate::homogeneous_void_fraction).
///
/// # Usage
///
/// Use it for many qualities with one [`Phases`] value. `x` has no unit and is in `[0, 1]`.
///
/// # See also
///
/// - Reading: [Array programming](https://en.wikipedia.org/wiki/Array_programming), background on the method.
/// - [`homogeneous_void_fraction`](crate::homogeneous_void_fraction): the scalar function.
///
/// # Errors
///
/// [`BatchError::LengthMismatch`] when `out.len() != x.len()`; nothing is written. A lane with
/// an invalid `x` holds the [`Error`] of the scalar function.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::{Phases, batch::homogeneous_void_fraction_batch};
/// let p = Phases::new(1000.0_f64, 1.0, 1e-3, 1.8e-5).unwrap();
/// let mut out = [Ok(0.0); 2];
/// homogeneous_void_fraction_batch(&[0.0, 1.0], p, &mut out).unwrap();
/// assert_eq!(out, [Ok(0.0), Ok(1.0)]);
/// ```
/// # References
/// - Same method as `homogeneous_void_fraction`; see its References.
pub fn homogeneous_void_fraction_batch<T: Float>(
    x: &[T],
    phases: Phases<T>,
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    same_len(x.len(), out.len())?;
    for (x, out) in x.chunks(CHUNK).zip(out.chunks_mut(CHUNK)) {
        kernel::void_fraction(x, phases.rho_liquid(), phases.rho_gas(), out);
    }
    Ok(())
}

/// Computes mixture density for a list of inputs.
/// Use it to fill a result slice with one batch call.
///
/// The homogeneous density of each quality in `x`, as
/// [`homogeneous_density`](crate::homogeneous_density).
///
/// # Usage
///
/// Use it for many qualities with one [`Phases`] value. The result has the density unit.
///
/// # See also
///
/// - Reading: [Array programming](https://en.wikipedia.org/wiki/Array_programming), background on the method.
/// - [`homogeneous_density`](crate::homogeneous_density): the scalar function.
///
/// # Errors
///
/// [`BatchError::LengthMismatch`] when `out.len() != x.len()`; nothing is written. A lane with
/// an invalid `x` holds the [`Error`] of the scalar function.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::{Phases, batch::homogeneous_density_batch};
/// let p = Phases::new(1000.0_f64, 1.0, 1e-3, 1.8e-5).unwrap();
/// let mut out = [Ok(0.0); 2];
/// homogeneous_density_batch(&[0.0, 1.0], p, &mut out).unwrap();
/// assert_eq!(out, [Ok(1000.0), Ok(1.0)]);
/// ```
/// # References
/// - Same method as `homogeneous_density`; see its References.
pub fn homogeneous_density_batch<T: Float>(
    x: &[T],
    phases: Phases<T>,
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    same_len(x.len(), out.len())?;
    for (x, out) in x.chunks(CHUNK).zip(out.chunks_mut(CHUNK)) {
        kernel::mixture(x, phases.rho_gas(), phases.rho_liquid(), out);
    }
    Ok(())
}

/// Computes mixture viscosity for a list of inputs.
/// Use it to fill a result slice with one batch call.
///
/// The `McAdams` viscosity of each quality in `x`, as
/// [`mcadams_viscosity`](crate::mcadams_viscosity).
///
/// # Usage
///
/// Use it for many qualities with one [`Phases`] value. The result has the viscosity unit.
///
/// # See also
///
/// - Reading: [Array programming](https://en.wikipedia.org/wiki/Array_programming), background on the method.
/// - [`mcadams_viscosity`](crate::mcadams_viscosity): the scalar function.
///
/// # Errors
///
/// [`BatchError::LengthMismatch`] when `out.len() != x.len()`; nothing is written. A lane with
/// an invalid `x` holds the [`Error`] of the scalar function.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::{Phases, batch::mcadams_viscosity_batch};
/// let p = Phases::new(1000.0_f64, 1.0, 1e-3, 1e-5).unwrap();
/// let mut out = [Ok(0.0); 2];
/// mcadams_viscosity_batch(&[0.0, 1.0], p, &mut out).unwrap();
/// assert_eq!(out, [Ok(1e-3), Ok(1e-5)]);
/// ```
/// # References
/// - Same method as `mcadams_viscosity`; see its References.
pub fn mcadams_viscosity_batch<T: Float>(
    x: &[T],
    phases: Phases<T>,
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    same_len(x.len(), out.len())?;
    for (x, out) in x.chunks(CHUNK).zip(out.chunks_mut(CHUNK)) {
        kernel::mixture(x, phases.mu_gas(), phases.mu_liquid(), out);
    }
    Ok(())
}

/// Computes gas area share from supplied slip ratios for a list of inputs.
/// Use it to fill a result slice with one batch call.
///
/// The void fraction of each pair of quality `x` and slip ratio `slip`, as
/// [`slip_void_fraction`](crate::slip_void_fraction).
///
/// # Usage
///
/// Use it for many pairs of quality and slip ratio with one [`Phases`] value.
///
/// # See also
///
/// - Reading: [Array programming](https://en.wikipedia.org/wiki/Array_programming), background on the method.
/// - [`slip_void_fraction`](crate::slip_void_fraction): the scalar function.
///
/// # Errors
///
/// [`BatchError::LengthMismatch`] when `slip.len()` or `out.len()` differs from `x.len()`;
/// nothing is written. A lane with an invalid input holds the [`Error`] of the scalar function.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::{Phases, batch::slip_void_fraction_batch};
/// let p = Phases::new(1000.0_f64, 1.0, 1e-3, 1.8e-5).unwrap();
/// let mut out = [Ok(0.0); 1];
/// slip_void_fraction_batch(&[0.5], p, &[1000.0], &mut out).unwrap();
/// assert_eq!(out, [Ok(0.5)]);
/// ```
/// # References
/// - Same method as `slip_void_fraction`; see its References.
pub fn slip_void_fraction_batch<T: Float>(
    x: &[T],
    phases: Phases<T>,
    slip: &[T],
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    same_len(x.len(), slip.len())?;
    same_len(x.len(), out.len())?;
    let lanes = x
        .chunks(CHUNK)
        .zip(slip.chunks(CHUNK))
        .zip(out.chunks_mut(CHUNK));
    for ((x, slip), out) in lanes {
        kernel::slip_void_fraction(x, slip, phases.rho_liquid(), phases.rho_gas(), out);
    }
    Ok(())
}

#[rustfmt::skip]
#[path = "generated/batch.rs"]
mod forms;
pub use forms::*;
