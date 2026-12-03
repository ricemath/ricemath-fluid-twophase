# C API

The C library in `capi/` is a thin layer over the Rust crate: it has no formulas
of its own, no persistent state and no allocation. Each successful result has the
bits of the corresponding Rust result at the same precision. It is not published.

## Build and link

From the repository root, build the static and shared libraries:

```sh
cargo build --release -p ricemath-fluid-twophase-capi
```

On Linux, compile a caller `prog.c` with the static library:

```sh
cc -std=c99 -I capi/include prog.c target/release/libricemath_fluid_twophase_capi.a -ldl -lpthread -lm -o prog
./prog
```

Or link the shared library:

```sh
cc -std=c99 -I capi/include prog.c -L target/release -lricemath_fluid_twophase_capi -lm -o prog
LD_LIBRARY_PATH=target/release ./prog
```

For a microcontroller, install the target with Rust's tools, then build a
`no_std` static library:

```sh
cargo rustc --release -p ricemath-fluid-twophase-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf
```

The bare-metal library contains a panic handler that loops. Link only one Rust
static library into the firmware; combine Rust components before making that
library. Supply the target's linker configuration in the consuming application.

The C99 header [ricemath_fluidtwophase.h](../capi/include/ricemath_fluidtwophase.h)
is generated from the boundary declarations, and the gate checks it:

```sh
python3 -I tools/gen_capi.py
```

## Names, properties and constants

`rm_fluidtwophase_<function>` takes `double` for Rust `f64`;
`rm_fluidtwophase_<function>_f32` takes `float` for Rust `f32`.
Arguments follow the Rust function's order, with a pointer to
`rm_fluidtwophase_phases` where Rust takes `Phases`, followed by `out`, then
`detail`. The f32 variant uses `rm_fluidtwophase_phases_f32` instead.
All fallible functions return an `int32_t` status, including the constructors.
Only `rm_fluidtwophase_error_kind`, `rm_fluidtwophase_error_kind_name` and
`rm_fluidtwophase_version` omit `out` and `detail`.

Both phase structs have these fields in order (four `double` or four `float`):

| Field | Meaning | SI unit |
|---|---|---|
| `rho_liquid` | Liquid density | kg/m³ |
| `rho_gas` | Gas density | kg/m³ |
| `mu_liquid` | Liquid dynamic viscosity | Pa s |
| `mu_gas` | Gas dynamic viscosity | Pa s |

`rm_fluidtwophase_phases_new(rho_liquid, rho_gas, mu_liquid, mu_gas, out, detail)`
and its `_f32` variant validate and write the struct. As in `Phases::new`, each
property must be finite and positive, checked in field order; then
`rho_gas < rho_liquid` and `mu_gas <= mu_liquid` are checked in that order.
Equal viscosities are allowed; equal densities are rejected. Every call taking a
phase pointer rebuilds and checks `Phases`, including manually filled C structs.

The five coefficient macros are unitless:

| Macro (prefix `RM_FLUIDTWOPHASE_`) | Value |
|---|---|
| `CHISHOLM_C_TT` | 20 |
| `CHISHOLM_C_VT` | 12 |
| `CHISHOLM_C_TV` | 10 |
| `CHISHOLM_C_VV` | 5 |
| `SMITH_K` | 0.4 |

For Chisholm, the first suffix describes liquid flow, the second gas flow:
T is turbulent and V is viscous (laminar).

## Functions and units

Use one consistent unit set per call ([PLAN.md](../PLAN.md), design point C2).
The following are SI examples. Names omit `rm_fluidtwophase_`; every row also has
an `_f32` export. Arguments shown precede `out, detail`; `phases` is a pointer.
`x` is gas mass quality, `alpha` gas volume fraction, `slip` gas/liquid velocity
ratio. Those, `martinelli`, `c`, `c0`, friction factors and `sin_angle` are unitless.
`mass_flux` is kg/(m² s), `diameter` m, `sigma` N/m, `g` m/s²,
`density` kg/m³, `drift_velocity` m/s, all `dp_*` Pa/m, and all enthalpies J/kg.

