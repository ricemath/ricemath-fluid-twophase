# MATLAB and Octave binding

## Status

The functions in `matlab/` call the Rust C library through one MEX gateway.
They are not published; no File Exchange upload or package distribution is provided.
Octave 8 or newer and `mkoctfile` are required for the checked build below.
The package contains a binary for the platform and Octave ABI used to build it.
Rebuild it for another platform or Octave ABI.

## Build with Octave

Run these commands from the repository root. Rust and the Octave development
headers must be installed. These are the Linux commands used by the gate:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-fluid-twophase-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_fluid_twophase_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_fluidtwophase_mex.mex
```

For direct use, add absolute paths so that changing the current folder is safe:

```matlab
root = pwd();
addpath(fullfile(root, 'matlab', 'src'), fullfile(root, 'matlab', 'generated'), ...
        fullfile(root, 'target', 'matlab'));
```

To create and install an Octave package instead, use a fresh Octave session:

```matlab
root = pwd();
addpath(fullfile(root, 'matlab', 'pkg'));
archive = build_pkg(tempname(), ...
                    fullfile(root, 'target', 'matlab', 'ricemath_fluidtwophase_mex.mex'));
pkg('install', '-local', archive);
pkg('load', 'ricemath-fluidtwophase');
```

`build_pkg(out_dir, mex_file)` returns the absolute archive path. It stages
`matlab/src`, the generated `+ricemath` namespace, the MEX binary, DESCRIPTION,
an INDEX made from `python3 -I tools/matlab/gen_mex.py --list`, and both licence
files under `out_dir`. Octave also requires COPYING; it contains the MIT licence.
The staging folder is removed on success or failure. The archive is named
`ricemath-fluidtwophase-0.1.0.tar.gz`. Output inside the checkout is rejected.
Python 3 is needed to build the archive, but not to use the installed package.
The metadata follows the installed Octave manual, sections 37.4.1 (DESCRIPTION)
and 37.4.2 (INDEX); `help pkg` documents install, load, prefix and local_list.

## Build with MATLAB

Build the C static library as above, then use this Linux MATLAB command from
the repository root (adjust native linker libraries for other platforms):

```matlab
mex('-R2018a', '-Icapi/include', '-Imatlab/src', '-Imatlab/generated', ...
    'matlab/src/mex_core.c', 'target/release/libricemath_fluid_twophase_capi.a', ...
    '-ldl', '-lpthread', '-lm', '-outdir', 'target/matlab', ...
    '-output', 'ricemath_fluidtwophase_mex');
