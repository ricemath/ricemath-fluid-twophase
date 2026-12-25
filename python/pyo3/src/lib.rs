//! Python module `pyrmathfluidtwophase._native_pyo3`: the pyo3 binding of the crate.
//!
//! The error classes have the names, bases, fields and status numbers of
//! `pyrmathfluidtwophase/_errors.py`. A status is kind + 256 * (argument position + 1), or the kind
//! alone without a named input, as in the C library.
mod keep;

use core::ffi::CStr;
use pyo3::exceptions::PyTypeError;
use pyo3::prelude::*;
use ricemath_fluid_twophase::{self as tp, Error, Phases};

/// The import name of this module.
const MODULE: &str = "pyrmathfluidtwophase._native_pyo3";
/// The build that maturin makes: one stable-ABI module for Python 3.11 and later.
#[cfg(feature = "abi3")]
const ABI3: &str = "abi3-py311";
/// The free-threaded build has no stable-ABI tag.
#[cfg(not(feature = "abi3"))]
const ABI3: &str = "";
/// Kind of a core `Error::InvalidInput`.
const INVALID_INPUT: i32 = 1;
/// Kind of a core `Error::NoValue`.
const NO_VALUE: i32 = 2;
/// Kind of an unrecognized core error variant.
const UNKNOWN_ERROR: i32 = 5;
/// The status step of one argument position.
const POSITION_BASE: i32 = 256;
/// The names that the module takes from the error source below.
const EXPORTS: [&str; 10] = [
    "POSITION_BASE",
    "FIELDS",
    "ErrorKind",
    "FluidTwophaseError",
    "InvalidInputError",
    "NoValueError",
    "NullPointerError",
    "PanicError",
    "UnknownError",
    "CLASSES",
];
/// The error classes. Each class is the one of `_errors.py` with the same name and bases.
const ERRORS: &CStr = cr#"
import enum

POSITION_BASE = 256
FIELDS = ("expected", "found", "index", "expected_value", "found_value")


class ErrorKind(enum.IntEnum):
    """The kinds of the C status."""

    INVALID_INPUT = 1
    NO_VALUE = 2
    NULL_POINTER = 3
    PANIC = 4
    UNKNOWN_ERROR = 5


class FluidTwophaseError(Exception):
    """Base class: a call returned a status other than 0."""

    def __init__(self, status, kind, kind_name, name, reason):
        """Keep the status, its kind and the name and reason of the failed input."""
        self.status = status
        self.kind = kind
        self.kind_name = kind_name
        self.name = name
        self.reason = reason
        self.position = (status >> 8) - 1 if status >= POSITION_BASE else None
        for field in FIELDS:
            setattr(self, field, None)
        super().__init__(f"{self.kind_name}: {self.name}: {self.reason}")


class InvalidInputError(FluidTwophaseError, ValueError):
    """Kind 1: an input is outside its domain."""


class NoValueError(FluidTwophaseError, ArithmeticError):
    """Kind 2: the result has no value."""


class NullPointerError(FluidTwophaseError, ValueError):
    """Kind 3: a required pointer is null."""


class PanicError(FluidTwophaseError):
    """Kind 4: the library panicked."""


class UnknownError(FluidTwophaseError):
    """Kind 5: an error of an unknown kind."""


CLASSES = {
    ErrorKind.INVALID_INPUT: InvalidInputError,
    ErrorKind.NO_VALUE: NoValueError,
    ErrorKind.NULL_POINTER: NullPointerError,
    ErrorKind.PANIC: PanicError,
    ErrorKind.UNKNOWN_ERROR: UnknownError,
}

for _cls in (ErrorKind, *CLASSES.values(), FluidTwophaseError):
    _cls.__module__ = "pyrmathfluidtwophase._native_pyo3"
"#;

/// Returns the kind of a status, as `rm_fluidtwophase_error_kind` of the C library.
const fn error_kind(status: i32) -> i32 {
    status & 255
}