| Rust module | Function | Arguments | Result (SI) |
|---|---|---|---|
| basic | `homogeneous_void_fraction` | x, phases | unitless |
| basic | `homogeneous_density` | x, phases | kg/m³ |
| basic | `mcadams_viscosity` | x, phases | Pa s |
| basic | `lockhart_martinelli_xtt` | x, phases | unitless |
| basic | `slip_void_fraction` | x, phases, slip | unitless |
| void_slip | `zivi_void_fraction` | x, phases | unitless |
| void_slip | `chisholm_void_fraction` | x, phases | unitless |
| void_slip | `smith_void_fraction` | x, phases | unitless |
| void_slip | `armand_void_fraction` | x, phases | unitless |
| void_slip | `lockhart_martinelli_void_fraction` | x, phases | unitless |
| void_drift | `drift_flux_void_fraction` | x, phases, mass_flux, c0, drift_velocity | unitless |
| void_drift | `rouhani_axelsson_void_fraction` | x, phases, sigma, mass_flux, g | unitless |
| chisholm | `martinelli_parameter` | dp_liquid, dp_gas | unitless |
| chisholm | `chisholm_liquid_multiplier` | martinelli, c | unitless |
| chisholm | `chisholm_gas_multiplier` | martinelli, c | unitless |
| chisholm | `lockhart_martinelli_gradient` | dp_liquid, dp_gas, c | Pa/m |
| friedel | `friedel_multiplier` | x, phases, sigma, mass_flux, diameter, f_liquid_only, f_gas_only, g | unitless |
| friedel | `two_phase_froude_number` | mass_flux, density, diameter, g | unitless |
| friedel | `two_phase_weber_number` | mass_flux, density, diameter, sigma | unitless |
| gradient | `friction_gradient` | darcy_f, mass_flux, diameter, density | Pa/m |
| gradient | `muller_steinhagen_heck_gradient` | x, dp_liquid_only, dp_gas_only | Pa/m |
| separated | `void_weighted_density` | alpha, phases | kg/m³ |
| separated | `momentum_density` | x, alpha, phases | kg/m³ |
| separated | `hydrostatic_gradient` | alpha, phases, g, sin_angle | Pa/m (signed) |
| separated | `gas_velocity` | x, alpha, phases, mass_flux | m/s |
| separated | `liquid_velocity` | x, alpha, phases, mass_flux | m/s |
| flow | `superficial_gas_velocity` | x, phases, mass_flux | m/s |
| flow | `superficial_liquid_velocity` | x, phases, mass_flux | m/s |
| flow | `equilibrium_quality` | enthalpy, h_liquid, h_gas | unitless |
| flow | `slip_quality` | alpha, phases, slip | unitless |
| flow | `slip_ratio` | x, alpha, phases | unitless |
| chisholm | `chisholm_b_coefficient` | gamma, mass_flux | unitless |
| chisholm | `chisholm_b_multiplier` | x, dp_liquid_only, dp_gas_only, mass_flux | unitless |
| chisholm | `chisholm_b_gradient` | x, dp_liquid_only, dp_gas_only, mass_flux | Pa/m |
| flow | `drift_flux_quality` | alpha, phases, mass_flux, c0, drift_velocity | unitless |
| flow | `total_superficial_velocity` | x, phases, mass_flux | m/s |

| gradient | `gronnerud_multiplier` | x, phases, mass_flux, diameter, g | unitless |
| gradient | `gronnerud_gradient` | x, phases, dp_liquid_only, mass_flux, diameter, g | Pa/m |
| separated | `acceleration_pressure_change` | mass_flux, x_in, alpha_in, phases_in, x_out, alpha_out, phases_out | Pa |
| separated | `homogeneous_acceleration_pressure_change` | mass_flux, x_in, phases_in, x_out, phases_out | Pa |
| void_drift | `gregory_scott_void_fraction` | x, phases | unitless |
| void_drift | `nicklin_wilkes_davidson_void_fraction` | x, phases, mass_flux, diameter, g | unitless |
| void_drift | `dix_void_fraction` | x, phases, sigma, mass_flux, g | unitless |
| void_drift | `rouhani_axelsson_2_void_fraction` | x, phases, sigma, mass_flux, diameter, g | unitless |
| void_slip | `fauske_void_fraction` | x, phases | unitless |
| void_slip | `huq_loth_void_fraction` | x, phases | unitless |
| void_slip | `baroczy_void_fraction` | x, phases | unitless |

