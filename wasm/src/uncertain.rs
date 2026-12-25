//! Uncertainty propagation for the numbered calls. No formula of the core is repeated here: the
//! functions that have a `_propagate` form in the core are called through a table; the five basic
//! functions (numbers 0 to 4) have no such form in the core, so their partial derivatives are
//! written here. Inputs are independent (no correlation matrix).
//!
//! The argument list is the values of the plain call, flattened, then one standard deviation for each
//! value. The result list is: value, standard deviation, note, then one partial derivative per value.
//! The note is 0, or the position (from 1) of the input named by a `near_limit` warning.
use super::{Fault, call};
use ricemath_fluid_twophase::uncertain::{Propagated, UncertainError};
use ricemath_fluid_twophase::{Float, basic, gradient, separated, void_drift, void_slip};
use ricemath_fluid_twophase::{boiling_condensation, chisholm, critical_fittings, flow, friedel};
use ricemath_fluid_twophase_capi::fault_of;

/// Status of an output that has no correct standard deviation.
const RM_FLUIDTWOPHASE_WASM_UNAVAILABLE: i32 = 6;
const INVALID_INPUT: i32 = 1;
const BAD_STD_DEV: i32 = INVALID_INPUT + 256 * 2;
const BAD_CORRELATION: i32 = INVALID_INPUT + 256 * 3;

type Core<const N: usize> =
    fn(&[f64; N], &[f64; N], Option<&[[f64; N]; N]>) -> Result<Propagated<f64, N>, UncertainError>;

struct Done {
    value: f64,
    std_dev: f64,
    note: f64,
    grad: Vec<f64>,
}

const fn own(code: i32, field: &'static str, reason: &'static str) -> Fault {
    Fault::Own {
        code,
        field,
        reason,
    }
}

fn fault_of_uncertain(e: &UncertainError, names: &[&str]) -> Fault {
    match e {
        UncertainError::BadStdDev { .. } => own(
            BAD_STD_DEV,
            "std_dev",
            "std_dev is negative, infinite or NaN",
        ),
        UncertainError::BadCorrelation { reason } => own(BAD_CORRELATION, "corr", reason),
        UncertainError::Unavailable(u) => own(RM_FLUIDTWOPHASE_WASM_UNAVAILABLE, "", u.reason),
        UncertainError::Plain(plain) => Fault::Core(fault_of(plain, names)),
        _ => own(5, "", ""),
    }
}

