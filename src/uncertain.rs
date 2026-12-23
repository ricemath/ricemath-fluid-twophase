//! Numbers with an uncertainty: the types of the `_u` and `_propagate` functions.
//!
//! A caller who wants no uncertainty never meets this module. The `_u` form of a function takes
//! one [`Measured`] (value and standard deviation) for each real input, in the order of the plain
//! function, and returns an [`Uncertain`] result. The value has the bits of the plain result.
//! The variance of the output is the sum over `i` and `j` of `g[i] g[j] u[i] u[j] r[i][j]`
//! (`g` the partial derivatives, `u` the standard deviations, `r` the correlation matrix, the
//! identity when none is given). Calculation is in `f64`; an `f32` result is rounded once.
//!
//! ```
//! use ricemath_fluid_twophase::boiling_condensation::chen_suppression_factor_u;
//! use ricemath_fluid_twophase::uncertain::Measured;
//!
//! let re = Measured::new(5.0e4_f64, 1.0e3).unwrap();
//! let result = chen_suppression_factor_u(re).unwrap();
//! assert!(result.std_dev > 0.0);
//! ```

#![expect(
    clippy::indexing_slicing,
    clippy::float_cmp,
    reason = "fixed-size arrays with indices below N; a correlation matrix must be exactly symmetric with an exact diagonal of 1"
)]

use crate::error::Error;
use crate::float::Float;
use core::fmt;

/// A real input with its standard deviation. The fields are private; `new` checks the standard
/// deviation and does not check the value (the function that receives it checks the range).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Measured<T> {
    value: T,
    std_dev: T,
}

impl<T: Float> Measured<T> {
    /// Make a measured number. A negative, infinite or NaN `std_dev` gives
    /// [`UncertainError::BadStdDev`].
    ///
    /// # Usage
    ///
    /// Use it for each real input of a `_u` function. `std_dev` has the unit of `value`.
    ///
    /// # Errors
    ///
    /// [`UncertainError::BadStdDev`] when `std_dev` is negative, infinite or NaN.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_fluid_twophase::uncertain::Measured;
    /// let m = Measured::new(2.0_f64, 0.1).unwrap();
    /// assert_eq!((m.value(), m.std_dev()), (2.0, 0.1));
    /// assert!(Measured::new(2.0_f64, -0.1).is_err());
    /// ```
    ///
    /// # See also
    ///
    /// - [`Measured::exact`]: a number with no uncertainty.
    pub fn new(value: T, std_dev: T) -> Result<Self, UncertainError> {
        if std_dev.is_finite() && std_dev >= T::ZERO {
            Ok(Self { value, std_dev })
        } else {
            Err(UncertainError::BadStdDev { input: "" })
        }
    }

    /// An exact number: its standard deviation is 0.
    ///
    /// # Usage
    ///
    /// Use it for an input that has no uncertainty in a `_u` call.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_fluid_twophase::uncertain::Measured;
    /// assert_eq!(Measured::exact(3.0_f64).std_dev(), 0.0);
    /// ```
    ///
    /// # See also
    ///
    /// - [`Measured::new`]: a number with a standard deviation.
    pub fn exact(value: T) -> Self {
        Self {
            value,
            std_dev: T::ZERO,
        }
    }

    /// The nominal value.
    ///
    /// # Usage
    ///
    /// Read the value that was given to `new` or `exact`.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_fluid_twophase::uncertain::Measured;
    /// assert_eq!(Measured::exact(3.0_f64).value(), 3.0);
    /// ```
    ///
    /// # See also
    ///
    /// - [`Measured::std_dev`]: the standard deviation.
    pub fn value(&self) -> T {
        self.value
    }

