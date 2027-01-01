//! Plain C ABI for WebAssembly: one numbered call export for f64 and one for f32, no import.
//! The host writes the argument list, calls, then reads the result list or the error record.
//! The module has no formula of its own: `call` runs the core function.
mod number_forms;
mod uncertain;
use core::cell::RefCell;
use core::ffi::{CStr, c_char};
use ricemath_fluid_twophase::{Error, Float, Phases};
use ricemath_fluid_twophase::{basic, chisholm, flow, friedel};
use ricemath_fluid_twophase::{boiling_condensation, critical_fittings};
use ricemath_fluid_twophase::{gradient, separated, void_drift, void_slip};
use ricemath_fluid_twophase_capi::{RmFluidtwophaseErrorDetail, fault_of};

/// Status of a call that the module refuses before it runs a core function.
pub const RM_FLUIDTWOPHASE_WASM_BAD_CALL: i32 = 100;
/// Largest number of values in an argument list.
pub const MAX_VALUES: usize = 16_777_216;

/// Function names. The index is the function number: first the C library exports in their order
/// in `capi/src/lib.rs`, then the other public functions of the core in source order, then the boiling and critical flow functions.
pub const FUNCTION_NAMES: [&CStr; 60] = [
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
    c"thom_void_fraction",
    c"thom_boiling_superheat",
    c"cooper_pool_boiling_htc",
    c"chen_enhancement_factor",
    c"chen_suppression_factor",
    c"nusselt_vertical_condensation_htc",
    c"shah_condensation_htc",
    c"critical_pressure_ratio_leung",
    c"critical_mass_flux_leung",
    c"critical_slip_ratio_fauske",
    c"critical_slip_ratio_moody",
    c"fitting_multiplier_homogeneous",
    c"fitting_multiplier_chisholm",
];

/// Why a call gave no result.
#[derive(Clone, Copy, Debug)]
pub enum Fault {
    /// The call is refused: wrong count, unknown number, or too many values.
    BadCall(&'static str),
    /// A core error with its C code and detail.
    Core(ricemath_fluid_twophase_capi::Fault),
    /// An error of an uncertain call: the code, the field and the reason.
    Own {
        /// Status code.
        code: i32,
        /// Name of the failing input, or empty.
        field: &'static str,
        /// What is wrong.
        reason: &'static str,
    },
}

/// Argument names of a function of this part. `phases` stands for four values.
fn inputs(function: u32) -> Option<&'static [&'static str]> {
    Some(match function {
        0..=3 | 5..=9 | 36..=38 | 41 => &["x", "phases"],
        4 => &["x", "phases", "slip"],
        10 => &["dp_liquid", "dp_gas"],
        11 | 12 => &["martinelli", "c"],
        13 => &["dp_liquid", "dp_gas", "c"],
        14 => &["enthalpy", "h_liquid", "h_gas"],
        15 => &["mass_flux", "density", "diameter", "g"],
        16 => &["mass_flux", "density", "diameter", "sigma"],
        19 | 20 | 35 => &["x", "phases", "mass_flux"],
        21 => &["alpha", "phases", "slip"],
        22 | 25 => &["x", "alpha", "phases"],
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
        17 => &["darcy_f", "mass_flux", "diameter", "density"],
        18 => &["x", "dp_liquid_only", "dp_gas_only"],
        24 => &["alpha", "phases"],
        26 => &["alpha", "phases", "g", "sin_angle"],
        27 | 28 => &["x", "alpha", "phases", "mass_flux"],
        29 => &["x", "phases", "mass_flux", "c0", "drift_velocity"],
        30 | 43 => &["x", "phases", "sigma", "mass_flux", "g"],
        39 | 42 => &["x", "phases", "mass_flux", "diameter", "g"],
        40 => &[
            "x",
            "phases",
            "dp_liquid_only",
            "mass_flux",
            "diameter",
            "g",
        ],
        44 => &["x", "phases", "sigma", "mass_flux", "diameter", "g"],
        45 => &[
            "mass_flux",
            "x_in",
            "alpha_in",
            "phases_in",
            "x_out",
            "alpha_out",
            "phases_out",
        ],
        46 => &["mass_flux", "x_in", "phases_in", "x_out", "phases_out"],
        47 => &["x", "gamma"],
        48 => &["heat_flux", "pressure"],
        49 => &["p_r", "roughness_um", "molar_mass", "heat_flux"],
        50 => &["x_tt"],
        51 => &["re_tp"],
        52 => &[
            "rho_liquid",
            "rho_gas",
            "mu_liquid",
            "k_liquid",
            "h_fg",
            "g",
            "length",
            "delta_t",
        ],
        53 => &["h_liquid", "x", "p_r"],
        54 => &["w"],
        55 => &["w", "p0", "rho0"],
        56 | 57 => &["rho_liquid", "rho_gas"],
        58 => &["x", "rho_liquid", "rho_gas"],
        59 => &["x", "rho_liquid", "rho_gas", "b"],
        _ => return None,
    })
}