```

Use the direct `addpath` commands above. MATLAB does not use the Octave package.
The gate does not run MATLAB: no MATLAB licence is available to the gate.
MATLAB compilation and `checkcode` remain owner steps (D54).

## API

Every call uses the namespace `ricemath.fluidtwophase`. In the table, `f` is
shorthand for that namespace in call descriptions, not a MATLAB variable.
The C export column gives the double export; numeric functions and `phases_new`
also have an `_f32` export. `version` has one precision-independent C export.
The C helpers `rm_fluidtwophase_error_kind` and
`rm_fluidtwophase_error_kind_name` are used by the gateway to decode errors;
they are not separate MATLAB functions.

Inputs are full, real `double` or `single` arrays, with scalar expansion and
broadcasting across compatible singleton dimensions. Integer, complex and sparse
arrays are rejected. Any `single` input, including a phase field, selects f32
for the entire call; otherwise the call uses f64. Numeric results retain the
broadcast shape and selected type. Empty arrays retain their broadcast shape.
`phases_new` returns a struct with `rho_liquid`, `rho_gas`, `mu_liquid`, `mu_gas`
arrays. Densities use kg/m³ and viscosities Pa s in SI.

Use one consistent unit system. `x` is gas mass quality, `alpha` gas volume
fraction, and `slip` gas/liquid velocity ratio. `mass_flux` is kg/(m² s),
`diameter` m, `sigma` N/m, `g` m/s², `density` kg/m³, `drift_velocity` m/s,
`sin_angle` dimensionless, `dp_*` Pa/m, and enthalpies J/kg.
Other coefficients, friction factors and multipliers are dimensionless.
The table lists arguments in call order and result fields or units.

| Function | C export (double) | MATLAB call and arguments | Result fields or units |
|---|---|---|---|
| `acceleration_pressure_change` | `rm_fluidtwophase_acceleration_pressure_change` | `f.acceleration_pressure_change(mass_flux, x_in, alpha_in, phases_in, x_out, alpha_out, phases_out)` | Pa numeric array |
| `armand_void_fraction` | `rm_fluidtwophase_armand_void_fraction` | `f.armand_void_fraction(x, phases)` | unitless numeric array |
| `baroczy_void_fraction` | `rm_fluidtwophase_baroczy_void_fraction` | `f.baroczy_void_fraction(x, phases)` | unitless numeric array |
| `chisholm_b_coefficient` | `rm_fluidtwophase_chisholm_b_coefficient` | `f.chisholm_b_coefficient(gamma, mass_flux)` | unitless numeric array |
| `chisholm_b_gradient` | `rm_fluidtwophase_chisholm_b_gradient` | `f.chisholm_b_gradient(x, dp_liquid_only, dp_gas_only, mass_flux)` | Pa/m numeric array |
| `chisholm_b_multiplier` | `rm_fluidtwophase_chisholm_b_multiplier` | `f.chisholm_b_multiplier(x, dp_liquid_only, dp_gas_only, mass_flux)` | unitless numeric array |
| `chisholm_gas_multiplier` | `rm_fluidtwophase_chisholm_gas_multiplier` | `f.chisholm_gas_multiplier(martinelli, c)` | unitless numeric array |
| `chisholm_liquid_multiplier` | `rm_fluidtwophase_chisholm_liquid_multiplier` | `f.chisholm_liquid_multiplier(martinelli, c)` | unitless numeric array |
| `chisholm_void_fraction` | `rm_fluidtwophase_chisholm_void_fraction` | `f.chisholm_void_fraction(x, phases)` | unitless numeric array |
| `dix_void_fraction` | `rm_fluidtwophase_dix_void_fraction` | `f.dix_void_fraction(x, phases, sigma, mass_flux, g)` | unitless numeric array |
| `drift_flux_quality` | `rm_fluidtwophase_drift_flux_quality` | `f.drift_flux_quality(alpha, phases, mass_flux, c0, drift_velocity)` | unitless numeric array |
| `drift_flux_void_fraction` | `rm_fluidtwophase_drift_flux_void_fraction` | `f.drift_flux_void_fraction(x, phases, mass_flux, c0, drift_velocity)` | unitless numeric array |
| `equilibrium_quality` | `rm_fluidtwophase_equilibrium_quality` | `f.equilibrium_quality(enthalpy, h_liquid, h_gas)` | unitless numeric array |
| `fauske_void_fraction` | `rm_fluidtwophase_fauske_void_fraction` | `f.fauske_void_fraction(x, phases)` | unitless numeric array |
| `friction_gradient` | `rm_fluidtwophase_friction_gradient` | `f.friction_gradient(darcy_f, mass_flux, diameter, density)` | Pa/m numeric array |
| `friedel_multiplier` | `rm_fluidtwophase_friedel_multiplier` | `f.friedel_multiplier(x, phases, sigma, mass_flux, diameter, f_liquid_only, f_gas_only, g)` | unitless numeric array |
| `functions` | — (gateway discovery) | `f.functions()` | cell array of bound names |
| `gas_velocity` | `rm_fluidtwophase_gas_velocity` | `f.gas_velocity(x, alpha, phases, mass_flux)` | m/s numeric array |
| `gregory_scott_void_fraction` | `rm_fluidtwophase_gregory_scott_void_fraction` | `f.gregory_scott_void_fraction(x, phases)` | unitless numeric array |
| `gronnerud_gradient` | `rm_fluidtwophase_gronnerud_gradient` | `f.gronnerud_gradient(x, phases, dp_liquid_only, mass_flux, diameter, g)` | Pa/m numeric array |
| `gronnerud_multiplier` | `rm_fluidtwophase_gronnerud_multiplier` | `f.gronnerud_multiplier(x, phases, mass_flux, diameter, g)` | unitless numeric array |
| `homogeneous_acceleration_pressure_change` | `rm_fluidtwophase_homogeneous_acceleration_pressure_change` | `f.homogeneous_acceleration_pressure_change(mass_flux, x_in, phases_in, x_out, phases_out)` | Pa numeric array |
| `homogeneous_density` | `rm_fluidtwophase_homogeneous_density` | `f.homogeneous_density(x, phases)` | kg/m^3 numeric array |
| `homogeneous_void_fraction` | `rm_fluidtwophase_homogeneous_void_fraction` | `f.homogeneous_void_fraction(x, phases)` | unitless numeric array |
| `huq_loth_void_fraction` | `rm_fluidtwophase_huq_loth_void_fraction` | `f.huq_loth_void_fraction(x, phases)` | unitless numeric array |
| `hydrostatic_gradient` | `rm_fluidtwophase_hydrostatic_gradient` | `f.hydrostatic_gradient(alpha, phases, g, sin_angle)` | Pa/m numeric array |
| `liquid_velocity` | `rm_fluidtwophase_liquid_velocity` | `f.liquid_velocity(x, alpha, phases, mass_flux)` | m/s numeric array |
| `lockhart_martinelli_gradient` | `rm_fluidtwophase_lockhart_martinelli_gradient` | `f.lockhart_martinelli_gradient(dp_liquid, dp_gas, c)` | Pa/m numeric array |
| `lockhart_martinelli_void_fraction` | `rm_fluidtwophase_lockhart_martinelli_void_fraction` | `f.lockhart_martinelli_void_fraction(x, phases)` | unitless numeric array |
| `lockhart_martinelli_xtt` | `rm_fluidtwophase_lockhart_martinelli_xtt` | `f.lockhart_martinelli_xtt(x, phases)` | unitless numeric array |
| `martinelli_parameter` | `rm_fluidtwophase_martinelli_parameter` | `f.martinelli_parameter(dp_liquid, dp_gas)` | unitless numeric array |
| `mcadams_viscosity` | `rm_fluidtwophase_mcadams_viscosity` | `f.mcadams_viscosity(x, phases)` | Pa s numeric array |
| `momentum_density` | `rm_fluidtwophase_momentum_density` | `f.momentum_density(x, alpha, phases)` | kg/m^3 numeric array |
| `muller_steinhagen_heck_gradient` | `rm_fluidtwophase_muller_steinhagen_heck_gradient` | `f.muller_steinhagen_heck_gradient(x, dp_liquid_only, dp_gas_only)` | Pa/m numeric array |
| `nicklin_wilkes_davidson_void_fraction` | `rm_fluidtwophase_nicklin_wilkes_davidson_void_fraction` | `f.nicklin_wilkes_davidson_void_fraction(x, phases, mass_flux, diameter, g)` | unitless numeric array |
| `phases_new` | `rm_fluidtwophase_phases_new` | `f.phases_new(rho_liquid, rho_gas, mu_liquid, mu_gas)` | phase struct (kg/m^3, Pa s) |
| `rouhani_axelsson_2_void_fraction` | `rm_fluidtwophase_rouhani_axelsson_2_void_fraction` | `f.rouhani_axelsson_2_void_fraction(x, phases, sigma, mass_flux, diameter, g)` | unitless numeric array |
| `rouhani_axelsson_void_fraction` | `rm_fluidtwophase_rouhani_axelsson_void_fraction` | `f.rouhani_axelsson_void_fraction(x, phases, sigma, mass_flux, g)` | unitless numeric array |
| `slip_quality` | `rm_fluidtwophase_slip_quality` | `f.slip_quality(alpha, phases, slip)` | unitless numeric array |
| `slip_ratio` | `rm_fluidtwophase_slip_ratio` | `f.slip_ratio(x, alpha, phases)` | unitless numeric array |
| `slip_void_fraction` | `rm_fluidtwophase_slip_void_fraction` | `f.slip_void_fraction(x, phases, slip)` | unitless numeric array |
| `smith_void_fraction` | `rm_fluidtwophase_smith_void_fraction` | `f.smith_void_fraction(x, phases)` | unitless numeric array |
| `superficial_gas_velocity` | `rm_fluidtwophase_superficial_gas_velocity` | `f.superficial_gas_velocity(x, phases, mass_flux)` | m/s numeric array |
| `superficial_liquid_velocity` | `rm_fluidtwophase_superficial_liquid_velocity` | `f.superficial_liquid_velocity(x, phases, mass_flux)` | m/s numeric array |
| `total_superficial_velocity` | `rm_fluidtwophase_total_superficial_velocity` | `f.total_superficial_velocity(x, phases, mass_flux)` | m/s numeric array |
| `two_phase_froude_number` | `rm_fluidtwophase_two_phase_froude_number` | `f.two_phase_froude_number(mass_flux, density, diameter, g)` | unitless numeric array |
| `two_phase_weber_number` | `rm_fluidtwophase_two_phase_weber_number` | `f.two_phase_weber_number(mass_flux, density, diameter, sigma)` | unitless numeric array |
| `version` | `rm_fluidtwophase_version` | `f.version()` | version text |
| `void_weighted_density` | `rm_fluidtwophase_void_weighted_density` | `f.void_weighted_density(alpha, phases)` | kg/m^3 numeric array |
| `zivi_void_fraction` | `rm_fluidtwophase_zivi_void_fraction` | `f.zivi_void_fraction(x, phases)` | unitless numeric array |

With one output, `result = ricemath.fluidtwophase.<function>(...)` throws on a
C error. Identifiers are `ricemath:fluidtwophase:invalid_input`,
`ricemath:fluidtwophase:no_value`, `ricemath:fluidtwophase:null_pointer`,
`ricemath:fluidtwophase:panic`, and `ricemath:fluidtwophase:unknown_error`.
The exception message is the Rust error message.

With two outputs, `[result, err] = ricemath.fluidtwophase.<function>(...)`
returns `err = []` on success. On a C error, `result = []` and `err` has fields
`status`, `code` (equal to status), `kind_name`, `message`, `set`, `field`,
and `reason`. An array call fails as a whole; no partial result is returned.
Input type and incompatible shape errors from the MATLAB wrapper still throw
in either form. Error status encoding and validation order are described in
[the C API](c-api.md). Current C errors have `set = 0`; optional numeric detail
fields are included by the gateway only when their corresponding bits are set.
No error state is kept between calls.

## Bits

Numeric results use the same Rust computation and `libm` as the C API, with
no MATLAB formula implementation. The gate compares result bits for both
precisions against native Rust results for every generated fixture row.
It also checks status codes and C detail fields on errors. `single` inputs
are converted before calling f32; casting an f64 answer afterwards is different.
These checks establish parity with the core, not experimental correlation accuracy.
No published validity ranges are checked; see [PLAN.md](../PLAN.md).

## Lint and tests

Run `tools/gate.sh` from the repository root; success ends with `GATE GREEN`.
It checks generated files with `python3 -I tools/matlab/gen_mex.py --check`,
runs available `mh_style`, `mh_lint` and `mh_metric --ci` over `matlab/`, and
checks the C gateway with the configured compiler, clang-tidy and cppcheck.
It builds the MEX gateway, produces native Rust fixture results, and runs
every `matlab/tests/test_*.m` via `matlab/tests/run_tests.m`.
The replay checks every fixture in both precisions, including bits and errors.

Allowed exceptions require a reason: `% mh:ignore_style -- <reason>` or
`%| pragma Justify(mh_metric, "<metric>", "<reason>");`.
No exceptions are needed by the example or package builder.

`test_docs.m` checks the example block against the script and compares captured
output line by line. A changed output line reports its line number. It also
checks that every name from `--list` appears here. `test_pkg.m` builds, installs,
loads and uninstalls the package with a temporary prefix and package list in an
isolated Octave process. It calls the installed gateway without checkout binding
paths. `onCleanup` removes the temporary folders even on failure.

## Example

These are illustrative SI phase properties, not a fluid property database.
The script is [matlab/examples/example.m](../matlab/examples/example.m).

```matlab
% EXAMPLE Compute flow quantities from illustrative SI phase properties.
% Copyright (c) 2026 Kevin J. Rice
phases = ricemath.fluidtwophase.phases_new(1000, 1, 0.001, 0.00001);
alpha = ricemath.fluidtwophase.homogeneous_void_fraction(0.01, phases);
fprintf('homogeneous_void_fraction: %.12g\n', alpha);
zivi = ricemath.fluidtwophase.zivi_void_fraction(0.01, phases);
fprintf('zivi_void_fraction: %.12g\n', zivi);
gradient = ricemath.fluidtwophase.friction_gradient(0.02, 100, 0.05, 1000);
fprintf('friction_gradient: %.12g Pa/m\n', gradient);
velocity = ricemath.fluidtwophase.superficial_gas_velocity(0.01, phases, 100);
fprintf('superficial_gas_velocity: %.12g m/s\n', velocity);
[value, err] = ricemath.fluidtwophase.homogeneous_void_fraction(-1, phases);
fprintf('invalid x: code=%.12g name=%s field=%s reason=%s\n', ...
        err.status, err.kind_name, err.field, err.reason);
```

<!-- expected output of matlab/examples/example.m -->
```text
homogeneous_void_fraction: 0.90991810737
zivi_void_fraction: 0.502512562814
friction_gradient: 2 Pa/m
superficial_gas_velocity: 1 m/s
invalid x: code=257 name=invalid_input field=x reason=outside its interval
```
