//! Plain C ABI for WebAssembly: one numbered call export for f64 and one for f32, no import.
//! The host writes the argument list, calls, then reads the result list or the error record.
//! The module has no formula of its own: `call` runs the core function.
use core::cell::RefCell;
use core::ffi::{CStr, c_char};
use ricemath_fluid_twophase::{Error, Float, Phases};
use ricemath_fluid_twophase::{basic, chisholm, flow, friedel};
use ricemath_fluid_twophase_capi::{RmFluidtwophaseErrorDetail, fault_of};

/// Status of a call that the module refuses before it runs a core function.
pub const RM_FLUIDTWOPHASE_WASM_BAD_CALL: i32 = 100;
/// Largest number of values in an argument list.
pub const MAX_VALUES: usize = 16_777_216;

/// Function names. The index is the function number: first the C library exports in their order
/// in `capi/src/lib.rs`, then the other public functions of the core in source order.
pub const FUNCTION_NAMES: [&CStr; 47] = [
    c"homogeneous_void_fraction",
    c"homogeneous_density",
    c"mcadams_viscosity",
    c"lockhart_martinelli_xtt",
    c"slip_void_fraction",
    c"zivi_void_fraction",
    c"chisholm_void_fraction",
    c"smith_void_fraction",
    c"armand_void_fraction",
    c"lockhart_martinelli_void_fraction",
    c"martinelli_parameter",
    c"chisholm_liquid_multiplier",
    c"chisholm_gas_multiplier",
    c"lockhart_martinelli_gradient",
    c"equilibrium_quality",
    c"two_phase_froude_number",
    c"two_phase_weber_number",
    c"friction_gradient",
    c"muller_steinhagen_heck_gradient",
    c"superficial_gas_velocity",
    c"superficial_liquid_velocity",
    c"slip_quality",
    c"slip_ratio",
    c"friedel_multiplier",
    c"void_weighted_density",
    c"momentum_density",
    c"hydrostatic_gradient",
    c"gas_velocity",
    c"liquid_velocity",
    c"drift_flux_void_fraction",
    c"rouhani_axelsson_void_fraction",
    c"chisholm_b_coefficient",
    c"chisholm_b_multiplier",
    c"chisholm_b_gradient",
    c"drift_flux_quality",
    c"total_superficial_velocity",
    c"fauske_void_fraction",
    c"huq_loth_void_fraction",
    c"baroczy_void_fraction",
    c"gronnerud_multiplier",
    c"gronnerud_gradient",
    c"gregory_scott_void_fraction",
    c"nicklin_wilkes_davidson_void_fraction",
    c"dix_void_fraction",
    c"rouhani_axelsson_2_void_fraction",
    c"acceleration_pressure_change",
    c"homogeneous_acceleration_pressure_change",
];

/// Why a call gave no result.
#[derive(Clone, Copy, Debug)]
pub enum Fault {
    /// The call is refused: wrong count, unknown number, or too many values.
    BadCall(&'static str),
    /// A core error with its C code and detail.
    Core(ricemath_fluid_twophase_capi::Fault),
}

/// Argument names of a function of this part. `phases` stands for four values.
fn inputs(function: u32) -> Option<&'static [&'static str]> {
    Some(match function {
        0..=3 => &["x", "phases"],
        4 => &["x", "phases", "slip"],
        10 => &["dp_liquid", "dp_gas"],
        11 | 12 => &["martinelli", "c"],
        13 => &["dp_liquid", "dp_gas", "c"],
        14 => &["enthalpy", "h_liquid", "h_gas"],
        15 => &["mass_flux", "density", "diameter", "g"],
        16 => &["mass_flux", "density", "diameter", "sigma"],
        19 | 20 | 35 => &["x", "phases", "mass_flux"],
        21 => &["alpha", "phases", "slip"],
        22 => &["x", "alpha", "phases"],
        23 => &[
            "x",
            "phases",
            "sigma",
            "mass_flux",
            "diameter",
            "f_liquid_only",
            "f_gas_only",
            "g",
        ],
        31 => &["gamma", "mass_flux"],
        32 | 33 => &["x", "dp_liquid_only", "dp_gas_only", "mass_flux"],
        34 => &["alpha", "phases", "mass_flux", "c0", "drift_velocity"],
        _ => return None,
    })
}

