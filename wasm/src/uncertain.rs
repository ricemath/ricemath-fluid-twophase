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
use ricemath_fluid_twophase::{boiling_condensation, chisholm, critical_fittings, flow, friedel};
use ricemath_fluid_twophase::{Float, gradient, separated, void_drift, void_slip};
use ricemath_fluid_twophase_capi::fault_of;

/// Status of an output that has no correct standard deviation.
pub const RM_FLUIDTWOPHASE_WASM_UNAVAILABLE: i32 = 6;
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
    let values = <[f64; N]>::try_from(values).map_err(|_| Fault::BadCall("wrong argument count"))?;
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

const BASIC_NAMES: [&str; 6] = ["x", "rho_liquid", "rho_gas", "mu_liquid", "mu_gas", "slip"];

/// Partial derivatives of `1 / (1 + (1-x)/x * s * rho_gas/rho_liquid)` for the slip `s`.
fn slip_chain(a: &[f64], s: f64) -> [f64; 6] {
    let (x, rho_liquid, rho_gas) = (a[0], a[1], a[2]);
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

/// Partial derivatives of `g / (x + (1-x) g/h)`, `g` at index `ig` and `h` at index `ih`.
fn ratio_mean(a: &[f64], ig: usize, ih: usize) -> [f64; 6] {
    let (x, g, h) = (a[0], a[ig], a[ih]);
    let w = 1.0 - x;
    let den = x + w * (g / h);
    let mut out = [0.0; 6];
    out[0] = -g * (1.0 - g / h) / (den * den);
    out[ig] = 1.0 / den - g * (w / h) / (den * den);
    out[ih] = w * g * g / (h * h * den * den);
    out
}

fn basic_gradient(function: u32, a: &[f64], y: f64) -> [f64; 6] {
    match function {
        0 => slip_chain(a, 1.0),
        1 => ratio_mean(a, 2, 1),
        2 => ratio_mean(a, 4, 3),
        3 => {
            let x = a[0];
            if x <= 0.0 || x >= 1.0 || !y.is_finite() {
                return [f64::INFINITY, 0.0, 0.0, 0.0, 0.0, 0.0];
            }
            [
                -0.9 * y / (x * (1.0 - x)),
                -y / (2.0 * a[1]),
                y / (2.0 * a[2]),
                0.1 * y / a[3],
                -0.1 * y / a[4],
                0.0,
            ]
        }
        _ => slip_chain(a, a[5]),
    }
}

/// The five basic functions: the plain call, its derivatives, independent variance, range note.
fn basic(function: u32, args: &[f64]) -> Result<Done, Fault> {
    let n = if function == 4 { 6 } else { 5 };
    if args.len() != 2 * n {
        return Err(Fault::BadCall("wrong argument count"));
    }
    let (a, u) = args.split_at(n);
    if u.iter().any(|d| !d.is_finite() || *d < 0.0) {
        return Err(own(
            BAD_STD_DEV,
            "std_dev",
            "std_dev is negative, infinite or NaN",
        ));
    }
    let mut y = Vec::new();
    call::<f64>(function, a, &mut y)?;
    let value = y.first().copied().unwrap_or(f64::NAN);
    let g = basic_gradient(function, a, value);
    let mut var = 0.0;
    for i in 0..n {
        if u[i] > 0.0 {
            if !g[i].is_finite() {
                return Err(own(
                    RM_FLUIDTWOPHASE_WASM_UNAVAILABLE,
                    "",
                    "the partial derivative is not finite",
                ));
            }
            var += g[i] * g[i] * u[i] * u[i];
        }
    }
    let mut lo = [0.0; 6];
    let mut hi = [f64::INFINITY; 6];
    (lo[1], hi[2], lo[3], hi[4], hi[0]) = (a[2], a[1], a[4], a[3], 1.0);
    let note = (0..n)
        .position(|i| u[i] > 0.0 && (a[i] - 2.0 * u[i] < lo[i] || a[i] + 2.0 * u[i] > hi[i]))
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
        grad: g[..n].to_vec(),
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
pub fn propagate<T: Float>(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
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
