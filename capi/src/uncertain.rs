//! Uncertainty propagation at the C boundary: `<function>_propagate` and `<function>_propagate_f32`.
//! No formulas here: each export calls the `_propagate` function of the core crate (computed in
//! `f64`; the `f32` forms round each output once). Output memory is written only on status 0.
#[cfg(feature = "std")]
use crate::RM_FLUIDTWOPHASE_PANIC;
use crate::{
    Fault, RM_FLUIDTWOPHASE_INVALID_INPUT, RM_FLUIDTWOPHASE_NULL_POINTER,
    RM_FLUIDTWOPHASE_UNKNOWN_ERROR, RmFluidtwophaseErrorDetail, fault_of, finish,
};
use core::ffi::c_char;
use ricemath_fluid_twophase::Float;
use ricemath_fluid_twophase::uncertain::{Propagated, UncertainError};

/// Core status for an output that has no correct standard deviation.
pub const RM_FLUIDTWOPHASE_UNAVAILABLE: i32 = 6;
/// Note kind: an input is near a limit or a seam.
const NOTE_NEAR_LIMIT: i32 = 1;

pub(crate) type Core<const N: usize> =
    fn(&[f64; N], &[f64; N], Option<&[[f64; N]; N]>) -> Result<Propagated<f64, N>, UncertainError>;

/// The pointers of one call, in argument order.
#[derive(Debug, Clone, Copy)]
pub struct Ptrs<T> {
    /// Pointer argument.
    pub values: *const T,
    /// Pointer argument.
    pub std_devs: *const T,
    /// Pointer argument.
    pub corr: *const T,
    /// Pointer argument.
    pub out_value: *mut T,
    /// Pointer argument.
    pub out_std_dev: *mut T,
    /// Pointer argument.
    pub out_note: *mut i32,
    /// Pointer argument.
    pub out_grad: *mut T,
}

pub(crate) struct Done<const N: usize> {
    pub(crate) value: f64,
    pub(crate) std_dev: f64,
    pub(crate) note: i32,
    pub(crate) grad: [f64; N],
}

fn fault_of_uncertain(e: &UncertainError, names: &[&str]) -> Fault {
    match e {
        UncertainError::BadStdDev { .. } => Fault {
            code: RM_FLUIDTWOPHASE_INVALID_INPUT + 256 * 2,
            field: "std_dev",
            reason: "std_dev is negative, infinite or NaN",
        },
        UncertainError::BadCorrelation { reason } => Fault {
            code: RM_FLUIDTWOPHASE_INVALID_INPUT + 256 * 3,
            field: "corr",
            reason,
        },
        UncertainError::Unavailable(u) => Fault {
            code: RM_FLUIDTWOPHASE_UNAVAILABLE,
            field: "",
            reason: u.reason,
        },
        UncertainError::Plain(plain) => fault_of(plain, names),
        _ => Fault {
            code: RM_FLUIDTWOPHASE_UNKNOWN_ERROR,
            field: "",
            reason: "",
        },
    }
}

