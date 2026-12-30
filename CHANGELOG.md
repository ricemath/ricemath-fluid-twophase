# Release notes

This file lists what is new for a user in each release.

## Unreleased

- Review gate: with `SKYBUILD_REVIEW_BASE` set, `tools/gate.sh` runs only the steps of the languages that the change touches (`tools/gate_scope.py`); a failing step of that shorter gate makes the whole gate run. The merge gate runs every step, as before. No result changes.
- GitHub check runs with corrected tool versions.
- Pages: Kotlin, PHP, Swift and Visual Basic have a page each. It says that the package is in preparation and names the page to use now.
- C library: the shared library now names itself (SONAME `libricemath_fluid_twophase_capi.so` on Linux, install name `@rpath/libricemath_fluid_twophase_capi.dylib` on macOS), so a program finds it where it is installed, not in the build folder. The release archives are checked for the name and run from a new folder. See `docs/c-api.md`.
- CI: the Alpine test job in `release-ci.yml` passes `LIB_CRATE` into the container with `docker run -e`, so `cargo test --exclude "$LIB_CRATE"` no longer fails with "parameter not set". A test (`tests/release_ci_container_env.rs`) checks that every `LIB_` variable the container script uses is passed with `-e`. No result changes.
- Package: the crate package no longer holds the tests of the repository itself (documents, lint, generators, other languages); `cargo test` in the unpacked crate runs only the function tests and passes with no python3, node or git. The gate and the platform run (`release-ci.yml`) test the unpacked package. No result changes.
- Ada gate: `tools/gate.sh` puts `$HOME/.local/opt/gnatcheck/gate-bin` first on PATH when it exists, so the gnatcheck step runs instead of printing `SKIPPED: gnatcheck`. A non-zero gnatcheck exit is red and prints the findings. A missing AUnit is red when gprbuild is found. `ada/gnatcheck.rules` has the four rules in the form gnatcheck knows. `Call_C` in `Measured` is split into private helpers (cyclomatic complexity 60 to under 20). No result changes.
- Rust API change (for release 0.2.0): `uncertain::Measured`, `Uncertain`, `Warning`, `WarningKind`, `Unavailable` and `Field` are now the shared types of `ricemath-core` (`ricemath_core::measured`), so a measured value goes into any ricemath library with no conversion. `Measured::new` now returns the shared `ricemath_core::measured::UncertainError`; `?` changes it into this library's `UncertainError` with the same texts. `Measured` fields are read with `value()` and `std_dev()`. `uncertain::Fraction` is exported for `Measured::from_fraction`. No result changes.
- Ada docs: `docs/ada.md`, `ada/README.md` and `README.md` now say that the uncertainty forms (package `Ricemath_Fluid_Twophase.Measured`) need the C library `ricemath-fluid-twophase-capi`, and that the packages that depend on it need the library when linked, even for plain calls. `tools/check_ada_c_library.py` runs in the gate and fails when the Ada page does not name the package and the C library. No code changes.
- CI: the gate workflow runs on pushes to `main`, `dev-*` and `release/**`, on tags and on pull requests, not on each push of a task branch; a newer push cancels the older run of the same branch, except for tags and release branches.
- Rust: the functions of 11 modules now show their sources and their method in the rustdoc (`# References`), in `docs/pages/functions.md` and in `docs/pages/bibliography.md`. 85 of 197 public functions have a closed source or a full derivation; the others are open gaps in `docs/missing-citations.txt`. `tools/bibliography.py --check` runs in the gate. No result changes.
- R and Python: the five basic functions (`slip_void_fraction`, `homogeneous_void_fraction`, `homogeneous_density`, `mcadams_viscosity`, `lockhart_martinelli_xtt`) accept uncertain numbers like the other functions. Python has the stub overloads and R has the C entries. The other languages that use the C library already had them; the Fortran and Python pages said that they had none, and now they do not.
- Excel add-in: 10 more functions with `_U` at the end (`chen_enhancement_factor`, `chen_suppression_factor`, `nusselt_vertical_condensation_htc`, `shah_condensation_htc`, `critical_pressure_ratio_leung`, `critical_mass_flux_leung`, `critical_slip_ratio_fauske`, `critical_slip_ratio_moody`, `fitting_multiplier_homogeneous`, `fitting_multiplier_chisholm`) take a standard deviation for each input. The new test `excel/tests/coverage.test.ts` fails when a function with an uncertainty form in the C header has no `_U` function in `excel/`.
- C# and .NET: each function that can take an uncertainty has an overload with the same name that takes a `Measured(value, stdDev)` for each input and gives a `MeasuredResult` (value, standard deviation, gradient and warnings). A method with the ending `Propagate` takes spans and a correlation matrix. Plain calls do not change.
- Ada: the gate now runs `tools/check_ada_uncertain.py` and fails when an Ada uncertainty form is missing. `docs/ada.md` has an example of a plain call and one with an uncertainty.
- Ada: 47 more functions (24 and then 23) take `Measured` inputs (a value and a standard deviation) and give the value, standard deviation, gradient and note, with an optional correlation matrix. Plain calls do not change. The new check `tools/check_ada_uncertain.py` lists the functions that still have no Ada form. See `docs/ada.md`.
- Excel add-in: a gate test (`tests/xll_coverage.rs`) now fails when a function of the C header with an uncertainty form has no `_U` function, unless the test lists it with a reason. `docs/excel-xll.md` shows a plain call and a call with an uncertainty.
- Rust and C library: the five functions of the basic module (`slip_void_fraction`, `homogeneous_void_fraction`, `homogeneous_density`, `mcadams_viscosity`, `lockhart_martinelli_xtt`) accept numbers with an uncertainty: `_u` and `_propagate` in Rust, and `_propagate`, `_propagate_f32`, `_u` and `_f32_u` in C. Plain calls do not change. See `docs/c-api.md`.
- Python: a source package (not on PyPI yet) installs with `pip` on any platform that has Rust, and the workflow builds wheels for free-threaded Python 3.14t. See `docs/python-notes.md`.
- Excel add-in: 50 functions with `_U` at the end take a standard deviation for each input and give a row of value, standard deviation and note. Existing formulas do not change.
- C library: the release has archives for Windows on ARM64 and for `x86-64-v3` and `x86-64-v4` (Linux and Windows); the normal archive stays baseline. See `docs/c-api.md`.
- COBOL: `cobol/README.md` is a user page that lists every function. The COBOL tests replay the 13 boiling, condensation and critical-flow functions (`thom_void_fraction`, `thom_boiling_superheat`, `cooper_pool_boiling_htc`, `chen_enhancement_factor`, `chen_suppression_factor`, `shah_condensation_htc`, `nusselt_vertical_condensation_htc`, `critical_slip_ratio_moody`, `critical_slip_ratio_fauske`, `critical_pressure_ratio_leung`, `critical_mass_flux_leung`, `fitting_multiplier_homogeneous`, `fitting_multiplier_chisholm`) against the reference data, and the gate runs them.
- COBOL: the copybooks `RMTWOPHU` and `RMTWOPHP` add `-U` calls (`PERFORM RM-U-CALL`) for 55 functions over the C `_propagate` exports, with result gradients and note text. Plain calls do not change. See `cobol/README.md`.
- COBOL: the new test `tests/cobol_coverage.rs` fails when a function with an uncertainty form in the C header has no `-U` entry in `cobol/`. It also fails when one form is removed from a copy of the listing, and the gate runs it.
- Fortran: the module `ricemath_fluid_twophase_measured` adds measured forms of the same function names (`rm_measured`, `rm_measured_phases`, `rm_measured_result`, `rm_note_text`) for 55 functions over the C `_propagate` exports. Plain calls do not change. New section "Numbers with an uncertainty" in `fortran/README.md`.

