//! Measured-value C calls: `rm_fluid_twophase_<name>_u` and `rm_fluid_twophase_<name>_f32_u`.
//! No formulas here: each export flattens its measured arguments in plain order and calls the same
//! core `_propagate` function as the `_propagate` exports, so values, notes and errors agree.
//! Output memory is written only on status 0.
#[cfg(feature = "std")]
use crate::Fault;
#[cfg(feature = "std")]
use crate::RM_FLUIDTWOPHASE_PANIC;
use crate::uncertain::{Core, compute, null_fault};
use crate::{RmFluidtwophaseErrorDetail, finish};
use ricemath_fluid_twophase::Float;

/// A value with its standard deviation. Frozen layout: `value` at offset 0, `std_dev` after it.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct Measured<T> {
    /// Nominal value.
    pub value: T,
    /// Standard deviation.
    pub std_dev: T,
}

/// A measured result. Frozen layout: `value`, `std_dev`, then `note` (4 bytes, then padding).
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct MeasuredOut<T> {
    /// Nominal value.
    pub value: T,
    /// Standard deviation.
    pub std_dev: T,
    /// Note: 0 or kind + 256 * (input position + 1).
    pub note: i32,
}

/// Phases with measured fields.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct PhasesU<T> {
    /// Liquid density.
    pub rho_liquid: Measured<T>,
    /// Gas density.
    pub rho_gas: Measured<T>,
    /// Liquid viscosity.
    pub mu_liquid: Measured<T>,
    /// Gas viscosity.
    pub mu_gas: Measured<T>,
}

/// One argument of a measured call, in plain order.
#[derive(Debug, Clone, Copy)]
pub enum Part<T> {
    /// A measured real.
    One(Measured<T>),
    /// A pointer to measured phases, with its argument name.
    Phases(*const PhasesU<T>, &'static str),
}

/// One measured call for both precisions.
///
/// # Safety
/// Phases pointers are null or valid for a read; `out` is null or valid for a write; `detail` is
/// null or writable.
pub unsafe fn measured_call<T: Float, const N: usize, const A: usize>(
    parts: &[Part<T>; A],
    out: *mut MeasuredOut<T>,
    names: &[&'static str; N],
    func: Core<N>,
    detail: *mut RmFluidtwophaseErrorDetail,
) -> i32 {
    let zero = Measured {
        value: T::from_f64(0.0),
        std_dev: T::from_f64(0.0),
    };
    let mut flat = [zero; N];
    let mut k = 0;
    for (position, part) in parts.iter().enumerate() {
        match *part {
            Part::One(m) => {
                if let Some(slot) = flat.get_mut(k) {
                    *slot = m;
                }
                k += 1;
            }
            Part::Phases(p, field) => {
                if p.is_null() {
                    let at = i32::try_from(position).unwrap_or(0);
                    return finish(Err(null_fault(at, field)), detail);
                }
                // SAFETY: nonnull and the caller guarantees a readable aligned struct.
                let ph = unsafe { *p };
                for m in [ph.rho_liquid, ph.rho_gas, ph.mu_liquid, ph.mu_gas] {
                    if let Some(slot) = flat.get_mut(k) {
                        *slot = m;
                    }
                    k += 1;
                }
            }
        }
    }
    if out.is_null() {
        let at = i32::try_from(A).unwrap_or(0);
        return finish(Err(null_fault(at, "out")), detail);
    }
    let values: [f64; N] = core::array::from_fn(|i| flat.get(i).map_or(0.0, |m| m.value.to_f64()));
    let std_devs: [f64; N] =
        core::array::from_fn(|i| flat.get(i).map_or(0.0, |m| m.std_dev.to_f64()));
    #[cfg(feature = "std")]
    let result = match std::panic::catch_unwind(core::panic::AssertUnwindSafe(|| {
        compute(values, std_devs, None, names, func)
    })) {
        Ok(r) => r,
        Err(_) => Err(Fault {
            code: RM_FLUIDTWOPHASE_PANIC,
            field: "",
            reason: "the library had an internal error",
        }),
    };
    #[cfg(not(feature = "std"))]
    let result = compute(values, std_devs, None, names, func);
    match result {
        Ok(done) => {
            // SAFETY: out is nonnull and the caller guarantees it is writable.
            unsafe {
                out.write(MeasuredOut {
                    value: T::from_f64(done.value),
                    std_dev: T::from_f64(done.std_dev),
                    note: done.note,
                });
            }
            finish(Ok(()), detail)
        }
        Err(fault) => finish(Err(fault), detail),
    }
}

type M64 = Measured<f64>;
type M32 = Measured<f32>;
type P64 = PhasesU<f64>;
type P32 = PhasesU<f32>;
type O64 = MeasuredOut<f64>;
type O32 = MeasuredOut<f32>;
type Detail = RmFluidtwophaseErrorDetail;

include!("measured_list.rs");