/// Runs one function. The argument list is f64; each value is converted to `T` first.
/// A list of `phases` is four values: `rho_liquid`, `rho_gas`, `mu_liquid`, `mu_gas`.
///
/// # Errors
/// `BadCall` for a wrong count, an unknown number or too many values; `Core` for a core error.
pub fn call<T: Float>(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    out.clear();
    if args.len() > MAX_VALUES {
        return Err(Fault::BadCall("too many values"));
    }
    let names = inputs(function).ok_or(Fault::BadCall("unknown function number"))?;
    let at = names.iter().position(|n| *n == "phases");
    if args.len() != names.len() + 3 * usize::from(at.is_some()) {
        return Err(Fault::BadCall("wrong argument count"));
    }
    let value = |i: usize| T::from_f64(args.get(i).copied().unwrap_or(0.0));
    // Argument of name index `i`: values after `phases` are shifted by three.
    let a = |i: usize| value(i + 3 * usize::from(at.is_some_and(|p| i > p)));
    let phases = match at {
        Some(p) => Phases::new(value(p), value(p + 1), value(p + 2), value(p + 3)),
        None => Err(Error::NoValue {
            reason: "no phases",
        }),
    };
    let run = || -> Result<T, Error> {
        match function {
            0 => basic::homogeneous_void_fraction(a(0), phases?),
            1 => basic::homogeneous_density(a(0), phases?),
            2 => basic::mcadams_viscosity(a(0), phases?),
            3 => basic::lockhart_martinelli_xtt(a(0), phases?),
            4 => basic::slip_void_fraction(a(0), phases?, a(2)),
            10 => chisholm::martinelli_parameter(a(0), a(1)),
            11 => chisholm::chisholm_liquid_multiplier(a(0), a(1)),
            12 => chisholm::chisholm_gas_multiplier(a(0), a(1)),
            13 => chisholm::lockhart_martinelli_gradient(a(0), a(1), a(2)),
            14 => flow::equilibrium_quality(a(0), a(1), a(2)),
            15 => friedel::two_phase_froude_number(a(0), a(1), a(2), a(3)),
            16 => friedel::two_phase_weber_number(a(0), a(1), a(2), a(3)),
            19 => flow::superficial_gas_velocity(a(0), phases?, a(2)),
            20 => flow::superficial_liquid_velocity(a(0), phases?, a(2)),
            21 => flow::slip_quality(a(0), phases?, a(2)),
            22 => flow::slip_ratio(a(0), a(1), phases?),
            23 => friedel::friedel_multiplier(a(0), phases?, a(2), a(3), a(4), a(5), a(6), a(7)),
            31 => chisholm::chisholm_b_coefficient(a(0), a(1)),
            32 => chisholm::chisholm_b_multiplier(a(0), a(1), a(2), a(3)),
            33 => chisholm::chisholm_b_gradient(a(0), a(1), a(2), a(3)),
            34 => flow::drift_flux_quality(a(0), phases?, a(2), a(3), a(4)),
            35 => flow::total_superficial_velocity(a(0), phases?, a(2)),
            _ => Err(Error::NoValue {
                reason: "unknown function number",
            }),
        }
    };
    match run() {
        Ok(y) => {
            out.push(y.to_f64());
            Ok(())
        }
        Err(e) => Err(Fault::Core(fault_of(&e, names))),
    }
}

const EMPTY_DETAIL: RmFluidtwophaseErrorDetail = RmFluidtwophaseErrorDetail {
    code: 0,
    set: 0,
    expected: 0,
    found: 0,
    index: 0,
    expected_value: 0.0,
    found_value: 0.0,
    field: [0; 32],
    reason: [0; 128],
};

fn detail_of(fault: &Fault) -> RmFluidtwophaseErrorDetail {
    match fault {
        Fault::Core(f) => f.detail(),
        Fault::BadCall(reason) => {
            let mut detail = EMPTY_DETAIL;
            detail.code = RM_FLUIDTWOPHASE_WASM_BAD_CALL;
            for (slot, byte) in detail.reason.iter_mut().zip(reason.bytes().take(127)) {
                *slot = c_char::from_ne_bytes([byte]);
            }
            detail
        }
    }
}