fn run<const N: usize>(
    args: &[f64],
    names: [&'static str; N],
    func: Core<N>,
) -> Result<Done, Fault> {
    let (values, std_devs) = args.split_at(args.len() / 2);
    let values =
        <[f64; N]>::try_from(values).map_err(|_| Fault::BadCall("wrong argument count"))?;
    let std_devs =
        <[f64; N]>::try_from(std_devs).map_err(|_| Fault::BadCall("wrong argument count"))?;
    let out = func(&values, &std_devs, None).map_err(|e| fault_of_uncertain(&e, &names))?;
    let note = out.output.warning.map_or(0.0, |w| {
        names
            .iter()
            .position(|n| *n == w.input)
            .map_or(0.0, |i| f64::from(u32::try_from(i + 1).unwrap_or(0)))
    });
    Ok(Done {
        value: out.output.value,
        std_dev: out.output.std_dev,
        note,
        grad: out.gradient.to_vec(),
    })
}

include!("uncertain_list.rs");

type Six = [f64; 6];

/// Partial derivatives of `1 / (1 + (1-x)/x * s * rho_gas/rho_liquid)` for the slip `s`.
fn slip_chain(a: &Six, s: f64) -> Six {
    let [x, rho_liquid, rho_gas, ..] = *a;
    let w = 1.0 - x;
    let top = rho_liquid * x;
    let d = top + s * w * rho_gas;
    let d2 = d * d;
    [
        rho_liquid * rho_gas * s / d2,
        x * s * w * rho_gas / d2,
        -top * s * w / d2,
        0.0,
        0.0,
        -top * w * rho_gas / d2,
    ]
}

/// Partial derivatives of `g / (x + (1-x) g/h)`; `g` is the density (or viscosity) of the liquid or
/// gas side, `h` the other one. `viscosity` selects the viscosity instead of the density.
fn ratio_mean(a: &Six, viscosity: bool) -> Six {
    let [x, rho_liquid, rho_gas, mu_liquid, mu_gas, _] = *a;
    let (g, h) = if viscosity {
        (mu_gas, mu_liquid)
    } else {
        (rho_gas, rho_liquid)
    };
    let w = 1.0 - x;
    let den = x + w * (g / h);
    let d_g = 1.0 / den - g * (w / h) / (den * den);
    let d_h = w * g * g / (h * h * den * den);
    let d_x = -g * (1.0 - g / h) / (den * den);
    if viscosity {
        [d_x, 0.0, 0.0, d_h, d_g, 0.0]
    } else {
        [d_x, d_h, d_g, 0.0, 0.0, 0.0]
    }
}

fn basic_gradient(function: u32, a: &Six, y: f64) -> Six {
    match function {
        0 => slip_chain(a, 1.0),
        1 => ratio_mean(a, false),
        2 => ratio_mean(a, true),
        3 => {
            let [x, rho_liquid, rho_gas, mu_liquid, mu_gas, _] = *a;
            if x <= 0.0 || x >= 1.0 || !y.is_finite() {
                return [f64::INFINITY, 0.0, 0.0, 0.0, 0.0, 0.0];
            }
            [
                -0.9 * y / (x * (1.0 - x)),
                -y / (2.0 * rho_liquid),
                y / (2.0 * rho_gas),
                0.1 * y / mu_liquid,
                -0.1 * y / mu_gas,
                0.0,
            ]
        }
        _ => slip_chain(a, a.get(5).copied().unwrap_or(1.0)),
    }
}

fn padded(part: &[f64]) -> Six {
    let mut out = [0.0; 6];
    for (slot, v) in out.iter_mut().zip(part) {
        *slot = *v;
    }
    out
}

/// The five basic functions: the plain call, its derivatives, independent variance, range note.
fn basic(function: u32, args: &[f64]) -> Result<Done, Fault> {
    let n = if function == 4 { 6 } else { 5 };
    if args.len() != 2 * n {
        return Err(Fault::BadCall("wrong argument count"));
    }
    let (values, devs) = args.split_at(n);
    if devs.iter().any(|d| !d.is_finite() || *d < 0.0) {
        return Err(own(
            BAD_STD_DEV,
            "std_dev",
            "std_dev is negative, infinite or NaN",
        ));
    }
    let mut y = Vec::new();
    call::<f64>(function, values, &mut y)?;
    let value = y.first().copied().unwrap_or(f64::NAN);
    let (a, u) = (padded(values), padded(devs));
    let g = basic_gradient(function, &a, value);
    let mut var = 0.0;
    for (gi, ui) in g.iter().zip(&u) {
        if *ui > 0.0 {
            if !gi.is_finite() {
                return Err(own(
                    RM_FLUIDTWOPHASE_WASM_UNAVAILABLE,
                    "",
                    "the partial derivative is not finite",
                ));
            }
            var += gi * gi * ui * ui;
        }
    }
    let [_, rho_liquid, rho_gas, mu_liquid, mu_gas, _] = a;
    let lo = [0.0, rho_gas, 0.0, mu_gas, 0.0, 0.0];
    let hi = [
        1.0,
        f64::INFINITY,
        rho_liquid,
        f64::INFINITY,
        mu_liquid,
        f64::INFINITY,
    ];
    let note = a
        .iter()
        .zip(&u)
        .zip(lo.iter().zip(&hi))
        .take(n)
        .position(|((v, d), (low, high))| *d > 0.0 && (v - 2.0 * d < *low || v + 2.0 * d > *high))
        .map_or(0.0, |i| f64::from(u32::try_from(i + 1).unwrap_or(0)));
    let std_dev = var.sqrt();
    if !std_dev.is_finite() {
        return Err(own(
            RM_FLUIDTWOPHASE_WASM_UNAVAILABLE,
            "",
            "the standard deviation is not finite",
        ));
    }
    Ok(Done {
        value,
        std_dev,
        note,
        grad: g.iter().take(n).copied().collect(),
    })
}

fn rounded<T: Float>(x: f64) -> f64 {
    T::from_f64(x).to_f64()
}

/// Runs the propagate form of function number `function`. The values and deviations are rounded to
/// `T` first and the outputs are rounded to `T` once.
///
/// # Errors
/// `BadCall` for a wrong count or an unknown number; `Core` or `Own` for an error of the call.
pub(crate) fn propagate<T: Float>(
    function: u32,
    args: &[f64],
    out: &mut Vec<f64>,
) -> Result<(), Fault> {
    out.clear();
    if args.len() > super::MAX_VALUES {
        return Err(Fault::BadCall("too many values"));
    }
    let args: Vec<f64> = args.iter().map(|x| rounded::<T>(*x)).collect();
    let done = if function <= 4 {
        basic(function, &args)?
    } else {
        dispatch(function, &args).ok_or(Fault::BadCall("unknown function number"))??
    };
    out.push(rounded::<T>(done.value));
    out.push(rounded::<T>(done.std_dev));
    out.push(done.note);
    out.extend(done.grad.iter().map(|g| rounded::<T>(*g)));
    Ok(())
}
