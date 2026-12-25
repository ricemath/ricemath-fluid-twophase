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
    ///
    /// # References
    ///
    /// - Kind: definition. Method: `docs/methods/uncertain.md#measurednew`.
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
    ///
    /// # References
    ///
    /// - Kind: definition. Method: `docs/methods/uncertain.md#measuredexact`.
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
    ///
    /// # References
    ///
    /// - Kind: definition. Method: `docs/methods/uncertain.md#measured-accessors`.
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
    ///
    /// # References
    ///
    /// - Kind: definition. Method: `docs/methods/uncertain.md#measured-accessors`.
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

/// Exact equality of two numbers (a NaN is equal to nothing), written with ordering operators.
pub(crate) fn exactly_eq(a: f64, b: f64) -> bool {
    a.partial_cmp(&b) == Some(core::cmp::Ordering::Equal)
}

/// Element `i` of a fixed-size array; NaN when `i` is out of range (no caller passes such an index).
pub(crate) fn at<const N: usize>(a: &[f64; N], i: usize) -> f64 {
    a.get(i).copied().unwrap_or(f64::NAN)
}

/// Element `(i, j)` of a fixed-size matrix; NaN when an index is out of range (no caller passes one).
pub(crate) fn cell<const N: usize>(m: &[[f64; N]; N], i: usize, j: usize) -> f64 {
    m.get(i)
        .and_then(|row| row.get(j))
        .copied()
        .unwrap_or(f64::NAN)
}

/// Store `v` at index `i`; an index out of range changes nothing.
pub(crate) fn set<const N: usize>(a: &mut [f64; N], i: usize, v: f64) {
    if let Some(c) = a.get_mut(i) {
        *c = v;
    }
}

/// The correlation of inputs `i` and `j`: the matrix entry, or the identity when there is no matrix.
pub(crate) fn corr_at<const N: usize>(corr: Option<&[[f64; N]; N]>, i: usize, j: usize) -> f64 {
    match corr {
        Some(r) => cell(r, i, j),
        None => f64::from(u8::from(i == j)),
    }
}