/// Returns the name of the kind of a status, as `rm_fluidtwophase_error_kind_name`.
const fn kind_name(status: i32) -> &'static str {
    match error_kind(status) {
        0 => "ok",
        1 => "invalid_input",
        2 => "no_value",
        3 => "null_pointer",
        4 => "panic",
        5 => "unknown_error",
        _ => "unknown",
    }
}

/// Encodes a core error with the position of its input in `inputs`, as the C library does.
/// The input `phases` stands for the four phase properties.
fn error_status(e: &Error, inputs: &[&str]) -> i32 {
    match e {
        Error::InvalidInput { name, .. } => {
            let mut position = POSITION_BASE;
            for input in inputs {
                if input == name
                    || (*input == "phases"
                        && matches!(*name, "rho_liquid" | "rho_gas" | "mu_liquid" | "mu_gas"))
                {
                    return INVALID_INPUT + position;
                }
                position += POSITION_BASE;
            }
            INVALID_INPUT
        }
        Error::NoValue { .. } => NO_VALUE,
        _ => UNKNOWN_ERROR,
    }
}

/// Returns the field name and the reason of a core error, as the C detail struct holds them.
fn error_text(e: &Error) -> (&'static str, &'static str) {
    match *e {
        Error::InvalidInput { name, reason } => (name, reason),
        Error::NoValue { reason } => ("", reason),
        _ => ("", ""),
    }
}

/// Builds the exception of the class of the kind of `status`.
///
/// # Errors
/// The Python error of a failed import, attribute lookup or class call.
fn make_status_error(py: Python<'_>, status: i32, name: &str, reason: &str) -> PyResult<PyErr> {
    let module = py.import(MODULE)?;
    let base = module.getattr("FluidTwophaseError")?;
    let kind = error_kind(status);
    let class = module
        .getattr("CLASSES")?
        .call_method1("get", (kind, base))?;
    let value = class.call1((status, kind, kind_name(status), name, reason))?;
    Ok(PyErr::from_value(value))
}

/// Makes the exception of the class of the kind of `status`; a failure to build it is raised
/// in its place.
fn status_error(py: Python<'_>, status: i32, name: &str, reason: &str) -> PyErr {
    match make_status_error(py, status, name, reason) {
        Ok(error) | Err(error) => error,
    }
}

/// Makes the exception of a core error; `inputs` names the arguments in order.
fn core_error(py: Python<'_>, e: &Error, inputs: &[&str]) -> PyErr {
    let (name, reason) = error_text(e);
    status_error(py, error_status(e, inputs), name, reason)
}

/// Raises the error class of `status` with the name and the reason, unless `status` is 0.
///
/// # Errors
/// The class of the kind of `status`; `FluidTwophaseError` for an unknown kind.
#[pyfunction]
fn raise_for_status(py: Python<'_>, status: i32, name: &str, reason: &str) -> PyResult<()> {
    if status == 0 {
        return Ok(());
    }
    Err(status_error(py, status, name, reason))
}

/// Checks the phase properties with the core `Phases::new`; the argument is `phases`.
///
/// # Errors
/// `InvalidInputError` with the status of position 0 for a property outside its domain.
#[pyfunction]
fn check_phases(
    py: Python<'_>,
    rho_liquid: f64,
    rho_gas: f64,
    mu_liquid: f64,
    mu_gas: f64,
) -> PyResult<()> {
    Phases::new(rho_liquid, rho_gas, mu_liquid, mu_gas)
        .map(|_| ())
        .map_err(|e| core_error(py, &e, &["phases"]))
}

/// Builds the `TypeError` of a `phases` argument that is not a phases object, with the text of
/// the ctypes layer.
fn phases_type_error(phases: &Bound<'_, PyAny>) -> PyErr {
    let name = phases
        .get_type()
        .name()
        .map_or_else(|_| String::from("object"), |n| n.to_string());
    PyTypeError::new_err(format!("expected Phases, got {name}"))
}