pub(crate) fn compute<const N: usize>(
    values: [f64; N],
    std_devs: [f64; N],
    matrix: Option<[[f64; N]; N]>,
    names: &[&'static str; N],
    func: Core<N>,
) -> Result<Done<N>, Fault> {
    let out =
        func(&values, &std_devs, matrix.as_ref()).map_err(|e| fault_of_uncertain(&e, names))?;
    let note = out.output.warning.map_or(0, |w| {
        let position = names
            .iter()
            .position(|n| *n == w.input)
            .map_or(0, |i| i + 1);
        NOTE_NEAR_LIMIT + 256 * i32::try_from(position).unwrap_or(0)
    });
    Ok(Done {
        value: out.output.value,
        std_dev: out.output.std_dev,
        note,
        grad: out.gradient,
    })
}

/// Read element `i` as `f64`.
///
/// # Safety
/// `p` is valid for a read at offset `i`.
unsafe fn read<T: Float>(p: *const T, i: usize) -> f64 {
    // SAFETY: the caller guarantees the read.
    // SAFETY: the offset stays inside the caller's array.
    let q = unsafe { p.add(i) };
    // SAFETY: q is valid for a read.
    unsafe { (*q).to_f64() }
}

/// Write element `i`.
///
/// # Safety
/// `p` is valid for a write at offset `i`.
unsafe fn write<T>(p: *mut T, i: usize, v: T) {
    // SAFETY: the caller guarantees the write.
    // SAFETY: the offset stays inside the caller's array.
    let q = unsafe { p.add(i) };
    // SAFETY: q is valid for a write.
    unsafe { *q = v };
}

pub(crate) fn null_fault(position: i32, field: &'static str) -> Fault {
    Fault {
        code: RM_FLUIDTWOPHASE_NULL_POINTER + 256 * (position + 1),
        field,
        reason: "the pointer is null",
    }
}

/// One propagate call for both precisions.
///
/// # Safety
/// Pointers follow the rules of the C header: required ones are null or valid for `N` reads
/// (`N * N` for `corr`) and one write (`N` for `out_grad`).
pub unsafe fn propagate_call<T: Float, const N: usize>(
    p: &Ptrs<T>,
    names: &[&'static str; N],
    func: Core<N>,
    detail: *mut RmFluidtwophaseErrorDetail,
) -> i32 {
    let required = [
        (p.values.is_null(), 0, "values"),
        (p.std_devs.is_null(), 1, "std_devs"),
        (p.out_value.is_null(), 3, "out_value"),
        (p.out_std_dev.is_null(), 4, "out_std_dev"),
        (p.out_note.is_null(), 5, "out_note"),
    ];
    for (null, position, field) in required {
        if null {
            return finish(Err(null_fault(position, field)), detail);
        }
    }
    // SAFETY: values and std_devs are nonnull and the caller guarantees N readable numbers.
    let values: [f64; N] = core::array::from_fn(|i| unsafe { read(p.values, i) });
    // SAFETY: as above for std_devs.
    let std_devs: [f64; N] = core::array::from_fn(|i| unsafe { read(p.std_devs, i) });
    let matrix = (!p.corr.is_null()).then(|| {
        // SAFETY: a nonnull corr has N * N readable numbers, row-major.
        core::array::from_fn(|i| core::array::from_fn(|j| unsafe { read(p.corr, i * N + j) }))
    });
    #[cfg(feature = "std")]
    let result = match std::panic::catch_unwind(core::panic::AssertUnwindSafe(|| {
        compute(values, std_devs, matrix, names, func)
    })) {
        Ok(r) => r,
        Err(_) => Err(Fault {
            code: RM_FLUIDTWOPHASE_PANIC,
            field: "",
            reason: "the library had an internal error",
        }),
    };
    #[cfg(not(feature = "std"))]
    let result = compute(values, std_devs, matrix, names, func);
    match result {
        Ok(done) => {
            // SAFETY: the required output pointers are nonnull and writable (checked above).
            unsafe { write(p.out_value, 0, T::from_f64(done.value)) };
            // SAFETY: as above.
            unsafe { write(p.out_std_dev, 0, T::from_f64(done.std_dev)) };
            // SAFETY: as above.
            unsafe { write(p.out_note, 0, done.note) };
            if !p.out_grad.is_null() {
                for (i, g) in done.grad.iter().enumerate() {
                    // SAFETY: a nonnull out_grad has N writable numbers.
                    unsafe { write(p.out_grad, i, T::from_f64(*g)) };
                }
            }
            finish(Ok(()), detail)
        }
        Err(fault) => finish(Err(fault), detail),
    }
}

macro_rules! propagate {
    ($doc:literal, $wide:ident, $small:ident, $core:path, $n:literal, [$($name:literal),*]) => {
        propagate!(@one $doc, $wide, f64, $core, $n, [$($name),*]);
        propagate!(@one $doc, $small, f32, $core, $n, [$($name),*]);
    };
    (@one $doc:literal, $name:ident, $t:ty, $core:path, $n:literal, [$($input:literal),*]) => {
        #[doc = $doc]
        /// # Safety
        /// `values` and `std_devs` are valid for N reads, `corr` is null or valid for N * N reads,
        /// the outputs are writable (`out_grad` null or N writes), `detail` is null or writable.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(
            values: *const $t,
            std_devs: *const $t,
            corr: *const $t,
            out_value: *mut $t,
            out_std_dev: *mut $t,
            out_note: *mut i32,
            out_grad: *mut $t,
            detail: *mut RmFluidtwophaseErrorDetail,
        ) -> i32 {
            let ptrs = Ptrs { values, std_devs, corr, out_value, out_std_dev, out_note, out_grad };
            let names: [&'static str; $n] = [$($input),*];
            // SAFETY: the caller guarantees the pointer rules of this export.
            unsafe { propagate_call::<$t, $n>(&ptrs, &names, $core, detail) }
        }
    };
}

include!("uncertain_list.rs");

macro_rules! texts {
    ($label:literal; $($n:literal)*) => {
        [$(concat!($label, ": input ", $n, " is within two standard deviations of a limit or a seam\0")),*]
    };
}
const NEAR: [&str; 16] =
    texts!("near_limit"; "1" "2" "3" "4" "5" "6" "7" "8" "9" "10" "11" "12" "13" "14" "15" "16");
const GONE: [&str; 16] =
    texts!("unavailable"; "1" "2" "3" "4" "5" "6" "7" "8" "9" "10" "11" "12" "13" "14" "15" "16");

fn note_str(note: i32) -> &'static str {
    let kind = note & 255;
    let position = usize::try_from(note >> 8).unwrap_or(0);
    if note == 0 {
        return "nothing to report\0";
    }
    if note < 0 || !(kind == 1 || kind == 2) {
        return "unknown note\0";
    }
    let table = if kind == 1 { &NEAR } else { &GONE };
    match position {
        0 if kind == 1 => "near_limit: a seam with no named input\0",
        0 => "unavailable: no named input\0",
        1..=16 => table.get(position - 1).copied().unwrap_or("unknown note\0"),
        _ if kind == 1 => "near_limit: an input above position 16\0",
        _ => "unavailable: an input above position 16\0",
    }
}

/// Static NUL-terminated text for a note; never free it.
#[unsafe(no_mangle)]
pub extern "C" fn rm_fluidtwophase_note_text(note: i32) -> *const c_char {
    note_str(note).as_ptr().cast()
}

/// Same as `rm_fluidtwophase_note_text`.
#[unsafe(no_mangle)]
pub extern "C" fn rm_fluid_twophase_note_text(note: i32) -> *const c_char {
    note_str(note).as_ptr().cast()
}
