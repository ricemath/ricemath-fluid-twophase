//! Checked conversions for the generated C number forms.
use ricemath_fluid_twophase::{Error, Fraction, Phases};

use crate::RmFluidtwophasePhases;

/// A signed ratio. A zero denominator is invalid; results are reduced.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RmRatio {
    /// Numerator.
    pub num: i64,
    /// Denominator.
    pub den: i64,
}

pub(crate) fn invalid(name: &'static str) -> Error {
    Error::InvalidInput {
        name,
        reason: "zero denominator or integer not held exactly by double",
    }
}

pub(crate) fn input(value: RmRatio, name: &'static str, rounded: bool) -> Result<Fraction, Error> {
    let value =
        Fraction::new(i128::from(value.num), i128::from(value.den)).ok_or_else(|| invalid(name))?;
    if rounded && value.is_integer() {
        let nearest = value.to_float::<f64>().ok_or_else(|| invalid(name))?;
        if Fraction::from_float_exact(nearest) != Some(value) {
            return Err(invalid(name));
        }
    }
    Ok(value)
}

pub(crate) fn integer(value: i64, name: &'static str, rounded: bool) -> Result<Fraction, Error> {
    input(RmRatio { num: value, den: 1 }, name, rounded)
}

pub(crate) fn output(value: Fraction) -> Result<RmRatio, Error> {
    let convert = |num: i128, den: i128| {
        Some(RmRatio {
            num: num.try_into().ok()?,
            den: den.try_into().ok()?,
        })
    };
    convert(value.numer(), value.denom())
        .or_else(|| convert(value.numer().checked_neg()?, value.denom().checked_neg()?))
        .ok_or(Error::NoValue {
            reason: "exact result does not fit in rm_ratio",
        })
}

pub(crate) fn phases<T: Copy>(
    value: RmFluidtwophasePhases<T>,
    convert: impl Fn(T, &'static str) -> Result<Fraction, Error>,
) -> Result<Phases<f64>, Error> {
    let real = |x, name| {
        convert(x, name)?
            .to_float::<f64>()
            .ok_or_else(|| invalid(name))
    };
    Phases::new(
        real(value.rho_liquid, "rho_liquid")?,
        real(value.rho_gas, "rho_gas")?,
        real(value.mu_liquid, "mu_liquid")?,
        real(value.mu_gas, "mu_gas")?,
    )
}