The acceleration functions take separate inlet and outlet phase pointers.
Both are checked before the core call; phase errors identify the corresponding pointer position.

## Status and error details

Success is 0. For a named argument at zero-based position `k`, the status is
`kind + 256 * (k + 1)`; without a named argument it is just `kind`.
For an encoded position, recover `k` with `code / 256 - 1`; a bare kind has
no argument position. In a function taking `phases`, all four property errors
use that argument's position. In `phases_new`, each property is its own argument.

| Macro (prefix `RM_FLUIDTWOPHASE_`) | Kind | Stable name | Meaning |
|---|---|---|---|
| `OK` | 0 | `ok` | Success |
| `INVALID_INPUT` | 1 | `invalid_input` | Core input check failed |
| `NO_VALUE` | 2 | `no_value` | No finite result, including overflow |
| `NULL_POINTER` | 3 | `null_pointer` | Required pointer is null |
| `PANIC` | 4 | `panic` | Internal panic caught with std |
| `UNKNOWN_ERROR` | 5 | `unknown_error` | Unrecognized core error variant |

`rm_fluidtwophase_error_kind(code)` extracts the low eight bits.
`rm_fluidtwophase_error_kind_name(code)` accepts the whole code or a kind and
returns its name (`unknown` for other kinds). These kind numbers and names are
stable for bindings in other languages. For example, invalid `x` at position 0
gives 257; an invalid viscosity inside `phases` at position 1 gives 513.

The optional final `rm_fluidtwophase_error_detail *detail` is caller-owned and
shared by both precisions. Its size is 208 bytes on every supported target:

| Field | C type | Byte offset |
|---|---|---|
| `code` | int32_t | 0 |
| `set` | uint32_t | 4 |
| `expected` | uint64_t | 8 |
| `found` | uint64_t | 16 |
| `index` | uint64_t | 24 |
| `expected_value` | double | 32 |
| `found_value` | double | 40 |
| `field` | char[32] | 48 |
| `reason` | char[128] | 80 |

`code` equals the returned status. `field` gives the core name, for example
`mu_gas`, while the status identifies the C argument `phases`. `reason` explains
the failure. Both strings are NUL-terminated UTF-8 and zero padded.
The validity bits are `RM_FLUIDTWOPHASE_DETAIL_EXPECTED` (1),
`RM_FLUIDTWOPHASE_DETAIL_FOUND` (2), `RM_FLUIDTWOPHASE_DETAIL_INDEX` (4),
`RM_FLUIDTWOPHASE_DETAIL_EXPECTED_VALUE` (8) and
`RM_FLUIDTWOPHASE_DETAIL_FOUND_VALUE` (16), each for its corresponding numeric
field. No present error sets a bit, so `set` and those numeric fields are zero.
On success the entire detail struct is zero, including strings.

## Output, pointers, panics and threads

On success the library writes `*out` once; on any error it leaves `*out`
unchanged. Required null pointers return `NULL_POINTER` with their argument
position. Null `detail` is allowed. Other pointers must be aligned and valid
for their types during the call, and output storage must be writable.
`detail` must not overlap any other argument; overlap is not checked.

Checks run in this order: required null pointers in argument order, phase
construction, core input checks and computation. The library writes output only
on success, then writes the entire detail once after panic capture, then returns.
With std, caught internal panics give `PANIC`; without std there is no panic
capture (the bare-metal panic handler loops). Core calculations return errors.

Calls can run concurrently with separate output storage and one detail struct
for each call in progress. The library stores no error state.
`rm_fluidtwophase_version()` returns the core crate version as a static
NUL-terminated string. Version and kind-name strings must not be modified or freed.

## Example

[The C99 program](../capi/examples/example.c) uses water and steam properties at
1 bar, shows both precisions, and reports an invalid quality with its details.
The gate compiles it with both libraries and compares both outputs below.

<!-- expected output of capi/examples/example.c -->
```text
homogeneous_void_fraction: 0.994420103193071
zivi_void_fraction: 0.938365521399099
lockhart_martinelli_xtt: 0.246811615256008
friedel_multiplier: 125.160406724818
hydrostatic_gradient: 584.751671174028 Pa/m
zivi_void_fraction_f32: 0.938366
invalid x: code=257 kind=1 name=invalid_input position=0 field=x reason=outside its interval
```