struct State {
    args: Vec<f64>,
    result: Vec<f64>,
    detail: RmFluidtwophaseErrorDetail,
}

std::thread_local! {
    static STATE: RefCell<State> = const {
        RefCell::new(State { args: Vec::new(), result: Vec::new(), detail: EMPTY_DETAIL })
    };
}

fn with_state<R>(default: R, f: impl FnOnce(&mut State) -> R) -> R {
    STATE.with(|cell| cell.try_borrow_mut().map_or(default, |mut s| f(&mut s)))
}

/// A linear-memory address: the pointer as a 32-bit integer (zero if it does not fit).
fn address<T>(ptr: *const T) -> u32 {
    u32::try_from(ptr.addr()).unwrap_or(0)
}

fn run_call<T: Float>(function: u32) -> i32 {
    with_state(RM_FLUIDTWOPHASE_WASM_BAD_CALL, |s| {
        match call::<T>(function, &s.args, &mut s.result) {
            Ok(()) => {
                s.detail = EMPTY_DETAIL;
                0
            }
            Err(fault) => {
                s.result.clear();
                s.detail = detail_of(&fault);
                s.detail.code
            }
        }
    })
}

/// Sizes the argument list to `count` values and returns its address (0 if `count` is too large).
#[unsafe(no_mangle)]
pub extern "C" fn rm_fluidtwophase_wasm_args(count: u32) -> u32 {
    let count = usize::try_from(count).unwrap_or(usize::MAX);
    if count > MAX_VALUES {
        return 0;
    }
    with_state(0, |s| {
        s.args.clear();
        s.args.resize(count, 0.0);
        address(s.args.as_ptr())
    })
}

/// Runs function number `function` in f64. Returns the status: 0, a C code, or 100.
#[unsafe(no_mangle)]
pub extern "C" fn rm_fluidtwophase_wasm_call(function: u32) -> i32 {
    run_call::<f64>(function)
}

/// Runs function number `function` with each argument rounded to f32. Status as for f64.
#[unsafe(no_mangle)]
pub extern "C" fn rm_fluidtwophase_wasm_call_f32(function: u32) -> i32 {
    run_call::<f32>(function)
}

/// Address of the result list (f64 values).
#[unsafe(no_mangle)]
pub extern "C" fn rm_fluidtwophase_wasm_result_ptr() -> u32 {
    with_state(0, |s| address(s.result.as_ptr()))
}

/// Number of values in the result list.
#[unsafe(no_mangle)]
pub extern "C" fn rm_fluidtwophase_wasm_result_len() -> u32 {
    with_state(0, |s| u32::try_from(s.result.len()).unwrap_or(0))
}

/// Address of the detail record of the last call (the C library layout).
#[unsafe(no_mangle)]
pub extern "C" fn rm_fluidtwophase_wasm_error_ptr() -> u32 {
    with_state(0, |s| address(&raw const s.detail))
}

/// Number of function numbers.
#[unsafe(no_mangle)]
pub extern "C" fn rm_fluidtwophase_wasm_function_count() -> u32 {
    u32::try_from(FUNCTION_NAMES.len()).unwrap_or(0)
}

/// Address of the NUL-terminated name of a function, or 0 for an unknown number.
#[unsafe(no_mangle)]
pub extern "C" fn rm_fluidtwophase_wasm_function_name(function: u32) -> u32 {
    usize::try_from(function)
        .ok()
        .and_then(|i| FUNCTION_NAMES.get(i))
        .map_or(0, |name| address(name.as_ptr()))
}

/// Address of the NUL-terminated name of a status (`bad_call` for 100).
#[unsafe(no_mangle)]
pub extern "C" fn rm_fluidtwophase_wasm_status_name(status: i32) -> u32 {
    if status == RM_FLUIDTWOPHASE_WASM_BAD_CALL {
        address(c"bad_call".as_ptr())
    } else {
        address(ricemath_fluid_twophase_capi::rm_fluidtwophase_error_kind_name(status))
    }
}