fn is_phases(n: &&str) -> bool {
    n.starts_with("phases")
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
    let at = names.iter().position(is_phases);
    if args.len() != names.len() + 3 * names.iter().filter(|n| is_phases(n)).count() {
        return Err(Fault::BadCall("wrong argument count"));
    }
    let value = |i: usize| T::from_f64(args.get(i).copied().unwrap_or(0.0));
    // Position in the argument list of name index `i`: each `phases` before it takes three more.
    let s = |i: usize| i + 3 * names.iter().take(i).filter(|n| is_phases(n)).count();
    let a = |i: usize| value(s(i));
    let ph = |i: usize| {
        Phases::new(
            value(s(i)),
            value(s(i) + 1),
            value(s(i) + 2),
            value(s(i) + 3),
        )
    };
    let phases = match at {
        Some(p) => ph(p),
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
            5 => void_slip::zivi_void_fraction(a(0), phases?),
            6 => void_slip::chisholm_void_fraction(a(0), phases?),
            7 => void_slip::smith_void_fraction(a(0), phases?),
            8 => void_slip::armand_void_fraction(a(0), phases?),
            9 => void_slip::lockhart_martinelli_void_fraction(a(0), phases?),
            10 => chisholm::martinelli_parameter(a(0), a(1)),
            11 => chisholm::chisholm_liquid_multiplier(a(0), a(1)),
            12 => chisholm::chisholm_gas_multiplier(a(0), a(1)),
            13 => chisholm::lockhart_martinelli_gradient(a(0), a(1), a(2)),
            14 => flow::equilibrium_quality(a(0), a(1), a(2)),
            15 => friedel::two_phase_froude_number(a(0), a(1), a(2), a(3)),
            16 => friedel::two_phase_weber_number(a(0), a(1), a(2), a(3)),
            17 => gradient::friction_gradient(a(0), a(1), a(2), a(3)),
            18 => gradient::muller_steinhagen_heck_gradient(a(0), a(1), a(2)),
            19 => flow::superficial_gas_velocity(a(0), phases?, a(2)),
            20 => flow::superficial_liquid_velocity(a(0), phases?, a(2)),
            21 => flow::slip_quality(a(0), phases?, a(2)),
            22 => flow::slip_ratio(a(0), a(1), phases?),
            23 => friedel::friedel_multiplier(a(0), phases?, a(2), a(3), a(4), a(5), a(6), a(7)),
            24 => separated::void_weighted_density(a(0), phases?),
            25 => separated::momentum_density(a(0), a(1), phases?),
            26 => separated::hydrostatic_gradient(a(0), phases?, a(2), a(3)),
            27 => separated::gas_velocity(a(0), a(1), phases?, a(3)),
            28 => separated::liquid_velocity(a(0), a(1), phases?, a(3)),
            29 => void_drift::drift_flux_void_fraction(a(0), phases?, a(2), a(3), a(4)),
            30 => void_drift::rouhani_axelsson_void_fraction(a(0), phases?, a(2), a(3), a(4)),
            31 => chisholm::chisholm_b_coefficient(a(0), a(1)),
            32 => chisholm::chisholm_b_multiplier(a(0), a(1), a(2), a(3)),
            33 => chisholm::chisholm_b_gradient(a(0), a(1), a(2), a(3)),
            34 => flow::drift_flux_quality(a(0), phases?, a(2), a(3), a(4)),
            35 => flow::total_superficial_velocity(a(0), phases?, a(2)),
            _ => run_second(function, &a, &ph, phases),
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

type Arg<'a, T> = &'a dyn Fn(usize) -> T;
type Ph<'a, T> = &'a dyn Fn(usize) -> Result<Phases<T>, Error>;

/// Functions 36 to 59: the rest of the numbered calls.
fn run_second<T: Float>(
    function: u32,
    a: Arg<'_, T>,
    ph: Ph<'_, T>,
    phases: Result<Phases<T>, Error>,
) -> Result<T, Error> {
    {
        match function {
            36 => void_slip::fauske_void_fraction(a(0), phases?),
            37 => void_slip::huq_loth_void_fraction(a(0), phases?),
            38 => void_slip::baroczy_void_fraction(a(0), phases?),
            39 => gradient::gronnerud_multiplier(a(0), phases?, a(2), a(3), a(4)),
            40 => gradient::gronnerud_gradient(a(0), phases?, a(2), a(3), a(4), a(5)),
            41 => void_drift::gregory_scott_void_fraction(a(0), phases?),
            42 => {
                void_drift::nicklin_wilkes_davidson_void_fraction(a(0), phases?, a(2), a(3), a(4))
            }
            43 => void_drift::dix_void_fraction(a(0), phases?, a(2), a(3), a(4)),
            44 => {
                void_drift::rouhani_axelsson_2_void_fraction(a(0), phases?, a(2), a(3), a(4), a(5))
            }
            45 => separated::acceleration_pressure_change(
                a(0),
                a(1),
                a(2),
                phases?,
                a(4),
                a(5),
                ph(6)?,
            ),
            46 => separated::homogeneous_acceleration_pressure_change(
                a(0),
                a(1),
                phases?,
                a(3),
                ph(4)?,
            ),
            47 => boiling_condensation::thom_void_fraction(a(0), a(1)),
            48 => boiling_condensation::thom_boiling_superheat(a(0), a(1)),
            49 => boiling_condensation::cooper_pool_boiling_htc(a(0), a(1), a(2), a(3)),
            50 => boiling_condensation::chen_enhancement_factor(a(0)),
            51 => boiling_condensation::chen_suppression_factor(a(0)),
            52 => boiling_condensation::nusselt_vertical_condensation_htc(
                a(0),
                a(1),
                a(2),
                a(3),
                a(4),
                a(5),
                a(6),
                a(7),
            ),
            53 => boiling_condensation::shah_condensation_htc(a(0), a(1), a(2)),
            54 => critical_fittings::critical_pressure_ratio_leung(a(0)),
            55 => critical_fittings::critical_mass_flux_leung(a(0), a(1), a(2)),
            56 => critical_fittings::critical_slip_ratio_fauske(a(0), a(1)),
            57 => critical_fittings::critical_slip_ratio_moody(a(0), a(1)),
            58 => critical_fittings::fitting_multiplier_homogeneous(a(0), a(1), a(2)),
            59 => critical_fittings::fitting_multiplier_chisholm(a(0), a(1), a(2), a(3)),
            _ => Err(Error::NoValue {
                reason: "unknown function number",
            }),
        }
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

fn text_detail(code: i32, field: &str, reason: &str) -> RmFluidtwophaseErrorDetail {
    let mut detail = EMPTY_DETAIL;
    detail.code = code;
    for (slot, byte) in detail.field.iter_mut().zip(field.bytes().take(31)) {
        *slot = c_char::from_ne_bytes([byte]);
    }
    for (slot, byte) in detail.reason.iter_mut().zip(reason.bytes().take(127)) {
        *slot = c_char::from_ne_bytes([byte]);
    }
    detail
}

fn detail_of(fault: &Fault) -> RmFluidtwophaseErrorDetail {
    match fault {
        Fault::Core(f) => f.detail(),
        Fault::BadCall(reason) => text_detail(RM_FLUIDTWOPHASE_WASM_BAD_CALL, "", reason),
        Fault::Own {
            code,
            field,
            reason,
        } => text_detail(*code, field, reason),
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

fn run_propagate<T: Float>(function: u32) -> i32 {
    with_state(
        RM_FLUIDTWOPHASE_WASM_BAD_CALL,
        |s| match uncertain::propagate::<T>(function, &s.args, &mut s.result) {
            Ok(()) => {
                s.detail = EMPTY_DETAIL;
                0
            }
            Err(fault) => {
                s.result.clear();
                s.detail = detail_of(&fault);
                s.detail.code
            }
        },
    )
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

/// Propagates uncertainty through function number `function` in f64, with independent inputs.
/// The argument list holds the values of the plain call, then one standard deviation for each value.
/// The result list is the value, the standard deviation, the note (0 or the position, from 1, of
/// the input of a `near_limit` warning) and one partial derivative for each value. Status 6 means
/// that the standard deviation of the output is not available (the reason is in the detail record).
#[unsafe(no_mangle)]
pub extern "C" fn rm_fluidtwophase_wasm_propagate(function: u32) -> i32 {
    run_propagate::<f64>(function)
}

/// Same as `rm_fluidtwophase_wasm_propagate`, each argument and output rounded to f32.
#[unsafe(no_mangle)]
pub extern "C" fn rm_fluidtwophase_wasm_propagate_f32(function: u32) -> i32 {
    run_propagate::<f32>(function)
}

/// Run a ratio call. Argument slots contain signed i64 numerator and denominator bits.
/// An exact result is 32 byte values: little-endian i128 numerator, then denominator.
#[unsafe(no_mangle)]
pub extern "C" fn rm_fluidtwophase_wasm_call_ratio(function: u32) -> i32 {
    with_state(
        RM_FLUIDTWOPHASE_WASM_BAD_CALL,
        |s| match number_forms::call(function, &s.args, &mut s.result) {
            Ok(()) => {
                s.detail = EMPTY_DETAIL;
                0
            }
            Err(error) => {
                s.result.clear();
                s.detail = fault_of(&error, inputs(function).unwrap_or(&[])).detail();
                s.detail.code
            }
        },
    )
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

    const P: [f64; 4] = [1000.0, 1.2, 1e-3, 1e-5];
    type Row<T> = (u32, Vec<f64>, T);

    fn j(before: &[f64], after: &[f64]) -> Vec<f64> {
        [before, &P, after].concat()
    }

    fn rows_a<T: Float>() -> Result<Vec<Row<T>>, Error> {
        let f = T::from_f64;
        let p = Phases::new(f(P[0]), f(P[1]), f(P[2]), f(P[3]))?;
        let (x, q, s) = (f(0.3), f(300.0), f(2.0));
        Ok(vec![
            (0, j(&[0.3], &[]), basic::homogeneous_void_fraction(x, p)?),
            (1, j(&[0.3], &[]), basic::homogeneous_density(x, p)?),
            (2, j(&[0.3], &[]), basic::mcadams_viscosity(x, p)?),
            (3, j(&[0.3], &[]), basic::lockhart_martinelli_xtt(x, p)?),
            (4, j(&[0.3], &[2.0]), basic::slip_void_fraction(x, p, s)?),
            (
                10,
                vec![300.0, 150.0],
                chisholm::martinelli_parameter(q, f(150.0))?,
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
                chisholm::lockhart_martinelli_gradient(q, f(150.0), f(20.0))?,
            ),
            (
                14,
                vec![2e5, 1e5, 2.7e6],
                flow::equilibrium_quality(f(2e5), f(1e5), f(2.7e6))?,
            ),
            (
                15,
                vec![300.0, 50.0, 0.05, 9.81],
                friedel::two_phase_froude_number(q, f(50.0), f(0.05), f(9.81))?,
            ),
            (
                16,
                vec![300.0, 50.0, 0.05, 0.07],
                friedel::two_phase_weber_number(q, f(50.0), f(0.05), f(0.07))?,
            ),
        ])
    }

    fn rows_b<T: Float>() -> Result<Vec<Row<T>>, Error> {
        let f = T::from_f64;
        let p = Phases::new(f(P[0]), f(P[1]), f(P[2]), f(P[3]))?;
        let (x, q) = (f(0.3), f(300.0));
        let b = vec![0.3, 2000.0, 500.0, 800.0];
        let (l, g, m) = (f(2000.0), f(500.0), f(800.0));
        Ok(vec![
            (
                19,
                j(&[0.3], &[300.0]),
                flow::superficial_gas_velocity(x, p, q)?,
            ),
            (
                20,
                j(&[0.3], &[300.0]),
                flow::superficial_liquid_velocity(x, p, q)?,
            ),
            (
                21,
                j(&[0.4], &[2.0]),
                flow::slip_quality(f(0.4), p, f(2.0))?,
            ),
            (22, j(&[0.3, 0.4], &[]), flow::slip_ratio(x, f(0.4), p)?),
            (
                23,
                j(&[0.3], &[0.07, 300.0, 0.05, 0.02, 0.019, 9.81]),
                friedel::friedel_multiplier(x, p, f(0.07), q, f(0.05), f(0.02), f(0.019), f(9.81))?,
            ),
            (
                31,
                vec![5.0, 800.0],
                chisholm::chisholm_b_coefficient(f(5.0), m)?,
            ),
            (32, b.clone(), chisholm::chisholm_b_multiplier(x, l, g, m)?),
            (33, b, chisholm::chisholm_b_gradient(x, l, g, m)?),
            (
                34,
                j(&[0.4], &[300.0, 1.2, 0.2]),
                flow::drift_flux_quality(f(0.4), p, q, f(1.2), f(0.2))?,
            ),
            (
                35,
                j(&[0.3], &[300.0]),
                flow::total_superficial_velocity(x, p, q)?,
            ),
        ])
    }

    fn rows_c<T: Float>() -> Result<Vec<Row<T>>, Error> {
        let f = T::from_f64;
        let p = Phases::new(f(P[0]), f(P[1]), f(P[2]), f(P[3]))?;
        let (x, q, d, g) = (f(0.3), f(300.0), f(0.05), f(9.81));
        let slip = [
            (5, void_slip::zivi_void_fraction(x, p)?),
            (6, void_slip::chisholm_void_fraction(x, p)?),
            (7, void_slip::smith_void_fraction(x, p)?),
            (8, void_slip::armand_void_fraction(x, p)?),
            (9, void_slip::lockhart_martinelli_void_fraction(x, p)?),
            (36, void_slip::fauske_void_fraction(x, p)?),
            (37, void_slip::huq_loth_void_fraction(x, p)?),
            (38, void_slip::baroczy_void_fraction(x, p)?),
            (41, void_drift::gregory_scott_void_fraction(x, p)?),
        ];
        let mut rows: Vec<Row<T>> = slip
            .into_iter()
            .map(|(n, y)| (n, j(&[0.3], &[]), y))
            .collect();
        rows.extend([
            (
                17,
                vec![0.02, 300.0, 0.05, 50.0],
                gradient::friction_gradient(f(0.02), q, d, f(50.0))?,
            ),
            (
                18,
                vec![0.3, 2000.0, 500.0],
                gradient::muller_steinhagen_heck_gradient(x, f(2000.0), f(500.0))?,
            ),
            (
                39,
                j(&[0.3], &[300.0, 0.05, 9.81]),
                gradient::gronnerud_multiplier(x, p, q, d, g)?,
            ),
            (
                40,
                j(&[0.3], &[2000.0, 300.0, 0.05, 9.81]),
                gradient::gronnerud_gradient(x, p, f(2000.0), q, d, g)?,
            ),
        ]);
        Ok(rows)
    }

    fn rows_d<T: Float>() -> Result<Vec<Row<T>>, Error> {
        let f = T::from_f64;
        let p = Phases::new(f(P[0]), f(P[1]), f(P[2]), f(P[3]))?;
        let (x, q, d, g) = (f(0.3), f(300.0), f(0.05), f(9.81));
        let (al, sg) = (f(0.4), f(0.07));
        Ok(vec![
            (24, j(&[0.4], &[]), separated::void_weighted_density(al, p)?),
            (
                25,
                j(&[0.3, 0.4], &[]),
                separated::momentum_density(x, al, p)?,
            ),
            (
                26,
                j(&[0.4], &[9.81, 0.5]),
                separated::hydrostatic_gradient(al, p, g, f(0.5))?,
            ),
            (
                27,
                j(&[0.3, 0.4], &[300.0]),
                separated::gas_velocity(x, al, p, q)?,
            ),
            (
                28,
                j(&[0.3, 0.4], &[300.0]),
                separated::liquid_velocity(x, al, p, q)?,
            ),
            (
                29,
                j(&[0.3], &[300.0, 1.2, 0.2]),
                void_drift::drift_flux_void_fraction(x, p, q, f(1.2), f(0.2))?,
            ),
            (
                30,
                j(&[0.3], &[0.07, 300.0, 9.81]),
                void_drift::rouhani_axelsson_void_fraction(x, p, sg, q, g)?,
            ),
            (
                42,
                j(&[0.3], &[300.0, 0.05, 9.81]),
                void_drift::nicklin_wilkes_davidson_void_fraction(x, p, q, d, g)?,
            ),
            (
                43,
                j(&[0.3], &[0.07, 300.0, 9.81]),
                void_drift::dix_void_fraction(x, p, sg, q, g)?,
            ),
            (
                44,
                j(&[0.3], &[0.07, 300.0, 0.05, 9.81]),
                void_drift::rouhani_axelsson_2_void_fraction(x, p, sg, q, d, g)?,
            ),
            (
                45,
                [&[300.0, 0.1, 0.2][..], &P, &[0.5, 0.6], &P].concat(),
                separated::acceleration_pressure_change(q, f(0.1), f(0.2), p, f(0.5), f(0.6), p)?,
            ),
            (
                46,
                [&[300.0, 0.1][..], &P, &[0.5], &P].concat(),
                separated::homogeneous_acceleration_pressure_change(q, f(0.1), p, f(0.5), p)?,
            ),
        ])
    }

    fn rows_e<T: Float>() -> Result<Vec<Row<T>>, Error> {
        let f = T::from_f64;
        Ok(vec![
            (
                47,
                vec![0.25, 2.0],
                boiling_condensation::thom_void_fraction(f(0.25), f(2.0))?,
            ),
            (
                48,
                vec![100_000.0, 1_000_000.0],
                boiling_condensation::thom_boiling_superheat(f(100_000.0), f(1_000_000.0))?,
            ),
            (
                49,
                vec![0.25, 1.0, 18.0, 10000.0],
                boiling_condensation::cooper_pool_boiling_htc(
                    f(0.25),
                    f(1.0),
                    f(18.0),
                    f(10000.0),
                )?,
            ),
            (
                50,
                vec![0.25],
                boiling_condensation::chen_enhancement_factor(f(0.25))?,
            ),
            (
                51,
                vec![10000.0],
                boiling_condensation::chen_suppression_factor(f(10000.0))?,
            ),
            (
                52,
                vec![1000.0, 1.2, 0.001, 0.6, 2_200_000.0, 9.81, 1.0, 10.0],
                boiling_condensation::nusselt_vertical_condensation_htc(
                    f(1000.0),
                    f(1.2),
                    f(0.001),
                    f(0.6),
                    f(2_200_000.0),
                    f(9.81),
                    f(1.0),
                    f(10.0),
                )?,
            ),
            (
                53,
                vec![1000.0, 0.25, 0.25],
                boiling_condensation::shah_condensation_htc(f(1000.0), f(0.25), f(0.25))?,
            ),
        ])
    }

    fn rows_f<T: Float>() -> Result<Vec<Row<T>>, Error> {
        let f = T::from_f64;
        Ok(vec![
            (
                54,
                vec![1.5],
                critical_fittings::critical_pressure_ratio_leung(f(1.5))?,
            ),
            (
                55,
                vec![1.5, 1_000_000.0, 500.0],
                critical_fittings::critical_mass_flux_leung(f(1.5), f(1_000_000.0), f(500.0))?,
            ),
            (
                56,
                vec![1000.0, 1.2],
                critical_fittings::critical_slip_ratio_fauske(f(1000.0), f(1.2))?,
            ),
            (
                57,
                vec![1000.0, 1.2],
                critical_fittings::critical_slip_ratio_moody(f(1000.0), f(1.2))?,
            ),
            (
                58,
                vec![0.25, 1000.0, 1.2],
                critical_fittings::fitting_multiplier_homogeneous(f(0.25), f(1000.0), f(1.2))?,
            ),
            (
                59,
                vec![0.25, 1000.0, 1.2, 2.0],
                critical_fittings::fitting_multiplier_chisholm(f(0.25), f(1000.0), f(1.2), f(2.0))?,
            ),
        ])
    }

    fn set_args(args: &[f64]) {
        with_state((), |s| s.args = args.to_vec());
    }

    fn result() -> Vec<f64> {
        with_state(Vec::new(), |s| s.result.clone())
    }

    fn detail() -> RmFluidtwophaseErrorDetail {
        with_state(EMPTY_DETAIL, |s| s.detail)
    }

    fn field(d: &RmFluidtwophaseErrorDetail) -> String {
        let bytes: Vec<u8> = d
            .field
            .iter()
            .map(|c| c.to_ne_bytes()[0])
            .take_while(|b| *b != 0)
            .collect();
        String::from_utf8_lossy(&bytes).into_owned()
    }

    #[test]
    fn each_function_gives_the_core_bits_f64() -> Result<(), Error> {
        for (n, args, core) in [
            rows_a::<f64>()?,
            rows_b::<f64>()?,
            rows_c::<f64>()?,
            rows_d::<f64>()?,
            rows_e::<f64>()?,
            rows_f::<f64>()?,
        ]
        .concat()
        {
            set_args(&args);
            assert_eq!(rm_fluidtwophase_wasm_call(n), 0, "function {n}");
            assert_eq!(
                result().iter().map(|y| y.to_bits()).collect::<Vec<_>>(),
                [core.to_bits()],
                "function {n}"
            );
        }
        Ok(())
    }

    #[test]
    fn each_function_gives_the_core_bits_f32() -> Result<(), Error> {
        for (n, args, core) in [
            rows_a::<f32>()?,
            rows_b::<f32>()?,
            rows_c::<f32>()?,
            rows_d::<f32>()?,
            rows_e::<f32>()?,
            rows_f::<f32>()?,
        ]
        .concat()
        {
            set_args(&args);
            assert_eq!(rm_fluidtwophase_wasm_call_f32(n), 0, "function {n}");
            assert_eq!(
                result().iter().map(|y| y.to_bits()).collect::<Vec<_>>(),
                [f64::from(core).to_bits()],
                "function {n}"
            );
        }
        Ok(())
    }

    #[test]
    fn core_errors_give_the_c_code_and_field() {
        // One per module: basic, chisholm, flow, friedel.
        let cases: [(u32, Vec<f64>, i32, &str); 8] = [
            (0, j(&[2.0], &[]), 1 + 256, "x"),
            (10, vec![-1.0, 150.0], 1 + 256, "dp_liquid"),
            (14, vec![2e5, 2.7e6, 1e5], 1 + 3 * 256, "h_gas"),
            (15, vec![-300.0, 50.0, 0.05, 9.81], 1 + 256, "mass_flux"),
            // gradient, separated, void_drift, void_slip.
            (17, vec![0.02, -300.0, 0.05, 50.0], 1 + 512, "mass_flux"),
            (24, j(&[2.0], &[]), 1 + 256, "alpha"),
            (41, j(&[2.0], &[]), 1 + 256, "x"),
            (5, j(&[2.0], &[]), 1 + 256, "x"),
        ];
        for (n, args, code, name) in cases {
            set_args(&args);
            assert_eq!(rm_fluidtwophase_wasm_call(n), code, "function {n}");
            assert_eq!(rm_fluidtwophase_wasm_result_len(), 0);
            let d = detail();
            assert_eq!((d.code, field(&d).as_str()), (code, name));
        }
    }

    #[test]
    fn a_bad_call_gives_100_and_an_empty_result() {
        set_args(&[0.3]);
        assert_eq!(rm_fluidtwophase_wasm_call(0), 100);
        assert_eq!(rm_fluidtwophase_wasm_result_len(), 0);
        set_args(&j(&[0.3], &[]));
        assert_eq!(rm_fluidtwophase_wasm_call(0), 0);
        // Wrong count for functions of this part (set_args holds 3 values).
        set_args(&[0.3; 3]);
        for n in [5, 17, 24, 36, 45, 46] {
            assert_eq!(rm_fluidtwophase_wasm_call(n), 100, "function {n}");
            assert_eq!(rm_fluidtwophase_wasm_result_len(), 0);
        }
        for n in [60, 9999] {
            assert_eq!(rm_fluidtwophase_wasm_call_f32(n), 100, "function {n}");
            assert_eq!(rm_fluidtwophase_wasm_result_len(), 0);
        }
        assert_eq!(detail().code, 100);
        assert_eq!(rm_fluidtwophase_wasm_args(16_777_217), 0);
    }

    #[test]
    fn function_names_count() {
        assert_eq!(FUNCTION_NAMES.len(), 60);
        assert_eq!(rm_fluidtwophase_wasm_function_count(), 60);
        assert_eq!(rm_fluidtwophase_wasm_function_name(60), 0);
    }
}