fn check_matrix<const N: usize>(r: &[[f64; N]; N]) -> Result<(), UncertainError> {
    let bad = |reason| Err(UncertainError::BadCorrelation { reason });
    for (i, row) in r.iter().enumerate() {
        for (j, &x) in row.iter().enumerate() {
            if !x.is_finite() {
                return bad("has a value that is not finite");
            }
            if !exactly_eq(x, cell(r, j, i)) {
                return bad("is not symmetric");
            }
        }
        if !exactly_eq(cell(r, i, i), 1.0) {
            return bad("has a diagonal other than 1");
        }
    }
    let mut l = [[0.0_f64; N]; N];
    for j in 0..N {
        let mut s = cell(r, j, j);
        for k in 0..j {
            let x = cell(&l, j, k);
            s -= x * x;
        }
        if s < -TOL {
            return bad("is not positive semidefinite");
        }
        let d = libm::sqrt(if s > 0.0 { s } else { 0.0 });
        for i in (j + 1)..N {
            let mut t = cell(r, i, j);
            for k in 0..j {
                t -= cell(&l, i, k) * cell(&l, j, k);
            }
            if d > TOL {
                if let Some(c) = l.get_mut(i).and_then(|row| row.get_mut(j)) {
                    *c = t / d;
                }
            } else if libm::fabs(t) > 1e-9 {
                return bad("is not positive semidefinite");
            }
        }
        if let Some(c) = l.get_mut(j).and_then(|row| row.get_mut(j)) {
            *c = d;
        }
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
    let u: [f64; N] = m.map(|x| x.std_dev.to_f64());
    let v: [f64; N] = m.map(|x| x.value.to_f64());
    for ((g, ui), reason) in grad.iter().zip(&u).zip(&meta.reasons) {
        if !g.is_finite() && (strict || *ui > 0.0) {
            return Err(UncertainError::Unavailable(Unavailable { reason }));
        }
    }
    let mut var = 0.0;
    for (i, (gi, ui)) in grad.iter().zip(&u).enumerate() {
        for (j, (gj, uj)) in grad.iter().zip(&u).enumerate() {
            if *ui > 0.0 && *uj > 0.0 {
                var += gi * gj * ui * uj * corr_at(corr, i, j);
            }
        }
    }
    let mut std = libm::sqrt(if var > 0.0 { var } else { 0.0 });
    let mut warning = None;
    for ((((vi, ui), lo), hi), name) in v
        .iter()
        .zip(&u)
        .zip(&meta.lo)
        .zip(&meta.hi)
        .zip(&meta.names)
    {
        if *ui > 0.0 && (vi - 2.0 * ui < *lo || vi + 2.0 * ui > *hi) {
            warning = Some(Warning {
                kind: WarningKind::NearLimit,
                input: name,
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
    for (((o, &v), &s), &input) in out.iter_mut().zip(values).zip(std_devs).zip(names) {
        *o = Measured::new(v, s).map_err(|_| UncertainError::BadStdDev { input })?;
    }
    Ok(out)
}

/// The standard deviation of an output with gradient `g`, standard deviations `u` and correlation `corr`.
pub(crate) fn std_of<const N: usize>(
    g: &[f64; N],
    u: &[f64; N],
    corr: Option<&[[f64; N]; N]>,
) -> f64 {
    let mut var = 0.0;
    for (i, (gi, ui)) in g.iter().zip(u).enumerate() {
        for (j, (gj, uj)) in g.iter().zip(u).enumerate() {
            var += gi * gj * ui * uj * corr_at(corr, i, j);
        }
    }
    libm::sqrt(if var > 0.0 { var } else { 0.0 })
}

/// A seam for `eval`: the step of the value and the name of the input that is near it.
pub(crate) type Seam = Option<(f64, &'static str)>;

/// Make the `Meta` of a function from its nominal values `a`. `ph` is the index of the four phase
/// inputs (`rho_liquid`, `rho_gas`, `mu_liquid`, `mu_gas`) when there are some; `unit` lists the inputs
/// with the range 0 to 1; `lows` sets other lower limits (an input not listed has the range 0 to infinity).
pub(crate) fn meta_of<const N: usize>(
    names: [&'static str; N],
    reasons: [&'static str; N],
    a: &[f64; N],
    phases: &[usize],
    unit: &[usize],
    lows: &[(usize, f64)],
) -> Meta<N> {
    let mut lo = [0.0; N];
    let mut hi = [f64::INFINITY; N];
    for &p in phases {
        set(&mut lo, p, at(a, p + 1));
        set(&mut hi, p + 1, at(a, p));
        set(&mut lo, p + 2, at(a, p + 3));
        set(&mut hi, p + 3, at(a, p + 2));
    }
    for &i in unit {
        set(&mut hi, i, 1.0);
    }
    for &(i, v) in lows {
        set(&mut lo, i, v);
    }
    Meta {
        names,
        reasons,
        lo,
        hi,
    }
}

/// Flatten the parts of a call: the real inputs and the four phase inputs in plain order.
pub(crate) fn flat<T: Float, const N: usize>(parts: &[&[Measured<T>]]) -> [Measured<T>; N] {
    let mut out = [Measured::exact(T::ZERO); N];
    for (slot, v) in out.iter_mut().zip(parts.iter().flat_map(|p| p.iter())) {
        *slot = *v;
    }
    out
}

/// Run a `_u` form: `grad` gives the exact partial derivatives at the nominal point.
pub(crate) fn run_u<T: Float, const N: usize>(
    m: [Measured<T>; N],
    meta: &Meta<N>,
    plain: Result<T, Error>,
    grad: impl FnOnce(&[f64; N]) -> [f64; N],
) -> Result<Uncertain<T>, UncertainError> {
    let a: [f64; N] = m.map(|x| x.value.to_f64());
    eval(m, None, meta, plain, grad(&a), None, false).map(|p| p.output)
}

/// Run a `_propagate` form: `grad` gives the exact partial derivatives at the nominal point.
pub(crate) fn run_p<const N: usize>(
    values: &[f64; N],
    std_devs: &[f64; N],
    correlation: Option<&[[f64; N]; N]>,
    meta: &Meta<N>,
    plain: Result<f64, Error>,
    grad: impl FnOnce(&[f64; N]) -> [f64; N],
) -> Result<Propagated<f64, N>, UncertainError> {
    let m = measure_all(values, std_devs, &meta.names)?;
    eval(m, correlation, meta, plain, grad(values), None, true)
}

/// The four properties of the two phases, each with a standard deviation: the uncertain form of
/// [`crate::Phases`]. The nominal values are checked as `Phases::new` checks them.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MeasuredPhases<T> {
    nominal: crate::phases::Phases<T>,
    rho_liquid: Measured<T>,
    rho_gas: Measured<T>,
    mu_liquid: Measured<T>,
    mu_gas: Measured<T>,
}

impl<T: Float> MeasuredPhases<T> {
    /// Make the uncertain phase properties, in the order of `Phases::new`.
    ///
    /// # Usage
    ///
    /// Use it where a `_u` function takes the phases. The nominal values must pass `Phases::new`.
    ///
    /// # Errors
    ///
    /// The error of `Phases::new` for the nominal values.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_fluid_twophase::uncertain::{Measured, MeasuredPhases};
    /// let m = |v: f64| Measured::new(v, v * 0.01).unwrap();
    /// let p = MeasuredPhases::new(m(1000.0), m(1.0), m(1e-3), m(1.8e-5)).unwrap();
    /// assert_eq!(p.phases().rho_gas(), 1.0);
    /// ```
    ///
    /// # See also
    ///
    /// - [`crate::Phases::new`]: the plain constructor.
    ///
    /// # References
    ///
    /// - Kind: definition. Method: `docs/methods/uncertain.md#measuredphasesnew`.
    pub fn new(
        rho_liquid: Measured<T>,
        rho_gas: Measured<T>,
        mu_liquid: Measured<T>,
        mu_gas: Measured<T>,
    ) -> Result<Self, Error> {
        let nominal = crate::phases::Phases::new(
            rho_liquid.value,
            rho_gas.value,
            mu_liquid.value,
            mu_gas.value,
        )?;
        Ok(Self {
            nominal,
            rho_liquid,
            rho_gas,
            mu_liquid,
            mu_gas,
        })
    }

    /// The nominal values as a plain `Phases`.
    ///
    /// # Usage
    ///
    /// Use it to call the plain function with the same nominal values.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_fluid_twophase::uncertain::{Measured, MeasuredPhases};
    /// let m = |v: f64| Measured::exact(v);
    /// let p = MeasuredPhases::new(m(1000.0), m(1.0), m(1e-3), m(1.8e-5)).unwrap();
    /// assert_eq!(p.phases().rho_liquid(), 1000.0);
    /// ```
    ///
    /// # See also
    ///
    /// - [`MeasuredPhases::new`]: the constructor.
    ///
    /// # References
    ///
    /// - Kind: definition. Method: `docs/methods/uncertain.md#measuredphases-accessors`.
    #[must_use]
    pub fn phases(&self) -> crate::phases::Phases<T> {
        self.nominal
    }

    pub(crate) fn parts(&self) -> [Measured<T>; 4] {
        [self.rho_liquid, self.rho_gas, self.mu_liquid, self.mu_gas]
    }
}

impl<T: Float> crate::phases::Phases<T> {
    /// Make the uncertain phase properties: the same as `MeasuredPhases::new`.
    ///
    /// # Usage
    ///
    /// Use it to give the phases to a `_u` function; give one `Measured` for each property.
    ///
    /// # Errors
    ///
    /// The error of `Phases::new` for the nominal values.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_fluid_twophase::Phases;
    /// use ricemath_fluid_twophase::uncertain::Measured;
    /// let m = |v: f64| Measured::exact(v);
    /// assert!(Phases::new_u(m(1000.0), m(1.0), m(1e-3), m(1.8e-5)).is_ok());
    /// ```
    ///
    /// # See also
    ///
    /// - [`Phases::new`](crate::Phases::new): the plain constructor.
    ///
    /// # References
    ///
    /// - Same method as `Phases::new`; see its References.
    pub fn new_u(
        rho_liquid: Measured<T>,
        rho_gas: Measured<T>,
        mu_liquid: Measured<T>,
        mu_gas: Measured<T>,
    ) -> Result<MeasuredPhases<T>, Error> {
        MeasuredPhases::new(rho_liquid, rho_gas, mu_liquid, mu_gas)
    }
}