- MATLAB and Octave: every function that has a C `_propagate` form accepts numbers and scalar structs with `value` and `std_dev` in the same call and returns a struct with `value`, `std_dev`, `gradient` and `unavailable`. Plain calls do not change. The inputs are independent; use `gradient` for correlated inputs.
- JavaScript and TypeScript: every function accepts numbers and `{ value, stdDev }` records in the same call and returns `value`, `stdDev` and `gradient`. Plain calls do not change. The inputs are independent; a RiceMath `Uncertain` object is refused. New section "Uncertain inputs" in `docs/wasm.md` and `wasm/js/README.md`; new module exports `rm_fluidtwophase_wasm_propagate` and `_propagate_f32`.
- Java: 55 functions have a same-name method with one `Measured` for each input and a method ending in `Propagate` with arrays and a correlation matrix. Plain methods do not change.
- Java: new side-by-side plain and measured example in `java/README.md`; plain calls do not change.
- Perl: every function that has a C `_propagate` form accepts numbers and `{ value => ..., std_dev => ... }` records in the same call and returns `value`, `std_dev` and `gradient`. Plain calls do not change. New section "Uncertain inputs" in `docs/perl.md`.
- C library: `rm_fluidtwophase_<name>_propagate` and `_propagate_f32` for 55 functions, the header `ricemath_fluid_twophase_uncertain.h` and `rm_fluidtwophase_note_text`.
- C library: the release archive holds `ricemath_fluid_twophase_uncertain.h` next to the plain header. New section "Numbers with an uncertainty" in `docs/c-api.md` with a C example.

