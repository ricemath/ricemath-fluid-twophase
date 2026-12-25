# Python binding

## Status

The package `pyrmathfluidtwophase` lives in `python/`. The wheel uses the compiled module `pyrmathfluidtwophase._native_pyo3`:
maturin builds it from `python/pyo3/` (pyo3, abi3, one `cp311-abi3-<platform>` wheel per platform
for every CPython from 3.11). The wheel also holds the ctypes layer (`_native.py`, `_functions.py`,
`_errors.py`). `import pyrmathfluidtwophase` uses the compiled module when it can import it; otherwise
(a source checkout with no built module) it uses the ctypes layer over the C library. Both routes
have the same public names, signatures, error classes and bits; `pyrmathfluidtwophase.BACKEND` is
`"pyo3"` or `"ctypes"`. It uses only the Python standard library at runtime. Tests use pytest.

## Install

```sh
pip install pyrmathfluidtwophase
```

```python
import pyrmathfluidtwophase
```

Python versions: 3.11 and later (one abi3 wheel for each platform).
Wheel platforms: Linux (x86_64, aarch64), macOS (x86_64, arm64) and Windows (AMD64).

Build from source:

```sh
cd python && maturin build --release --locked -o ../target/pyo3/wheels
```

`python/pyproject.toml` builds the wheel with maturin (`bindings = "pyo3"`,
`module-name = "pyrmathfluidtwophase._native_pyo3"`, manifest `python/pyo3/Cargo.toml`).
From a checkout: `cd python && maturin build --release --locked -o ../target/pyo3/wheels`.
`python/setup.py` is no longer used by the build. The workflow `.github/workflows/wheels.yml`
builds the wheels with maturin-action for Linux (x86_64, aarch64), macOS (x86_64, arm64) and
Windows (AMD64), runs the replay against each installed wheel and keeps the wheels as an artifact;
it makes no release. The gate step "Python: wheel build" installs the wheel in a fresh virtual
environment, checks that the import uses `_native_pyo3`, and runs the fixture replay through it
with no C library present.

## Call overhead: ctypes vs pyo3

A ctypes call converts each argument to a ctypes value, builds a `Phases` struct, crosses the
C ABI through libffi and reads a status and a detail struct back. A pyo3 call reads the Python
floats directly and calls the Rust function, with no struct copy and no libffi step. Expect the
pyo3 route to cost less per call; the correlation itself costs the same on both routes.
`python/examples/call_overhead.py` prints the best time per call of each route (f64 and f32)
after the gate step "Python: pyo3" has extracted the module to `target/pyo3/pkg`.

## Why ctypes

`ctypes` calls the same C library used by C applications. There is no extension
module to compile for a particular Python version, and no Python implementation
of the correlations. Phase properties remain inputs; no property package is required.

## Setup

