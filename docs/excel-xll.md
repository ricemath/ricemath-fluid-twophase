# Excel XLL

## Status

The XLL supports **64-bit Excel for Windows only**. It is not signed and is not
published. The add-in is never code-signed (owner decision D55); builds contain
no signing step or certificate placeholder. The library and these original
interface declarations use the repository licence, MIT OR Apache-2.0.

## Which route

The Office.js add-in, where available, serves Excel on the web, Mac and Windows.
The XLL runs in Windows desktop Excel, needs no web server and avoids the web
bridge overhead on large sheets; speed has not been benchmarked here.
Both routes use the same names, `FLUIDTWOPHASE.<ID>`: **load only one** to avoid
conflicting function registrations.

## Functions

All 47 UDFs below use double precision. Arguments appear in call order. The C
function column names the export behind each UDF; its extra `out` and `detail`
arguments belong to the C API, not to the worksheet call. See [C API](c-api.md).

Use one consistent unit system per call; the table gives SI units. `phases`,
`phases_in` and `phases_out` are four numeric cells in row-major order:
`rho_liquid` (kg/m³), `rho_gas` (kg/m³), `mu_liquid` (Pa s), `mu_gas` (Pa s).
Use a 1×4 row, 4×1 column or 2×2 range. Each property must be finite and positive,
with `rho_gas < rho_liquid` and `mu_gas <= mu_liquid`. The inlet and outlet
ranges are separate for acceleration pressure changes.

`x` is gas mass quality, `alpha` gas volume fraction, and `slip` gas/liquid
velocity ratio. Quality and void fraction are in [0, 1]; a slip ratio is positive.
Correlation validity ranges are not checked; outside the published ranges,
results are extrapolations. No comparison with measurements is claimed.

