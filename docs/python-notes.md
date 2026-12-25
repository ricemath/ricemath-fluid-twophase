# pyrmathfluidtwophase: notes for Python users

## Number types

Each function has an f64 version and an `_f32` version, for example `zivi_void_fraction_f32`.
The `_f32` function rounds real inputs to f32 and calculates in f32.
Both versions return a Python `float`.
The `Phases` class holds `rho_liquid`, `rho_gas`, `mu_liquid` and `mu_gas`.
It is a frozen dataclass.

## Scalars only

The functions take single numbers and `Phases` objects. They do not take lists, tuples or buffers.
Call a function in a loop to process many values.

## Errors

A failed calculation raises a subclass of `FluidTwophaseError`.
The C status kind selects the class:

| C status kind | Class | Also a |
| --- | --- | --- |
| 1 | `InvalidInputError` | `ValueError` |
| 2 | `NoValueError` | `ArithmeticError` |
| 3 | `NullPointerError` | `ValueError` |
| 4 | `PanicError` | none |
| 5 | `UnknownError` | none |

An error has the fields `status`, `kind`, `kind_name`, `position`, `name` and `reason`.
The tests check that a NaN first input raises the same class and status in both backends.
An argument that is not a `Phases` object raises `TypeError`.

## Keyword arguments

Every parameter accepts a keyword. The names are the names of the Rust arguments.
The functions have no default values.

## Threads and the GIL

The pyo3 module releases the GIL during the calculation.
The ctypes layer also releases the GIL, because `ctypes.CDLL` does this during a C call.
`python/tests/test_threads.py` runs the functions in eight threads and compares the results with a serial run.

## Which backend is in use

The package uses the compiled pyo3 module when it is present. Otherwise it uses the ctypes layer.
Read `pyrmathfluidtwophase.BACKEND` to see which one runs. It is `"pyo3"` or `"ctypes"`.

```python
import pyrmathfluidtwophase as fluid

print(fluid.BACKEND in ("pyo3", "ctypes"))
```

## Differences from the Rust API

- The Python functions return a `float`. Errors are exceptions, not `Result` values.
- The `_f32` functions return a Python `float`, not an `f32`.
- The Python version of the library reads the phase properties from one `Phases` object.

## Source package and free-threaded Python

The source package holds the Rust sources of the library, of `capi/` and of `python/pyo3/`, and no built C library.
`python/pyo3/src/keep.rs` keeps every C export in the module file, and the ctypes layer loads that file when it finds no other library.
The wheels for free-threaded Python 3.14t are built with `--no-default-features --features free-threaded`, because the abi3 wheels cannot run there.