From the repository root, build the shared C library, then run the example:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-fluid-twophase-capi
PYTHONPATH=python python3 python/examples/example.py
```

`PYTHONPATH=python` makes the local package importable. The package looks for the
library in this order: the path in `RICEMATH_FLUID_TWOPHASE_LIB`, then
`_lib/` next to `_native.py` (an installed wheel), then the build folder. In a checkout it loads
`target/release/libricemath_fluid_twophase_capi.so` on Linux,
`target/release/libricemath_fluid_twophase_capi.dylib` on macOS, or
`target/release/ricemath_fluid_twophase_capi.dll` on Windows, relative to the
checkout. To select another library, set `RICEMATH_FLUID_TWOPHASE_LIB` to its
absolute path before importing the package (and keep `python/` on the import path).
`LibraryNotFoundError` reports a missing library; the binding loads it on import.

## API

Import with `import pyrmathfluidtwophase as fluid`. Functions accept positional
or keyword arguments in the order and with the names shown by
`inspect.signature(fluid.function_name)`. The matching C argument order and units
are documented in [c-api.md](c-api.md). Supply one consistent unit system.

Every numerical function returns a Python `float`. Unsuffixed functions compute
in f64; `_f32` functions round all real arguments and phase properties to f32,
compute in f32, and widen the result exactly to a Python float. `Phases` is shared
by both precisions. Each numerical function can raise `FluidTwophaseError` or a
subclass from the error table below. Incorrect Python argument binding can also
raise `TypeError` before a C call.

The table names every member of `__all__`. Each C entry below has prefix
`rm_fluidtwophase_`; the full names are written explicitly.

| Python function | C function | Python result |
|---|---|---|
| `slip_void_fraction`, `slip_void_fraction_f32` | `rm_fluidtwophase_slip_void_fraction`, `rm_fluidtwophase_slip_void_fraction_f32` | `float` (f64 / widened f32) |
| `homogeneous_void_fraction`, `homogeneous_void_fraction_f32` | `rm_fluidtwophase_homogeneous_void_fraction`, `rm_fluidtwophase_homogeneous_void_fraction_f32` | `float` (f64 / widened f32) |
| `homogeneous_density`, `homogeneous_density_f32` | `rm_fluidtwophase_homogeneous_density`, `rm_fluidtwophase_homogeneous_density_f32` | `float` (f64 / widened f32) |
| `mcadams_viscosity`, `mcadams_viscosity_f32` | `rm_fluidtwophase_mcadams_viscosity`, `rm_fluidtwophase_mcadams_viscosity_f32` | `float` (f64 / widened f32) |
| `lockhart_martinelli_xtt`, `lockhart_martinelli_xtt_f32` | `rm_fluidtwophase_lockhart_martinelli_xtt`, `rm_fluidtwophase_lockhart_martinelli_xtt_f32` | `float` (f64 / widened f32) |
| `martinelli_parameter`, `martinelli_parameter_f32` | `rm_fluidtwophase_martinelli_parameter`, `rm_fluidtwophase_martinelli_parameter_f32` | `float` (f64 / widened f32) |
| `chisholm_liquid_multiplier`, `chisholm_liquid_multiplier_f32` | `rm_fluidtwophase_chisholm_liquid_multiplier`, `rm_fluidtwophase_chisholm_liquid_multiplier_f32` | `float` (f64 / widened f32) |
| `chisholm_gas_multiplier`, `chisholm_gas_multiplier_f32` | `rm_fluidtwophase_chisholm_gas_multiplier`, `rm_fluidtwophase_chisholm_gas_multiplier_f32` | `float` (f64 / widened f32) |
| `lockhart_martinelli_gradient`, `lockhart_martinelli_gradient_f32` | `rm_fluidtwophase_lockhart_martinelli_gradient`, `rm_fluidtwophase_lockhart_martinelli_gradient_f32` | `float` (f64 / widened f32) |
| `chisholm_b_coefficient`, `chisholm_b_coefficient_f32` | `rm_fluidtwophase_chisholm_b_coefficient`, `rm_fluidtwophase_chisholm_b_coefficient_f32` | `float` (f64 / widened f32) |
| `chisholm_b_multiplier`, `chisholm_b_multiplier_f32` | `rm_fluidtwophase_chisholm_b_multiplier`, `rm_fluidtwophase_chisholm_b_multiplier_f32` | `float` (f64 / widened f32) |
| `chisholm_b_gradient`, `chisholm_b_gradient_f32` | `rm_fluidtwophase_chisholm_b_gradient`, `rm_fluidtwophase_chisholm_b_gradient_f32` | `float` (f64 / widened f32) |
| `drift_flux_quality`, `drift_flux_quality_f32` | `rm_fluidtwophase_drift_flux_quality`, `rm_fluidtwophase_drift_flux_quality_f32` | `float` (f64 / widened f32) |
| `total_superficial_velocity`, `total_superficial_velocity_f32` | `rm_fluidtwophase_total_superficial_velocity`, `rm_fluidtwophase_total_superficial_velocity_f32` | `float` (f64 / widened f32) |
| `superficial_gas_velocity`, `superficial_gas_velocity_f32` | `rm_fluidtwophase_superficial_gas_velocity`, `rm_fluidtwophase_superficial_gas_velocity_f32` | `float` (f64 / widened f32) |
| `superficial_liquid_velocity`, `superficial_liquid_velocity_f32` | `rm_fluidtwophase_superficial_liquid_velocity`, `rm_fluidtwophase_superficial_liquid_velocity_f32` | `float` (f64 / widened f32) |
| `equilibrium_quality`, `equilibrium_quality_f32` | `rm_fluidtwophase_equilibrium_quality`, `rm_fluidtwophase_equilibrium_quality_f32` | `float` (f64 / widened f32) |
| `slip_quality`, `slip_quality_f32` | `rm_fluidtwophase_slip_quality`, `rm_fluidtwophase_slip_quality_f32` | `float` (f64 / widened f32) |
| `slip_ratio`, `slip_ratio_f32` | `rm_fluidtwophase_slip_ratio`, `rm_fluidtwophase_slip_ratio_f32` | `float` (f64 / widened f32) |
| `friedel_multiplier`, `friedel_multiplier_f32` | `rm_fluidtwophase_friedel_multiplier`, `rm_fluidtwophase_friedel_multiplier_f32` | `float` (f64 / widened f32) |
| `two_phase_froude_number`, `two_phase_froude_number_f32` | `rm_fluidtwophase_two_phase_froude_number`, `rm_fluidtwophase_two_phase_froude_number_f32` | `float` (f64 / widened f32) |
| `two_phase_weber_number`, `two_phase_weber_number_f32` | `rm_fluidtwophase_two_phase_weber_number`, `rm_fluidtwophase_two_phase_weber_number_f32` | `float` (f64 / widened f32) |
| `friction_gradient`, `friction_gradient_f32` | `rm_fluidtwophase_friction_gradient`, `rm_fluidtwophase_friction_gradient_f32` | `float` (f64 / widened f32) |
| `muller_steinhagen_heck_gradient`, `muller_steinhagen_heck_gradient_f32` | `rm_fluidtwophase_muller_steinhagen_heck_gradient`, `rm_fluidtwophase_muller_steinhagen_heck_gradient_f32` | `float` (f64 / widened f32) |
| `gronnerud_multiplier`, `gronnerud_multiplier_f32` | `rm_fluidtwophase_gronnerud_multiplier`, `rm_fluidtwophase_gronnerud_multiplier_f32` | `float` (f64 / widened f32) |
| `gronnerud_gradient`, `gronnerud_gradient_f32` | `rm_fluidtwophase_gronnerud_gradient`, `rm_fluidtwophase_gronnerud_gradient_f32` | `float` (f64 / widened f32) |
| `void_weighted_density`, `void_weighted_density_f32` | `rm_fluidtwophase_void_weighted_density`, `rm_fluidtwophase_void_weighted_density_f32` | `float` (f64 / widened f32) |
| `momentum_density`, `momentum_density_f32` | `rm_fluidtwophase_momentum_density`, `rm_fluidtwophase_momentum_density_f32` | `float` (f64 / widened f32) |
| `acceleration_pressure_change`, `acceleration_pressure_change_f32` | `rm_fluidtwophase_acceleration_pressure_change`, `rm_fluidtwophase_acceleration_pressure_change_f32` | `float` (f64 / widened f32) |
| `homogeneous_acceleration_pressure_change`, `homogeneous_acceleration_pressure_change_f32` | `rm_fluidtwophase_homogeneous_acceleration_pressure_change`, `rm_fluidtwophase_homogeneous_acceleration_pressure_change_f32` | `float` (f64 / widened f32) |
| `hydrostatic_gradient`, `hydrostatic_gradient_f32` | `rm_fluidtwophase_hydrostatic_gradient`, `rm_fluidtwophase_hydrostatic_gradient_f32` | `float` (f64 / widened f32) |
| `gas_velocity`, `gas_velocity_f32` | `rm_fluidtwophase_gas_velocity`, `rm_fluidtwophase_gas_velocity_f32` | `float` (f64 / widened f32) |
| `liquid_velocity`, `liquid_velocity_f32` | `rm_fluidtwophase_liquid_velocity`, `rm_fluidtwophase_liquid_velocity_f32` | `float` (f64 / widened f32) |
| `drift_flux_void_fraction`, `drift_flux_void_fraction_f32` | `rm_fluidtwophase_drift_flux_void_fraction`, `rm_fluidtwophase_drift_flux_void_fraction_f32` | `float` (f64 / widened f32) |
| `rouhani_axelsson_void_fraction`, `rouhani_axelsson_void_fraction_f32` | `rm_fluidtwophase_rouhani_axelsson_void_fraction`, `rm_fluidtwophase_rouhani_axelsson_void_fraction_f32` | `float` (f64 / widened f32) |
| `gregory_scott_void_fraction`, `gregory_scott_void_fraction_f32` | `rm_fluidtwophase_gregory_scott_void_fraction`, `rm_fluidtwophase_gregory_scott_void_fraction_f32` | `float` (f64 / widened f32) |
| `nicklin_wilkes_davidson_void_fraction`, `nicklin_wilkes_davidson_void_fraction_f32` | `rm_fluidtwophase_nicklin_wilkes_davidson_void_fraction`, `rm_fluidtwophase_nicklin_wilkes_davidson_void_fraction_f32` | `float` (f64 / widened f32) |
| `dix_void_fraction`, `dix_void_fraction_f32` | `rm_fluidtwophase_dix_void_fraction`, `rm_fluidtwophase_dix_void_fraction_f32` | `float` (f64 / widened f32) |
| `rouhani_axelsson_2_void_fraction`, `rouhani_axelsson_2_void_fraction_f32` | `rm_fluidtwophase_rouhani_axelsson_2_void_fraction`, `rm_fluidtwophase_rouhani_axelsson_2_void_fraction_f32` | `float` (f64 / widened f32) |
| `zivi_void_fraction`, `zivi_void_fraction_f32` | `rm_fluidtwophase_zivi_void_fraction`, `rm_fluidtwophase_zivi_void_fraction_f32` | `float` (f64 / widened f32) |
| `chisholm_void_fraction`, `chisholm_void_fraction_f32` | `rm_fluidtwophase_chisholm_void_fraction`, `rm_fluidtwophase_chisholm_void_fraction_f32` | `float` (f64 / widened f32) |
| `smith_void_fraction`, `smith_void_fraction_f32` | `rm_fluidtwophase_smith_void_fraction`, `rm_fluidtwophase_smith_void_fraction_f32` | `float` (f64 / widened f32) |
| `armand_void_fraction`, `armand_void_fraction_f32` | `rm_fluidtwophase_armand_void_fraction`, `rm_fluidtwophase_armand_void_fraction_f32` | `float` (f64 / widened f32) |
| `lockhart_martinelli_void_fraction`, `lockhart_martinelli_void_fraction_f32` | `rm_fluidtwophase_lockhart_martinelli_void_fraction`, `rm_fluidtwophase_lockhart_martinelli_void_fraction_f32` | `float` (f64 / widened f32) |
| `fauske_void_fraction`, `fauske_void_fraction_f32` | `rm_fluidtwophase_fauske_void_fraction`, `rm_fluidtwophase_fauske_void_fraction_f32` | `float` (f64 / widened f32) |
| `huq_loth_void_fraction`, `huq_loth_void_fraction_f32` | `rm_fluidtwophase_huq_loth_void_fraction`, `rm_fluidtwophase_huq_loth_void_fraction_f32` | `float` (f64 / widened f32) |
| `baroczy_void_fraction`, `baroczy_void_fraction_f32` | `rm_fluidtwophase_baroczy_void_fraction`, `rm_fluidtwophase_baroczy_void_fraction_f32` | `float` (f64 / widened f32) |

| Python name | C counterpart | Type or meaning |
|---|---|---|
| `thom_void_fraction`, `thom_void_fraction_f32` | `rm_fluidtwophase_thom_void_fraction`, `rm_fluidtwophase_thom_void_fraction_f32` | `float` (f64 / widened f32) |
| `thom_boiling_superheat`, `thom_boiling_superheat_f32` | `rm_fluidtwophase_thom_boiling_superheat`, `rm_fluidtwophase_thom_boiling_superheat_f32` | `float` (f64 / widened f32) |
| `cooper_pool_boiling_htc`, `cooper_pool_boiling_htc_f32` | `rm_fluidtwophase_cooper_pool_boiling_htc`, `rm_fluidtwophase_cooper_pool_boiling_htc_f32` | `float` (f64 / widened f32) |
| `chen_enhancement_factor`, `chen_enhancement_factor_f32` | `rm_fluidtwophase_chen_enhancement_factor`, `rm_fluidtwophase_chen_enhancement_factor_f32` | `float` (f64 / widened f32) |
| `chen_suppression_factor`, `chen_suppression_factor_f32` | `rm_fluidtwophase_chen_suppression_factor`, `rm_fluidtwophase_chen_suppression_factor_f32` | `float` (f64 / widened f32) |
| `nusselt_vertical_condensation_htc`, `nusselt_vertical_condensation_htc_f32` | `rm_fluidtwophase_nusselt_vertical_condensation_htc`, `rm_fluidtwophase_nusselt_vertical_condensation_htc_f32` | `float` (f64 / widened f32) |
| `shah_condensation_htc`, `shah_condensation_htc_f32` | `rm_fluidtwophase_shah_condensation_htc`, `rm_fluidtwophase_shah_condensation_htc_f32` | `float` (f64 / widened f32) |
| `critical_pressure_ratio_leung`, `critical_pressure_ratio_leung_f32` | `rm_fluidtwophase_critical_pressure_ratio_leung`, `rm_fluidtwophase_critical_pressure_ratio_leung_f32` | `float` (f64 / widened f32) |
| `critical_mass_flux_leung`, `critical_mass_flux_leung_f32` | `rm_fluidtwophase_critical_mass_flux_leung`, `rm_fluidtwophase_critical_mass_flux_leung_f32` | `float` (f64 / widened f32) |
| `critical_slip_ratio_fauske`, `critical_slip_ratio_fauske_f32` | `rm_fluidtwophase_critical_slip_ratio_fauske`, `rm_fluidtwophase_critical_slip_ratio_fauske_f32` | `float` (f64 / widened f32) |
| `critical_slip_ratio_moody`, `critical_slip_ratio_moody_f32` | `rm_fluidtwophase_critical_slip_ratio_moody`, `rm_fluidtwophase_critical_slip_ratio_moody_f32` | `float` (f64 / widened f32) |
| `fitting_multiplier_homogeneous`, `fitting_multiplier_homogeneous_f32` | `rm_fluidtwophase_fitting_multiplier_homogeneous`, `rm_fluidtwophase_fitting_multiplier_homogeneous_f32` | `float` (f64 / widened f32) |
| `fitting_multiplier_chisholm`, `fitting_multiplier_chisholm_f32` | `rm_fluidtwophase_fitting_multiplier_chisholm`, `rm_fluidtwophase_fitting_multiplier_chisholm_f32` | `float` (f64 / widened f32) |
| `Phases` | `rm_fluidtwophase_phases`, `rm_fluidtwophase_phases_f32` | Frozen dataclass: `rho_liquid`, `rho_gas`, `mu_liquid`, `mu_gas`, all floats; checked by each C call, not by the Python constructor. |
| `__version__` | `rm_fluidtwophase_version` | Version string of the loaded core library. |
| `ErrorKind` | `rm_fluidtwophase_error_kind`, `rm_fluidtwophase_error_kind_name` | IntEnum: INVALID_INPUT=1, NO_VALUE=2, NULL_POINTER=3, PANIC=4, UNKNOWN_ERROR=5. |
| `FluidTwophaseError` | Nonzero C status and error detail | Base exception for C failures; also handles unrecognized status kinds. |
| `InvalidInputError` | INVALID_INPUT | Also a ValueError; an input fails its domain check. |
| `NoValueError` | NO_VALUE | Also an ArithmeticError; no finite result exists. |
| `NullPointerError` | NULL_POINTER | Also a ValueError; a required C pointer is null. |
| `PanicError` | PANIC | A panic was caught by the std C library. |
| `UnknownError` | UNKNOWN_ERROR | An unrecognized core error variant. |
| `NearLimitWarning` | No C call | `UserWarning` subclass, emitted when C reports an input at a limit or corner. |
| `Unavailable` | No C call | Result of an uncertain call with no value: `value` is None, `unavailable` maps the field to the reason. |
| `LibraryNotFoundError` | No C call | OSError subclass for a missing library file. |

### Error fields

`FluidTwophaseError` and its subclasses expose these fields:

| Field | Python type | Meaning |
|---|---|---|
| `status` | int | Full C status, including the argument position when encoded. |
| `kind` | int | Low eight bits of the status; compare with ErrorKind. |
| `kind_name` | str | Stable C kind name, such as invalid_input or no_value. |
| `position` | int or None | Zero-based C input position; None for a bare status kind. |
| `name` | str | Core field name from detail.field, such as mu_gas inside phases. |
| `reason` | str | C detail explanation. |
| `expected`, `found`, `index` | int or None | Numeric details when their validity bits are set. |
| `expected_value`, `found_value` | float or None | Real details when their validity bits are set. |

Current errors leave all five optional numeric fields as None. For a named
argument at position k, the status is `kind + 256 * (k + 1)`. The example shows
invalid x at position 0. Error messages are available through `str(error)`.
See [C error details](c-api.md#status-and-error-details) for the ABI contract.

## Threads

The C library has no mutable error state. Every Python call allocates separate
output storage and its own detail struct. `ctypes.CDLL` releases the Python
lock (GIL) during the C call. Immutable Phases instances can be shared across
threads; do not change the library selection while calls are in progress.

`python/tests/test_threads.py` uses ThreadPoolExecutor with eight workers and
calls every f64 and f32 function on every native reference row four times.
It compares results bit for bit with a serial run, including error classes,
status, names and other error fields, and requires completion within 20 seconds.

## Equal bits

Calculations run through the C ABI to the Rust core and its libm operations.
Python performs no correlation arithmetic. An f32 result widened to Python's
float retains its f32 value exactly. Formatting may display fewer digits than
are present; the tests compare packed binary representations rather than text.

`python/tests/test_replay.py` replays the native Rust reference stream and checks
result bits, status codes and detail field names, including edge and error cases.
The gate generates the stream from the fixtures; no expected value is typed by hand.
Run the same Python checks from the repository root after building the C library:

```sh
ruff check --config tools/lint/ruff.toml python
ruff format --config tools/lint/ruff.toml --check python
mkdir -p target/python
nice -n 10 cargo run --offline --locked -j 2 --quiet -p ricemath-fluid-twophase-wasm --example fixture_results > target/python/fixture_results.tsv
PYTHONPATH=python RICEMATH_FLUID_TWOPHASE_RESULTS="$PWD/target/python/fixture_results.tsv" python3 -m pytest -q -p no:cacheprovider python/tests
nice -n 10 tools/gate.sh
```

## Example

[The Python example](../python/examples/example.py) uses the same illustrative
water and steam properties as [the C example](../capi/examples/example.c), shows
both precisions, and reports an invalid quality. It prints with sys.stdout.write.
`python/tests/test_example.py` runs it in a subprocess and compares its output
with the nonempty block below and the C document's block. It also checks that
the API table covers every public name.

<!-- expected output of python/examples/example.py -->
```text
homogeneous_void_fraction: 0.994420103193071
zivi_void_fraction: 0.938365521399099
lockhart_martinelli_xtt: 0.246811615256008
friedel_multiplier: 125.160406724818
hydrostatic_gradient: 584.751671174028 Pa/m
zivi_void_fraction_f32: 0.938366
invalid x: code=257 kind=1 name=invalid_input position=0 field=x reason=outside its interval
```

## Uncertain inputs

Plain calls come first in this page and do not change. Every function that has a C `_propagate` form
also takes uncertain arguments with the same name and the same parameters. An uncertain value is any
object with numeric `nominal` and `std_dev` attributes. The package inspects them only after an
argument fails the plain number check, so the plain path has no extra probe or import. It makes no
import of an uncertainty package.

| Call | Plain | Uncertain |
|---|---|---|
| `zivi_void_fraction(x, phases)` | `x` is a float; result is a float | `x` or a `Phases` field has `nominal` and `std_dev`; result has the type of your operators |
| `martinelli_parameter(dp_liquid, dp_gas)` | two floats | one or both uncertain, mixed with plain numbers |

The package calls the C function `rm_fluidtwophase_<name>_propagate` once. It builds each result as
`value + sum(g[i] * (x[i] - x[i].nominal))` with the operators of the caller, where `g` is the
gradient. If the objects have `covariance(other)`, the correlation matrix is passed to C. An
identical object in two arguments has correlation one. The five functions of module basic
(`homogeneous_void_fraction`, `homogeneous_density`, `mcadams_viscosity`, `lockhart_martinelli_xtt`,
`slip_void_fraction`) take uncertain inputs like all other functions. No array function exists in
Python, so no batch call accepts uncertain elements.

Errors: a bad `std_dev` raises `InvalidInputError` with field `std_dev`; a non-numeric `nominal` or
`std_dev` raises `TypeError` that names the input; C errors keep their classes. A near-limit note
emits `NearLimitWarning` naming the input; the value and gradient still hold. If no value exists
the call returns `Unavailable`.

Plain and uncertain calls side by side (plain calls do not change):

```python
import pyrmathfluidtwophase as fluid