- Rust crate: the functions of `critical_fittings`, `flow`, `friedel`, `void_drift` and `void_slip` have forms with the endings `_u` and `_propagate` that take numbers with a standard deviation. The plain functions do not change.
- NuGet package `RiceMath.FluidTwophase` with the C library for linux-x64, linux-arm64, osx-x64, osx-arm64 and win-x64 (win-arm64 is not built). The workflow `nuget.yml` builds and tests the package and uploads the artifact `nuget-package`. The package is not on nuget.org. The repository ricemath/ricemath-publish uploads it, and this repository stores no key.
- No change to any function or result. New test `tests/plain_api_unchanged.rs` pins the public signatures, the C header functions and the result bits of the plain scalar functions. New page `docs/uncertainty-scope.md` lists the functions, limits and seams for uncertain numbers. New timing of plain calls in `docs/benchmarks.md`.

## 0.1.2 (2026-12-14)

- Optional `simd` feature: AVX2 batch kernels on supported x86-64 CPUs with std. ARM64 uses NEON, with or without std. Results keep the scalar bits. Other builds use scalar kernels.
- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example. They are in `docs/pages/` too.
- Rust crate: new batch functions `homogeneous_density_batch`, `homogeneous_void_fraction_batch`, `mcadams_viscosity_batch` and `slip_void_fraction_batch`. Each one computes its function for many inputs in one call. Each result has the same bits as the function for one input, or its error.
- Rust crate: if a slice has the wrong length, a batch call gives `BatchError` and writes nothing. `batch_kernel` gives the name of the code that the batch functions use.
- Python package `pyrmathfluidtwophase` 0.1.2: no change to its functions or their results.

## 0.1.1 (2026-12-12)

- Rust crate `ricemath-fluid-twophase` on crates.io, version 0.1.1.
- Python package `pyrmathfluidtwophase` on PyPI (released 2026-12-13, version 0.1.1). It has f64 and f32 calls and a checked example in `docs/python.md`.
- JavaScript and TypeScript package `@ricemath/fluid-twophase` on npm (released 2026-12-10, version 0.1.1). It is a WebAssembly module with f64 and f32 members, error details and a checked Node example in `docs/wasm.md`.
- C library in `capi/`: a static and a shared library, a static library without the standard library, a header file `capi/include/ricemath_fluidtwophase.h`, every function in f64 and f32, and optional error details that the caller owns. Build it from a checkout, as `docs/c-api.md` shows.
- Perl, MATLAB and Octave, and Excel bindings in this repository. Build them from a checkout, as `docs/perl.md`, `docs/matlab.md` and `docs/excel.md` show.
- Go: build from a checkout, as `docs/go.md` shows. `go get` does not work yet.
- More functions than in 0.1.0: the correlations of Fauske, Huq and Loth, Baroczy, Gregory and Scott, Nicklin, Wilkes and Davidson, Dix, Rouhani and Axelsson II, the Chisholm B method, Gronnerud, and the acceleration pressure change.

## 0.1.0 (2026-12-08)

- First release of the Rust crate `ricemath-fluid-twophase`, for `f32` and `f64`.
- Homogeneous model: `homogeneous_void_fraction`, `homogeneous_density`, `mcadams_viscosity`, `lockhart_martinelli_xtt`, `slip_void_fraction`.
- Void fraction: `zivi_void_fraction`, `chisholm_void_fraction`, `smith_void_fraction`, `armand_void_fraction`, `lockhart_martinelli_void_fraction`, `drift_flux_void_fraction`, `rouhani_axelsson_void_fraction`.
- Friction: `martinelli_parameter`, `chisholm_liquid_multiplier`, `chisholm_gas_multiplier`, `lockhart_martinelli_gradient`, `friedel_multiplier`, `two_phase_froude_number`, `two_phase_weber_number`, `friction_gradient`, `muller_steinhagen_heck_gradient`.
- Separated flow: `void_weighted_density`, `momentum_density`, `hydrostatic_gradient`, `gas_velocity`, `liquid_velocity`.
- Flow quantities: `superficial_gas_velocity`, `superficial_liquid_velocity`, `equilibrium_quality`, `slip_quality`, `slip_ratio`.
- The `Float` trait for `f32` and `f64`, the `Error` type with checks of the inputs, and the `Phases` type for the densities and viscosities of the two phases.
- All functions and the correlation constants are available at the crate root.
- A validation report, `docs/validation-report.json`, that replays every function in both precisions.

## Unreleased

- The compiled packages (wheel, npm package, C archive) carry NOTICE with the licence texts of the crates they contain. libm is listed as MIT only.