    /// The standard deviation.
    ///
    /// # Usage
    ///
    /// Read the standard deviation that was given to `new` (0 for `exact`).
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_fluid_twophase::uncertain::Measured;
    /// assert_eq!(Measured::new(1.0_f64, 0.5).unwrap().std_dev(), 0.5);
    /// ```
    ///
    /// # See also
    ///
    /// - [`Measured::value`]: the nominal value.
    pub fn std_dev(&self) -> T {
        self.std_dev
    }
}

/// The kind of a warning.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum WarningKind {
    /// Nominal value plus or minus 2 standard deviations leaves a range or crosses a corner.
    NearLimit,
}

/// A warning that names an input.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Warning {
    /// The kind of the warning.
    pub kind: WarningKind,
    /// The name of the input.
    pub input: &'static str,
}

impl fmt::Display for Warning {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.kind {
            WarningKind::NearLimit => write!(f, "near_limit: {}", self.input),
        }
    }
}

/// The result of a `_u` function: value, standard deviation and an optional warning.
#[must_use]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Uncertain<T> {
    /// The value, with the bits of the plain result.
    pub value: T,
    /// The standard deviation, in the unit of the value.
    pub std_dev: T,
    /// A warning, when one applies.
    pub warning: Option<Warning>,
}

impl<T: fmt::Display> fmt::Display for Uncertain<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} +/- {}", self.value, self.std_dev)?;
        if let Some(w) = &self.warning {
            write!(f, " (warning: {w})")?;
        }
        Ok(())
    }
}

/// An output that has no correct standard deviation, with the reason.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Unavailable {
    /// The reason.
    pub reason: &'static str,
}

impl fmt::Display for Unavailable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "unavailable: {}", self.reason)
    }
}

/// One output of a function with more outputs.
pub type Field<T> = Result<Uncertain<T>, Unavailable>;

/// The error of an uncertain call.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum UncertainError {
    /// A standard deviation that is negative, infinite or NaN.
    BadStdDev {
        /// The input; empty when not known.
        input: &'static str,
    },
    /// A correlation matrix that is not valid.
    BadCorrelation {
        /// What is wrong.
        reason: &'static str,
    },
    /// The only output is unavailable.
    Unavailable(Unavailable),
    /// The plain call gives this error.
    Plain(Error),
}

impl fmt::Display for UncertainError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BadStdDev { input: "" } => write!(f, "std_dev is negative, infinite or NaN"),
            Self::BadStdDev { input } => {
                write!(f, "std_dev of input `{input}` is negative, infinite or NaN")
            }
            Self::BadCorrelation { reason } => write!(f, "correlation matrix {reason}"),
            Self::Unavailable(u) => u.fmt(f),
            Self::Plain(e) => e.fmt(f),
        }
    }
}

impl core::error::Error for UncertainError {}

impl From<Error> for UncertainError {
    fn from(e: Error) -> Self {
        Self::Plain(e)
    }
}

/// The result of a `_propagate` form with one output: the output and the full gradient.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Propagated<T, const N: usize> {
    /// The output.
    pub output: Uncertain<T>,
    /// The partial derivative for each input, also of an exact input.
    pub gradient: [T; N],
}