| Excel name | Arguments with SI units | Result | C function |
|---|---|---|---|
| `FLUIDTWOPHASE.HOMOGENEOUS_VOID_FRACTION` | x (unitless); phases (kg/m^3, kg/m^3, Pa s, Pa s) | unitless | `rm_fluidtwophase_homogeneous_void_fraction` |
| `FLUIDTWOPHASE.HOMOGENEOUS_DENSITY` | x (unitless); phases (kg/m^3, kg/m^3, Pa s, Pa s) | kg/m^3 | `rm_fluidtwophase_homogeneous_density` |
| `FLUIDTWOPHASE.MCADAMS_VISCOSITY` | x (unitless); phases (kg/m^3, kg/m^3, Pa s, Pa s) | Pa s | `rm_fluidtwophase_mcadams_viscosity` |
| `FLUIDTWOPHASE.LOCKHART_MARTINELLI_XTT` | x (unitless); phases (kg/m^3, kg/m^3, Pa s, Pa s) | unitless | `rm_fluidtwophase_lockhart_martinelli_xtt` |
| `FLUIDTWOPHASE.SLIP_VOID_FRACTION` | x (unitless); phases (kg/m^3, kg/m^3, Pa s, Pa s); slip (unitless) | unitless | `rm_fluidtwophase_slip_void_fraction` |
| `FLUIDTWOPHASE.ZIVI_VOID_FRACTION` | x (unitless); phases (kg/m^3, kg/m^3, Pa s, Pa s) | unitless | `rm_fluidtwophase_zivi_void_fraction` |
| `FLUIDTWOPHASE.CHISHOLM_VOID_FRACTION` | x (unitless); phases (kg/m^3, kg/m^3, Pa s, Pa s) | unitless | `rm_fluidtwophase_chisholm_void_fraction` |
| `FLUIDTWOPHASE.SMITH_VOID_FRACTION` | x (unitless); phases (kg/m^3, kg/m^3, Pa s, Pa s) | unitless | `rm_fluidtwophase_smith_void_fraction` |
| `FLUIDTWOPHASE.ARMAND_VOID_FRACTION` | x (unitless); phases (kg/m^3, kg/m^3, Pa s, Pa s) | unitless | `rm_fluidtwophase_armand_void_fraction` |
| `FLUIDTWOPHASE.LOCKHART_MARTINELLI_VOID_FRACTION` | x (unitless); phases (kg/m^3, kg/m^3, Pa s, Pa s) | unitless | `rm_fluidtwophase_lockhart_martinelli_void_fraction` |
| `FLUIDTWOPHASE.MARTINELLI_PARAMETER` | dp_liquid (Pa/m); dp_gas (Pa/m) | unitless | `rm_fluidtwophase_martinelli_parameter` |
| `FLUIDTWOPHASE.CHISHOLM_LIQUID_MULTIPLIER` | martinelli (unitless); c (unitless) | unitless | `rm_fluidtwophase_chisholm_liquid_multiplier` |
| `FLUIDTWOPHASE.CHISHOLM_GAS_MULTIPLIER` | martinelli (unitless); c (unitless) | unitless | `rm_fluidtwophase_chisholm_gas_multiplier` |
| `FLUIDTWOPHASE.LOCKHART_MARTINELLI_GRADIENT` | dp_liquid (Pa/m); dp_gas (Pa/m); c (unitless) | Pa/m | `rm_fluidtwophase_lockhart_martinelli_gradient` |
| `FLUIDTWOPHASE.EQUILIBRIUM_QUALITY` | enthalpy (J/kg); h_liquid (J/kg); h_gas (J/kg) | unitless | `rm_fluidtwophase_equilibrium_quality` |
| `FLUIDTWOPHASE.TWO_PHASE_FROUDE_NUMBER` | mass_flux (kg/(m^2 s)); density (kg/m^3); diameter (m); g (m/s^2) | unitless | `rm_fluidtwophase_two_phase_froude_number` |
| `FLUIDTWOPHASE.TWO_PHASE_WEBER_NUMBER` | mass_flux (kg/(m^2 s)); density (kg/m^3); diameter (m); sigma (N/m) | unitless | `rm_fluidtwophase_two_phase_weber_number` |
| `FLUIDTWOPHASE.FRICTION_GRADIENT` | darcy_f (unitless); mass_flux (kg/(m^2 s)); diameter (m); density (kg/m^3) | Pa/m | `rm_fluidtwophase_friction_gradient` |
| `FLUIDTWOPHASE.MULLER_STEINHAGEN_HECK_GRADIENT` | x (unitless); dp_liquid_only (Pa/m); dp_gas_only (Pa/m) | Pa/m | `rm_fluidtwophase_muller_steinhagen_heck_gradient` |
| `FLUIDTWOPHASE.SUPERFICIAL_GAS_VELOCITY` | x (unitless); phases (kg/m^3, kg/m^3, Pa s, Pa s); mass_flux (kg/(m^2 s)) | m/s | `rm_fluidtwophase_superficial_gas_velocity` |
| `FLUIDTWOPHASE.SUPERFICIAL_LIQUID_VELOCITY` | x (unitless); phases (kg/m^3, kg/m^3, Pa s, Pa s); mass_flux (kg/(m^2 s)) | m/s | `rm_fluidtwophase_superficial_liquid_velocity` |
| `FLUIDTWOPHASE.SLIP_QUALITY` | alpha (unitless); phases (kg/m^3, kg/m^3, Pa s, Pa s); slip (unitless) | unitless | `rm_fluidtwophase_slip_quality` |
| `FLUIDTWOPHASE.SLIP_RATIO` | x (unitless); alpha (unitless); phases (kg/m^3, kg/m^3, Pa s, Pa s) | unitless | `rm_fluidtwophase_slip_ratio` |
| `FLUIDTWOPHASE.FRIEDEL_MULTIPLIER` | x (unitless); phases (kg/m^3, kg/m^3, Pa s, Pa s); sigma (N/m); mass_flux (kg/(m^2 s)); diameter (m); f_liquid_only (unitless); f_gas_only (unitless); g (m/s^2) | unitless | `rm_fluidtwophase_friedel_multiplier` |
| `FLUIDTWOPHASE.VOID_WEIGHTED_DENSITY` | alpha (unitless); phases (kg/m^3, kg/m^3, Pa s, Pa s) | kg/m^3 | `rm_fluidtwophase_void_weighted_density` |
| `FLUIDTWOPHASE.MOMENTUM_DENSITY` | x (unitless); alpha (unitless); phases (kg/m^3, kg/m^3, Pa s, Pa s) | kg/m^3 | `rm_fluidtwophase_momentum_density` |
| `FLUIDTWOPHASE.HYDROSTATIC_GRADIENT` | alpha (unitless); phases (kg/m^3, kg/m^3, Pa s, Pa s); g (m/s^2); sin_angle (unitless) | Pa/m | `rm_fluidtwophase_hydrostatic_gradient` |
| `FLUIDTWOPHASE.GAS_VELOCITY` | x (unitless); alpha (unitless); phases (kg/m^3, kg/m^3, Pa s, Pa s); mass_flux (kg/(m^2 s)) | m/s | `rm_fluidtwophase_gas_velocity` |
| `FLUIDTWOPHASE.LIQUID_VELOCITY` | x (unitless); alpha (unitless); phases (kg/m^3, kg/m^3, Pa s, Pa s); mass_flux (kg/(m^2 s)) | m/s | `rm_fluidtwophase_liquid_velocity` |
| `FLUIDTWOPHASE.DRIFT_FLUX_VOID_FRACTION` | x (unitless); phases (kg/m^3, kg/m^3, Pa s, Pa s); mass_flux (kg/(m^2 s)); c0 (unitless); drift_velocity (m/s) | unitless | `rm_fluidtwophase_drift_flux_void_fraction` |
| `FLUIDTWOPHASE.ROUHANI_AXELSSON_VOID_FRACTION` | x (unitless); phases (kg/m^3, kg/m^3, Pa s, Pa s); sigma (N/m); mass_flux (kg/(m^2 s)); g (m/s^2) | unitless | `rm_fluidtwophase_rouhani_axelsson_void_fraction` |
| `FLUIDTWOPHASE.CHISHOLM_B_COEFFICIENT` | gamma (unitless); mass_flux (kg/(m^2 s)) | unitless | `rm_fluidtwophase_chisholm_b_coefficient` |
| `FLUIDTWOPHASE.CHISHOLM_B_MULTIPLIER` | x (unitless); dp_liquid_only (Pa/m); dp_gas_only (Pa/m); mass_flux (kg/(m^2 s)) | unitless | `rm_fluidtwophase_chisholm_b_multiplier` |
| `FLUIDTWOPHASE.CHISHOLM_B_GRADIENT` | x (unitless); dp_liquid_only (Pa/m); dp_gas_only (Pa/m); mass_flux (kg/(m^2 s)) | Pa/m | `rm_fluidtwophase_chisholm_b_gradient` |
| `FLUIDTWOPHASE.DRIFT_FLUX_QUALITY` | alpha (unitless); phases (kg/m^3, kg/m^3, Pa s, Pa s); mass_flux (kg/(m^2 s)); c0 (unitless); drift_velocity (m/s) | unitless | `rm_fluidtwophase_drift_flux_quality` |
| `FLUIDTWOPHASE.TOTAL_SUPERFICIAL_VELOCITY` | x (unitless); phases (kg/m^3, kg/m^3, Pa s, Pa s); mass_flux (kg/(m^2 s)) | m/s | `rm_fluidtwophase_total_superficial_velocity` |
| `FLUIDTWOPHASE.FAUSKE_VOID_FRACTION` | x (unitless); phases (kg/m^3, kg/m^3, Pa s, Pa s) | unitless | `rm_fluidtwophase_fauske_void_fraction` |
| `FLUIDTWOPHASE.HUQ_LOTH_VOID_FRACTION` | x (unitless); phases (kg/m^3, kg/m^3, Pa s, Pa s) | unitless | `rm_fluidtwophase_huq_loth_void_fraction` |
| `FLUIDTWOPHASE.BAROCZY_VOID_FRACTION` | x (unitless); phases (kg/m^3, kg/m^3, Pa s, Pa s) | unitless | `rm_fluidtwophase_baroczy_void_fraction` |
| `FLUIDTWOPHASE.GRONNERUD_MULTIPLIER` | x (unitless); phases (kg/m^3, kg/m^3, Pa s, Pa s); mass_flux (kg/(m^2 s)); diameter (m); g (m/s^2) | unitless | `rm_fluidtwophase_gronnerud_multiplier` |
| `FLUIDTWOPHASE.GRONNERUD_GRADIENT` | x (unitless); phases (kg/m^3, kg/m^3, Pa s, Pa s); dp_liquid_only (Pa/m); mass_flux (kg/(m^2 s)); diameter (m); g (m/s^2) | Pa/m | `rm_fluidtwophase_gronnerud_gradient` |
| `FLUIDTWOPHASE.GREGORY_SCOTT_VOID_FRACTION` | x (unitless); phases (kg/m^3, kg/m^3, Pa s, Pa s) | unitless | `rm_fluidtwophase_gregory_scott_void_fraction` |
| `FLUIDTWOPHASE.NICKLIN_WILKES_DAVIDSON_VOID_FRACTION` | x (unitless); phases (kg/m^3, kg/m^3, Pa s, Pa s); mass_flux (kg/(m^2 s)); diameter (m); g (m/s^2) | unitless | `rm_fluidtwophase_nicklin_wilkes_davidson_void_fraction` |
| `FLUIDTWOPHASE.DIX_VOID_FRACTION` | x (unitless); phases (kg/m^3, kg/m^3, Pa s, Pa s); sigma (N/m); mass_flux (kg/(m^2 s)); g (m/s^2) | unitless | `rm_fluidtwophase_dix_void_fraction` |
| `FLUIDTWOPHASE.ROUHANI_AXELSSON_2_VOID_FRACTION` | x (unitless); phases (kg/m^3, kg/m^3, Pa s, Pa s); sigma (N/m); mass_flux (kg/(m^2 s)); diameter (m); g (m/s^2) | unitless | `rm_fluidtwophase_rouhani_axelsson_2_void_fraction` |
| `FLUIDTWOPHASE.ACCELERATION_PRESSURE_CHANGE` | mass_flux (kg/(m^2 s)); x_in (unitless); alpha_in (unitless); phases_in (kg/m^3, kg/m^3, Pa s, Pa s); x_out (unitless); alpha_out (unitless); phases_out (kg/m^3, kg/m^3, Pa s, Pa s) | Pa | `rm_fluidtwophase_acceleration_pressure_change` |
| `FLUIDTWOPHASE.HOMOGENEOUS_ACCELERATION_PRESSURE_CHANGE` | mass_flux (kg/(m^2 s)); x_in (unitless); phases_in (kg/m^3, kg/m^3, Pa s, Pa s); x_out (unitless); phases_out (kg/m^3, kg/m^3, Pa s, Pa s) | Pa | `rm_fluidtwophase_homogeneous_acceleration_pressure_change` |
