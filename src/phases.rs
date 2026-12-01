//! The properties of the two phases: the densities and the dynamic viscosities of the liquid
//! and of the gas, checked once.
//!
//! Design point C2 (`PLAN.md`): the crate takes the properties as inputs (no property
//! tables, no equation of state). [`Phases::new`] checks them, so a function that takes a
//! [`Phases`] value does not check them again.

use crate::error::{Error, check_positive};
use crate::float::Float;

/// The densities and dynamic viscosities of a liquid and of its gas (or vapour) phase.
///
/// Rules (checked by [`Phases::new`], in this order): each value is finite and greater than
/// 0; `rho_gas < rho_liquid` (a gas-liquid pair below the critical point); and
/// `mu_gas <= mu_liquid`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Phases<T> {
    rho_liquid: T,
    rho_gas: T,
    mu_liquid: T,
    mu_gas: T,
}

impl<T: Float> Phases<T> {
    /// Makes the property set of the two phases from the liquid density `rho_liquid`, the
    /// gas density `rho_gas`, the liquid viscosity `mu_liquid` and the gas viscosity
    /// `mu_gas`, in one consistent set of units (for example kg/m^3 and Pa s).
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] with the name of the first argument that is not finite or not
    /// greater than 0; then `"rho_gas"` when `rho_gas >= rho_liquid` and `"mu_gas"` when
    /// `mu_gas > mu_liquid`.
    ///
    /// # Example
    ///
    /// ```
    /// use ricemath_fluid_twophase::Phases;
    /// // Water and steam at 1 bar.
    /// let p = Phases::new(958.35_f64, 0.5975, 2.82e-4, 1.227e-5).unwrap();
    /// assert_eq!(p.rho_gas(), 0.5975);
    /// assert!(Phases::new(1.0_f64, 2.0, 1e-3, 1e-5).is_err());
    /// ```
    pub fn new(rho_liquid: T, rho_gas: T, mu_liquid: T, mu_gas: T) -> Result<Self, Error> {
        check_positive("rho_liquid", rho_liquid)?;
        check_positive("rho_gas", rho_gas)?;
        check_positive("mu_liquid", mu_liquid)?;
        check_positive("mu_gas", mu_gas)?;
        if rho_gas >= rho_liquid {
            return Err(Error::InvalidInput {
                name: "rho_gas",
                reason: "must be less than rho_liquid",
            });
        }
        if mu_gas > mu_liquid {
            return Err(Error::InvalidInput {
                name: "mu_gas",
                reason: "must be at most mu_liquid",
            });
        }
        Ok(Self {
            rho_liquid,
            rho_gas,
            mu_liquid,
            mu_gas,
        })
    }

    /// The liquid density.
    #[must_use]
    pub fn rho_liquid(self) -> T {
        self.rho_liquid
    }

    /// The gas density.
    #[must_use]
    pub fn rho_gas(self) -> T {
        self.rho_gas
    }

    /// The liquid dynamic viscosity.
    #[must_use]
    pub fn mu_liquid(self) -> T {
        self.mu_liquid
    }

    /// The gas dynamic viscosity.
    #[must_use]
    pub fn mu_gas(self) -> T {
        self.mu_gas
    }
}

#[cfg(test)]
mod tests {
    use super::Phases;
    use crate::error::Error;

    #[test]
    fn rules_in_order() {
        let p = Phases::new(1000.0_f32, 1.0, 1e-3, 1e-3).unwrap();
        assert_eq!(p.mu_gas().to_bits(), p.mu_liquid().to_bits());
        assert_eq!(p.rho_liquid().to_bits(), 1000.0_f32.to_bits());
        assert!(matches!(
            Phases::new(f64::NAN, 1.0, -1.0, 1e-5),
            Err(Error::InvalidInput {
                name: "rho_liquid",
                ..
            })
        ));
        assert!(matches!(
            Phases::new(1000.0_f64, 1.0, 0.0, 1e-5),
            Err(Error::InvalidInput {
                name: "mu_liquid",
                ..
            })
        ));
        assert!(matches!(
            Phases::new(1000.0_f64, 1000.0, 1e-3, 1e-5),
            Err(Error::InvalidInput {
                name: "rho_gas",
                ..
            })
        ));
        assert!(matches!(
            Phases::new(1000.0_f64, 1.0, 1e-3, 2e-3),
            Err(Error::InvalidInput { name: "mu_gas", .. })
        ));
    }
}