/// Names, reasons and ranges of the inputs of one function.
pub(crate) struct Meta<const N: usize> {
    pub names: [&'static str; N],
    pub reasons: [&'static str; N],
    pub lo: [f64; N],
    pub hi: [f64; N],
}

/// Build the reason strings that name each input.
macro_rules! no_slope {
    ($($name:literal),+) => {
        [$(concat!("no finite single slope for input ", $name)),+]
    };
}
pub(crate) use no_slope;

const TOL: f64 = 1e-12;

fn check_matrix<const N: usize>(r: &[[f64; N]; N]) -> Result<(), UncertainError> {
    let bad = |reason| Err(UncertainError::BadCorrelation { reason });
    for i in 0..N {
        for j in 0..N {
            if !r[i][j].is_finite() {
                return bad("has a value that is not finite");
            }
            if r[i][j] != r[j][i] {
                return bad("is not symmetric");
            }
        }
        if r[i][i] != 1.0 {
            return bad("has a diagonal other than 1");
        }
    }
    let mut l = [[0.0_f64; N]; N];
    for j in 0..N {
        let mut s = r[j][j];
        for x in &l[j][..j] {
            s -= x * x;
        }
        if s < -TOL {
            return bad("is not positive semidefinite");
        }
        let d = libm::sqrt(if s > 0.0 { s } else { 0.0 });
        for i in (j + 1)..N {
            let mut t = r[i][j];
            for k in 0..j {
                t -= l[i][k] * l[j][k];
            }
            if d > TOL {
                l[i][j] = t / d;
            } else if libm::fabs(t) > 1e-9 {
                return bad("is not positive semidefinite");
            }
        }
        l[j][j] = d;
    }
    Ok(())
}

/// The common part of every `_u` and `_propagate` function.
///
/// `plain` is the result of the plain call (its bits are kept), `grad` the exact partial
/// derivatives in `f64`. `seam` is the step of a corner and the input that names it.
/// `strict` is true for `_propagate`, which promises the full gradient.
pub(crate) fn eval<T: Float, const N: usize>(
    m: [Measured<T>; N],
    corr: Option<&[[f64; N]; N]>,
    meta: &Meta<N>,
    plain: Result<T, Error>,
    mut grad: [f64; N],
    seam: Option<(f64, &'static str)>,
    strict: bool,
) -> Result<Propagated<T, N>, UncertainError> {
    if let Some(r) = corr {
        check_matrix(r)?;
    }
    let value = plain?;
    let u: [f64; N] = core::array::from_fn(|i| m[i].std_dev.to_f64());
    let v: [f64; N] = core::array::from_fn(|i| m[i].value.to_f64());
    for i in 0..N {
        if !grad[i].is_finite() && (strict || u[i] > 0.0) {
            return Err(UncertainError::Unavailable(Unavailable {
                reason: meta.reasons[i],
            }));
        }
    }
    let mut var = 0.0;
    for i in 0..N {
        for j in 0..N {
            if u[i] > 0.0 && u[j] > 0.0 {
                let r = match corr {
                    Some(r) => r[i][j],
                    None => f64::from(u8::from(i == j)),
                };
                var += grad[i] * grad[j] * u[i] * u[j] * r;
            }
        }
    }
    let mut std = libm::sqrt(if var > 0.0 { var } else { 0.0 });
    let mut warning = None;
    for i in 0..N {
        if u[i] > 0.0 && (v[i] - 2.0 * u[i] < meta.lo[i] || v[i] + 2.0 * u[i] > meta.hi[i]) {
            warning = Some(Warning {
                kind: WarningKind::NearLimit,
                input: meta.names[i],
            });
            break;
        }
    }
    if let Some((s, input)) = seam {
        if std > 0.0 {
            let total = std + s;
            let scale = total / std;
            for g in &mut grad {
                *g *= scale;
            }
            std = total;
            warning = Some(Warning {
                kind: WarningKind::NearLimit,
                input,
            });
        }
    }
    if !std.is_finite() {
        return Err(UncertainError::Unavailable(Unavailable {
            reason: "the standard deviation is not finite",
        }));
    }
    Ok(Propagated {
        output: Uncertain {
            value,
            std_dev: T::from_f64(std),
            warning,
        },
        gradient: grad.map(T::from_f64),
    })
}

/// Make the measured inputs of a `_propagate` call, naming the input of a bad `std_dev`.
pub(crate) fn measure_all<const N: usize>(
    values: &[f64; N],
    std_devs: &[f64; N],
    names: &[&'static str; N],
) -> Result<[Measured<f64>; N], UncertainError> {
    let mut out = [Measured::exact(0.0); N];
    for i in 0..N {
        out[i] = Measured::new(values[i], std_devs[i])
            .map_err(|_| UncertainError::BadStdDev { input: names[i] })?;
    }
    Ok(out)
}