/// Address of the NUL-terminated core version string.
#[unsafe(no_mangle)]
pub extern "C" fn rm_fluidtwophase_wasm_version() -> u32 {
    address(ricemath_fluid_twophase_capi::rm_fluidtwophase_version())
}

#[cfg(test)]
mod tests {
    use super::*;
    use ricemath_fluid_twophase::Phases;

    const PHASES: [f64; 4] = [1000.0, 1.2, 1e-3, 1e-5];

    fn phases<T: Float>() -> Result<Phases<T>, Error> {
        Phases::new(
            T::from_f64(PHASES[0]),
            T::from_f64(PHASES[1]),
            T::from_f64(PHASES[2]),
            T::from_f64(PHASES[3]),
        )
    }

    fn join(before: &[f64], after: &[f64]) -> Vec<f64> {
        [before, &PHASES, after].concat()
    }

    /// One valid call per function of this part: number, argument list, core result.
    fn rows<T: Float>() -> Result<Vec<(u32, Vec<f64>, T)>, Error> {
        let f = T::from_f64;
        let p = phases::<T>()?;
        Ok(vec![
            (
                0,
                join(&[0.3], &[]),
                basic::homogeneous_void_fraction(f(0.3), p)?,
            ),
            (1, join(&[0.3], &[]), basic::homogeneous_density(f(0.3), p)?),
            (2, join(&[0.3], &[]), basic::mcadams_viscosity(f(0.3), p)?),
            (
                3,
                join(&[0.3], &[]),
                basic::lockhart_martinelli_xtt(f(0.3), p)?,
            ),
            (
                4,
                join(&[0.3], &[2.0]),
                basic::slip_void_fraction(f(0.3), p, f(2.0))?,
            ),
            (
                10,
                vec![300.0, 150.0],
                chisholm::martinelli_parameter(f(300.0), f(150.0))?,
            ),
            (
                11,
                vec![0.5, 20.0],
                chisholm::chisholm_liquid_multiplier(f(0.5), f(20.0))?,
            ),
            (
                12,
                vec![0.5, 20.0],
                chisholm::chisholm_gas_multiplier(f(0.5), f(20.0))?,
            ),
            (
                13,
                vec![300.0, 150.0, 20.0],
                chisholm::lockhart_martinelli_gradient(f(300.0), f(150.0), f(20.0))?,
            ),
            (
                14,
                vec![2e5, 1e5, 2.7e6],
                flow::equilibrium_quality(f(2e5), f(1e5), f(2.7e6))?,
            ),
            (
                15,
                vec![300.0, 50.0, 0.05, 9.81],
                friedel::two_phase_froude_number(f(300.0), f(50.0), f(0.05), f(9.81))?,
            ),
            (
                16,
                vec![300.0, 50.0, 0.05, 0.07],
                friedel::two_phase_weber_number(f(300.0), f(50.0), f(0.05), f(0.07))?,
            ),
            (
                19,
                join(&[0.3], &[300.0]),
                flow::superficial_gas_velocity(f(0.3), p, f(300.0))?,
            ),
            (
                20,
                join(&[0.3], &[300.0]),
                flow::superficial_liquid_velocity(f(0.3), p, f(300.0))?,
            ),
            (
                21,
                join(&[0.4], &[2.0]),
                flow::slip_quality(f(0.4), p, f(2.0))?,
            ),
            (
                22,
                join(&[0.3, 0.4], &[]),
                flow::slip_ratio(f(0.3), f(0.4), p)?,
            ),
            (
                23,
                join(&[0.3], &[0.07, 300.0, 0.05, 0.02, 0.019, 9.81]),
                friedel::friedel_multiplier(
                    f(0.3),
                    p,
                    f(0.07),
                    f(300.0),
                    f(0.05),
                    f(0.02),
                    f(0.019),
                    f(9.81),
                )?,
            ),
            (
                31,
                vec![5.0, 800.0],
                chisholm::chisholm_b_coefficient(f(5.0), f(800.0))?,
            ),
            (
                32,
                vec![0.3, 2000.0, 500.0, 800.0],
                chisholm::chisholm_b_multiplier(f(0.3), f(2000.0), f(500.0), f(800.0))?,
            ),
            (
                33,
                vec![0.3, 2000.0, 500.0, 800.0],
                chisholm::chisholm_b_gradient(f(0.3), f(2000.0), f(500.0), f(800.0))?,
            ),
            (
                34,
                join(&[0.4], &[300.0, 1.2, 0.2]),
                flow::drift_flux_quality(f(0.4), p, f(300.0), f(1.2), f(0.2))?,
            ),
            (
                35,
                join(&[0.3], &[300.0]),
                flow::total_superficial_velocity(f(0.3), p, f(300.0))?,
            ),
        ])
    }