/// Reads the four properties of a phases object (an object with the fields of
/// `pyrmathfluidtwophase.Phases`) as the type `$t`, in the order of `Phases::new`.
macro_rules! phase_fields {
    ($phases:expr, $t:ty) => {{
        let phases: &Bound<'_, PyAny> = $phases;
        let field = |name: &str| -> PyResult<$t> {
            phases
                .getattr(name)
                .map_err(|_| phases_type_error(phases))?
                .extract::<$t>()
        };
        (
            field("rho_liquid")?,
            field("rho_gas")?,
            field("mu_liquid")?,
            field("mu_gas")?,
        )
    }};
}

/// Makes the f64 and f32 functions of a core function with real inputs only. The math runs
/// with the GIL released.
macro_rules! scalars {
    ($wide:ident, $small:ident, $core:path, [$($a:ident),*], []) => {
        scalars!(@one $wide, f64, $core, $($a),*);
        scalars!(@one $small, f32, $core, $($a),*);
    };
    (@one $name:ident, $t:ty, $core:path, $($a:ident),*) => {
        #[doc = concat!("`", stringify!($name), "` (", stringify!($t), "), as the function of the ctypes package.")]
        ///
        /// # Errors
        /// The error class of the ctypes package for the status of the C function.
        #[pyfunction]
        fn $name($($a: $t),*) -> PyResult<$t> {
            Python::attach(|py| {
                py.detach(move || $core($($a),*))
                    .map_err(|e| core_error(py, &e, &[$(stringify!($a)),*]))
            })
        }
    };
}