phases = fluid.Phases(958.35, 0.5975, 2.82e-4, 1.227e-5)
plain = fluid.zivi_void_fraction(0.1, phases)              # float
measured = fluid.zivi_void_fraction(my_value, phases)      # my_value has nominal and std_dev
```

## The pyo3 module

The folder `python/pyo3` builds the compiled module `pyrmathfluidtwophase._native_pyo3` (maturin, one
abi3 wheel for Python 3.11 and later). It has every public function of the ctypes package, f64 and
`_f32`, with the same names and parameters, and raises the same error classes and status numbers.
A `phases` argument is any object with the fields `rho_liquid`, `rho_gas`, `mu_liquid` and `mu_gas`;
another object raises `TypeError`, as in the ctypes package. The math runs with the GIL released.
The ctypes package has no slice input and no default, so the module has none. The stubs are in
`python/pyrmathfluidtwophase/_native_pyo3.pyi`; `python/tests/test_pyo3_functions.py` compares both layers.

## Boiling, condensation, critical flow and fittings

The Python API includes the thirteen functions listed as built in
[the expansion status](expansion/x39-flow-pattern-maps-taitel-duk.md),
with f64 and `_f32` forms through both backends. Scalar argument names, SI units
and domains match Rust; the package README gives each signature and example.
The fixture replay checks exact Rust result bits and error fields for both
precisions, and the thread test includes every replay row.
