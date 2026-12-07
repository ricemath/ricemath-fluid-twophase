//! Python module `pyrmfluidtwophase._native_pyo3`: the pyo3 binding of the crate.
//!
//! The error classes have the names, bases, fields and status numbers of
//! `pyrmfluidtwophase/_errors.py`. A status is kind + 256 * (argument position + 1), or the kind
//! alone without a named input, as in the C library.
use core::ffi::CStr;
use pyo3::prelude::*;
use ricemath_fluid_twophase::{Error, Phases};

/// The import name of this module.
const MODULE: &str = "pyrmfluidtwophase._native_pyo3";
/// The build that maturin makes: one stable-ABI module for Python 3.11 and later.
const ABI3: &str = "abi3-py311";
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
    _cls.__module__ = "pyrmfluidtwophase._native_pyo3"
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

/// The module `pyrmfluidtwophase._native_pyo3`.
#[pymodule]
#[pyo3(name = "_native_pyo3")]
fn native_pyo3(m: &Bound<'_, PyModule>) -> PyResult<()> {
    let errors = PyModule::from_code(
        m.py(),
        ERRORS,
        c"_native_pyo3_errors.py",
        c"pyrmfluidtwophase._native_pyo3_errors",
    )?;
    for name in EXPORTS {
        m.add(name, errors.getattr(name)?)?;
    }
    m.add("ABI3", ABI3)?;
    m.add_function(wrap_pyfunction!(raise_for_status, m)?)?;
    m.add_function(wrap_pyfunction!(check_phases, m)?)?;
    Ok(())
}