/// Makes the f64 and f32 functions of a core function with one `phases` input between the
/// real inputs `before` and `after`. The math runs with the GIL released.
macro_rules! with_phases {
    ($(#[$m:meta])* $wide:ident, $small:ident, $core:path, [$($b:ident),*], [$($a:ident),*]) => {
        with_phases!(@one $(#[$m])* $wide, f64, $core, [$($b),*], [$($a),*]);
        with_phases!(@one $(#[$m])* $small, f32, $core, [$($b),*], [$($a),*]);
    };
    (@one $(#[$m:meta])* $name:ident, $t:ty, $core:path, [$($b:ident),*], [$($a:ident),*]) => {
        #[doc = concat!("`", stringify!($name), "` (", stringify!($t), "), as the function of the ctypes package.")]
        ///
        /// # Errors
        /// `TypeError` for a `phases` that is not a phases object; else the error class of the
        /// ctypes package for the status of the C function.
        $(#[$m])*
        #[pyfunction]
        fn $name($($b: $t,)* phases: &Bound<'_, PyAny>, $($a: $t),*) -> PyResult<$t> {
            let py = phases.py();
            let (rho_liquid, rho_gas, mu_liquid, mu_gas) = phase_fields!(phases, $t);
            py.detach(move || {
                Phases::new(rho_liquid, rho_gas, mu_liquid, mu_gas)
                    .and_then(|checked| $core($($b,)* checked, $($a),*))
            })
            .map_err(|e| core_error(py, &e, &[$(stringify!($b),)* "phases", $(stringify!($a)),*]))
        }
    };
}

/// Makes the f64 and f32 functions of a core function with an inlet state `phases_in` and an
/// outlet state `phases_out`. The status positions are those of the C library.
macro_rules! two_states {
    ($wide:ident, $small:ident, $core:path, [$($b:ident),*], [$($a:ident),*]) => {
        two_states!(@one $wide, f64, $core, [$($b),*], [$($a),*]);
        two_states!(@one $small, f32, $core, [$($b),*], [$($a),*]);
    };
    (@one $name:ident, $t:ty, $core:path, [$($b:ident),*], [$($a:ident),*]) => {
        #[doc = concat!("`", stringify!($name), "` (", stringify!($t), "), as the function of the ctypes package.")]
        ///
        /// # Errors
        /// `TypeError` for a state that is not a phases object; else the error class of the
        /// ctypes package for the status of the C function.
        #[pyfunction]
        fn $name($($b: $t,)* phases_in: &Bound<'_, PyAny>, $($a: $t,)* phases_out: &Bound<'_, PyAny>) -> PyResult<$t> {
            let py = phases_in.py();
            let inlet = phase_fields!(phases_in, $t);
            let outlet = phase_fields!(phases_out, $t);
            py.detach(move || {
                let checked_in = Phases::new(inlet.0, inlet.1, inlet.2, inlet.3).map_err(|e| (e, 0))?;
                let checked_out = Phases::new(outlet.0, outlet.1, outlet.2, outlet.3).map_err(|e| (e, 1))?;
                $core($($b,)* checked_in, $($a,)* checked_out).map_err(|e| (e, 2))
            })
            .map_err(|(e, stage)| {
                let inputs: &[&str] = match stage {
                    0 => &[$(stringify!($b),)* "phases"],
                    1 => &[$(stringify!($b),)* "phases_in", $(stringify!($a),)* "phases"],
                    _ => &[$(stringify!($b),)* "phases_in", $(stringify!($a),)* "phases_out"],
                };
                core_error(py, &e, inputs)
            })
        }
    };
}

/// Makes the f64 and f32 functions of each row with the maker of the row (`scalars`,
/// `with_phases` or `two_states`), and `add_functions`, which adds them all to the module.
macro_rules! functions {
    ($($kind:ident $wide:ident $small:ident $core:path, [$($b:ident),*], [$($a:ident),*];)*) => {
        $($kind!($wide, $small, $core, [$($b),*], [$($a),*]);)*

        /// Adds every function of the ctypes package to the module.
        ///
        /// # Errors
        /// The Python error of a failed `add_function`.
        fn add_functions(m: &Bound<'_, PyModule>) -> PyResult<()> {
            $(
                m.add_function(wrap_pyfunction!($wide, m)?)?;
                m.add_function(wrap_pyfunction!($small, m)?)?;
            )*
            Ok(())
        }
    };
}

#[rustfmt::skip]
functions! {
    with_phases homogeneous_void_fraction homogeneous_void_fraction_f32 tp::homogeneous_void_fraction, [x], [];
    with_phases homogeneous_density homogeneous_density_f32 tp::homogeneous_density, [x], [];
    with_phases mcadams_viscosity mcadams_viscosity_f32 tp::mcadams_viscosity, [x], [];
    with_phases lockhart_martinelli_xtt lockhart_martinelli_xtt_f32 tp::lockhart_martinelli_xtt, [x], [];
    with_phases slip_void_fraction slip_void_fraction_f32 tp::slip_void_fraction, [x], [slip];
    with_phases zivi_void_fraction zivi_void_fraction_f32 tp::zivi_void_fraction, [x], [];
    with_phases chisholm_void_fraction chisholm_void_fraction_f32 tp::chisholm_void_fraction, [x], [];
    with_phases smith_void_fraction smith_void_fraction_f32 tp::smith_void_fraction, [x], [];
    with_phases armand_void_fraction armand_void_fraction_f32 tp::armand_void_fraction, [x], [];
    with_phases lockhart_martinelli_void_fraction lockhart_martinelli_void_fraction_f32 tp::lockhart_martinelli_void_fraction, [x], [];
    scalars martinelli_parameter martinelli_parameter_f32 tp::chisholm::martinelli_parameter, [dp_liquid, dp_gas], [];
    scalars chisholm_liquid_multiplier chisholm_liquid_multiplier_f32 tp::chisholm::chisholm_liquid_multiplier, [martinelli, c], [];
    scalars chisholm_gas_multiplier chisholm_gas_multiplier_f32 tp::chisholm::chisholm_gas_multiplier, [martinelli, c], [];
    scalars lockhart_martinelli_gradient lockhart_martinelli_gradient_f32 tp::chisholm::lockhart_martinelli_gradient, [dp_liquid, dp_gas, c], [];
    scalars equilibrium_quality equilibrium_quality_f32 tp::flow::equilibrium_quality, [enthalpy, h_liquid, h_gas], [];
    scalars two_phase_froude_number two_phase_froude_number_f32 tp::friedel::two_phase_froude_number, [mass_flux, density, diameter, g], [];
    scalars two_phase_weber_number two_phase_weber_number_f32 tp::friedel::two_phase_weber_number, [mass_flux, density, diameter, sigma], [];
    scalars friction_gradient friction_gradient_f32 tp::gradient::friction_gradient, [darcy_f, mass_flux, diameter, density], [];
    scalars muller_steinhagen_heck_gradient muller_steinhagen_heck_gradient_f32 tp::gradient::muller_steinhagen_heck_gradient, [x, dp_liquid_only, dp_gas_only], [];
    with_phases superficial_gas_velocity superficial_gas_velocity_f32 tp::flow::superficial_gas_velocity, [x], [mass_flux];
    with_phases superficial_liquid_velocity superficial_liquid_velocity_f32 tp::flow::superficial_liquid_velocity, [x], [mass_flux];
    with_phases slip_quality slip_quality_f32 tp::flow::slip_quality, [alpha], [slip];
    with_phases slip_ratio slip_ratio_f32 tp::flow::slip_ratio, [x, alpha], [];
    with_phases friedel_multiplier friedel_multiplier_f32 tp::friedel::friedel_multiplier, [x], [sigma, mass_flux, diameter, f_liquid_only, f_gas_only, g];
    with_phases void_weighted_density void_weighted_density_f32 tp::separated::void_weighted_density, [alpha], [];
    with_phases momentum_density momentum_density_f32 tp::separated::momentum_density, [x, alpha], [];
    with_phases hydrostatic_gradient hydrostatic_gradient_f32 tp::separated::hydrostatic_gradient, [alpha], [g, sin_angle];
    with_phases gas_velocity gas_velocity_f32 tp::separated::gas_velocity, [x, alpha], [mass_flux];
    with_phases liquid_velocity liquid_velocity_f32 tp::separated::liquid_velocity, [x, alpha], [mass_flux];
    with_phases drift_flux_void_fraction drift_flux_void_fraction_f32 tp::void_drift::drift_flux_void_fraction, [x], [mass_flux, c0, drift_velocity];
    with_phases rouhani_axelsson_void_fraction rouhani_axelsson_void_fraction_f32 tp::void_drift::rouhani_axelsson_void_fraction, [x], [sigma, mass_flux, g];
    scalars chisholm_b_coefficient chisholm_b_coefficient_f32 tp::chisholm::chisholm_b_coefficient, [gamma, mass_flux], [];
    scalars chisholm_b_multiplier chisholm_b_multiplier_f32 tp::chisholm::chisholm_b_multiplier, [x, dp_liquid_only, dp_gas_only, mass_flux], [];
    scalars chisholm_b_gradient chisholm_b_gradient_f32 tp::chisholm::chisholm_b_gradient, [x, dp_liquid_only, dp_gas_only, mass_flux], [];
    with_phases drift_flux_quality drift_flux_quality_f32 tp::flow::drift_flux_quality, [alpha], [mass_flux, c0, drift_velocity];
    with_phases total_superficial_velocity total_superficial_velocity_f32 tp::flow::total_superficial_velocity, [x], [mass_flux];
    with_phases gronnerud_multiplier gronnerud_multiplier_f32 tp::gradient::gronnerud_multiplier, [x], [mass_flux, diameter, g];
    with_phases gronnerud_gradient gronnerud_gradient_f32 tp::gradient::gronnerud_gradient, [x], [dp_liquid_only, mass_flux, diameter, g];
    two_states acceleration_pressure_change acceleration_pressure_change_f32 tp::separated::acceleration_pressure_change, [mass_flux, x_in, alpha_in], [x_out, alpha_out];
    two_states homogeneous_acceleration_pressure_change homogeneous_acceleration_pressure_change_f32 tp::separated::homogeneous_acceleration_pressure_change, [mass_flux, x_in], [x_out];
    with_phases gregory_scott_void_fraction gregory_scott_void_fraction_f32 tp::void_drift::gregory_scott_void_fraction, [x], [];
    with_phases nicklin_wilkes_davidson_void_fraction nicklin_wilkes_davidson_void_fraction_f32 tp::void_drift::nicklin_wilkes_davidson_void_fraction, [x], [mass_flux, diameter, g];
    with_phases dix_void_fraction dix_void_fraction_f32 tp::void_drift::dix_void_fraction, [x], [sigma, mass_flux, g];
    with_phases rouhani_axelsson_2_void_fraction rouhani_axelsson_2_void_fraction_f32 tp::void_drift::rouhani_axelsson_2_void_fraction, [x], [sigma, mass_flux, diameter, g];
    with_phases fauske_void_fraction fauske_void_fraction_f32 tp::void_slip::fauske_void_fraction, [x], [];
    with_phases huq_loth_void_fraction huq_loth_void_fraction_f32 tp::void_slip::huq_loth_void_fraction, [x], [];
    with_phases baroczy_void_fraction baroczy_void_fraction_f32 tp::void_slip::baroczy_void_fraction, [x], [];
    scalars thom_void_fraction thom_void_fraction_f32 tp::boiling_condensation::thom_void_fraction, [x, gamma], [];
    scalars thom_boiling_superheat thom_boiling_superheat_f32 tp::boiling_condensation::thom_boiling_superheat, [heat_flux, pressure], [];
    scalars cooper_pool_boiling_htc cooper_pool_boiling_htc_f32 tp::boiling_condensation::cooper_pool_boiling_htc, [p_r, roughness_um, molar_mass, heat_flux], [];
    scalars chen_enhancement_factor chen_enhancement_factor_f32 tp::boiling_condensation::chen_enhancement_factor, [x_tt], [];
    scalars chen_suppression_factor chen_suppression_factor_f32 tp::boiling_condensation::chen_suppression_factor, [re_tp], [];
    scalars nusselt_vertical_condensation_htc nusselt_vertical_condensation_htc_f32 tp::boiling_condensation::nusselt_vertical_condensation_htc, [rho_liquid, rho_gas, mu_liquid, k_liquid, h_fg, g, length, delta_t], [];
    scalars shah_condensation_htc shah_condensation_htc_f32 tp::boiling_condensation::shah_condensation_htc, [h_liquid, x, p_r], [];
    scalars critical_pressure_ratio_leung critical_pressure_ratio_leung_f32 tp::critical_fittings::critical_pressure_ratio_leung, [w], [];
    scalars critical_mass_flux_leung critical_mass_flux_leung_f32 tp::critical_fittings::critical_mass_flux_leung, [w, p0, rho0], [];
    scalars critical_slip_ratio_fauske critical_slip_ratio_fauske_f32 tp::critical_fittings::critical_slip_ratio_fauske, [rho_liquid, rho_gas], [];
    scalars critical_slip_ratio_moody critical_slip_ratio_moody_f32 tp::critical_fittings::critical_slip_ratio_moody, [rho_liquid, rho_gas], [];
    scalars fitting_multiplier_homogeneous fitting_multiplier_homogeneous_f32 tp::critical_fittings::fitting_multiplier_homogeneous, [x, rho_liquid, rho_gas], [];
    scalars fitting_multiplier_chisholm fitting_multiplier_chisholm_f32 tp::critical_fittings::fitting_multiplier_chisholm, [x, rho_liquid, rho_gas, b], [];
}

/// The module `pyrmathfluidtwophase._native_pyo3`.
#[cfg_attr(not(feature = "free-threaded"), pymodule(name = "_native_pyo3"))]
#[cfg_attr(
    feature = "free-threaded",
    pymodule(name = "_native_pyo3", gil_used = false)
)]
fn native_pyo3(m: &Bound<'_, PyModule>) -> PyResult<()> {
    let errors = PyModule::from_code(
        m.py(),
        ERRORS,
        c"_native_pyo3_errors.py",
        c"pyrmathfluidtwophase._native_pyo3_errors",
    )?;
    for name in EXPORTS {
        m.add(name, errors.getattr(name)?)?;
    }
    m.add("ABI3", ABI3)?;
    m.add_function(wrap_pyfunction!(raise_for_status, m)?)?;
    m.add_function(wrap_pyfunction!(check_phases, m)?)?;
    add_functions(m)?;
    Ok(())
}