    fn state_result() -> Vec<f64> {
        with_state(Vec::new(), |s| s.result.clone())
    }

    fn state_detail() -> RmFluidtwophaseErrorDetail {
        with_state(EMPTY_DETAIL, |s| s.detail)
    }

    fn set_args(args: &[f64]) {
        with_state((), |s| s.args = args.to_vec());
    }

    fn field(detail: &RmFluidtwophaseErrorDetail) -> String {
        let bytes: Vec<u8> = detail
            .field
            .iter()
            .take_while(|c| **c != 0)
            .map(|c| c.to_ne_bytes()[0])
            .collect();
        String::from_utf8_lossy(&bytes).into_owned()
    }

    #[test]
    fn each_function_gives_the_core_bits_f64() -> Result<(), Error> {
        for (n, args, core) in rows::<f64>()? {
            set_args(&args);
            assert_eq!(rm_fluidtwophase_wasm_call(n), 0, "function {n}");
            assert_eq!(
                state_result().first().map(|y| y.to_bits()),
                Some(core.to_bits()),
                "{n}"
            );
            assert_eq!(rm_fluidtwophase_wasm_result_len(), 1);
        }
        Ok(())
    }

    #[test]
    fn each_function_gives_the_core_bits_f32() -> Result<(), Error> {
        for (n, args, core) in rows::<f32>()? {
            set_args(&args);
            assert_eq!(rm_fluidtwophase_wasm_call_f32(n), 0, "function {n}");
            let got = state_result().first().map(|y| y.to_bits());
            assert_eq!(got, Some(f64::from(core).to_bits()), "function {n}");
        }
        Ok(())
    }

    #[test]
    fn core_errors_give_the_c_code_and_field() {
        // One per module: basic, chisholm, flow, friedel.
        let cases: [(u32, Vec<f64>, i32, &str); 4] = [
            (0, join(&[2.0], &[]), 1 + 256, "x"),
            (10, vec![-1.0, 150.0], 1 + 256, "dp_liquid"),
            (14, vec![2e5, 2.7e6, 1e5], 1 + 3 * 256, "h_gas"),
            (15, vec![-300.0, 50.0, 0.05, 9.81], 1 + 256, "mass_flux"),
        ];
        for (n, args, code, name) in cases {
            set_args(&args);
            assert_eq!(rm_fluidtwophase_wasm_call(n), code, "function {n}");
            assert!(state_result().is_empty());
            assert_eq!(state_detail().code, code);
            assert_eq!(field(&state_detail()), name);
        }
    }

    #[test]
    fn a_bad_call_gives_100_and_an_empty_result() {
        set_args(&[0.3]);
        assert_eq!(rm_fluidtwophase_wasm_call(0), 100);
        assert_eq!(rm_fluidtwophase_wasm_result_len(), 0);
        set_args(&join(&[0.3], &[]));
        assert_eq!(rm_fluidtwophase_wasm_call(0), 0);
        assert_eq!(rm_fluidtwophase_wasm_result_len(), 1);
        for n in [47, 9999, 5, 36] {
            assert_eq!(rm_fluidtwophase_wasm_call_f32(n), 100, "function {n}");
            assert_eq!(rm_fluidtwophase_wasm_result_len(), 0);
        }
        assert_eq!(state_detail().code, 100);
        assert_eq!(rm_fluidtwophase_wasm_args(16_777_217), 0);
    }

    #[test]
    fn function_names_count() {
        assert_eq!(FUNCTION_NAMES.len(), 47);
        assert_eq!(rm_fluidtwophase_wasm_function_count(), 47);
        assert_eq!(rm_fluidtwophase_wasm_function_name(47), 0);
    }
}
