# Excel XLL

## Which route

The Office.js add-in, where available, serves Excel on the web, Mac and Windows. The XLL runs in Windows desktop Excel, needs no web server and avoids the web bridge overhead on large sheets; speed has not been benchmarked here. Both routes use the same names, `FLUIDTWOPHASE.<ID>`: **load only one** to avoid conflicting function registrations.

## Version

`=FLUIDTWOPHASE.VERSION()` takes no arguments and returns the C library version
as text, from `rm_fluidtwophase_version`.

## Functions

The numeric UDFs below use double precision. Arguments appear in call order. The C function column names the export behind each UDF; its extra `out` and `detail` arguments belong to the C API, not to the worksheet call. See [C API](c-api.md).

Use one consistent unit system per call; the table gives SI units. `phases`, `phases_in` and `phases_out` are four numeric cells in row-major order: `rho_liquid` (kg/m³), `rho_gas` (kg/m³), `mu_liquid` (Pa s), `mu_gas` (Pa s). Use a 1×4 row, 4×1 column or 2×2 range. Each property must be finite and positive, with `rho_gas < rho_liquid` and `mu_gas <= mu_liquid`. The inlet and outlet ranges are separate for acceleration pressure changes.

`x` is gas mass quality, `alpha` gas volume fraction, and `slip` gas/liquid velocity ratio. Quality and void fraction are in [0, 1]; a slip ratio is positive. Correlation validity ranges are not checked; outside the published ranges, results are extrapolations. No comparison with measurements is claimed.

| Excel name | Arguments with SI units | Result | C function |
|---|---|---|---|
| `FLUIDTWOPHASE.VERSION` | none | version text | `rm_fluidtwophase_version` |
| `FLUIDTWOPHASE.THOM_VOID_FRACTION` | x (unitless); gamma (unitless) | unitless | `rm_fluidtwophase_thom_void_fraction` |
| `FLUIDTWOPHASE.THOM_BOILING_SUPERHEAT` | heat_flux (W/m^2); pressure (Pa) | K | `rm_fluidtwophase_thom_boiling_superheat` |
| `FLUIDTWOPHASE.COOPER_POOL_BOILING_HTC` | p_r (unitless); roughness_um (micrometre); molar_mass (g/mol); heat_flux (W/m^2) | W/(m^2 K) | `rm_fluidtwophase_cooper_pool_boiling_htc` |
| `FLUIDTWOPHASE.CHEN_ENHANCEMENT_FACTOR` | x_tt (unitless) | unitless | `rm_fluidtwophase_chen_enhancement_factor` |
| `FLUIDTWOPHASE.CHEN_SUPPRESSION_FACTOR` | re_tp (unitless) | unitless | `rm_fluidtwophase_chen_suppression_factor` |
| `FLUIDTWOPHASE.NUSSELT_VERTICAL_CONDENSATION_HTC` | rho_liquid (kg/m^3); rho_gas (kg/m^3); mu_liquid (Pa s); k_liquid (W/(m K)); h_fg (J/kg); g (m/s^2); length (m); delta_t (K) | W/(m^2 K) | `rm_fluidtwophase_nusselt_vertical_condensation_htc` |
| `FLUIDTWOPHASE.SHAH_CONDENSATION_HTC` | h_liquid (W/(m^2 K)); x (unitless); p_r (unitless) | W/(m^2 K) | `rm_fluidtwophase_shah_condensation_htc` |
| `FLUIDTWOPHASE.CRITICAL_PRESSURE_RATIO_LEUNG` | w (unitless) | unitless | `rm_fluidtwophase_critical_pressure_ratio_leung` |
| `FLUIDTWOPHASE.CRITICAL_MASS_FLUX_LEUNG` | w (unitless); p0 (Pa); rho0 (kg/m^3) | kg/(m^2 s) | `rm_fluidtwophase_critical_mass_flux_leung` |
| `FLUIDTWOPHASE.CRITICAL_SLIP_RATIO_FAUSKE` | rho_liquid (kg/m^3); rho_gas (kg/m^3) | unitless | `rm_fluidtwophase_critical_slip_ratio_fauske` |
| `FLUIDTWOPHASE.CRITICAL_SLIP_RATIO_MOODY` | rho_liquid (kg/m^3); rho_gas (kg/m^3) | unitless | `rm_fluidtwophase_critical_slip_ratio_moody` |
| `FLUIDTWOPHASE.FITTING_MULTIPLIER_HOMOGENEOUS` | x (unitless); rho_liquid (kg/m^3); rho_gas (kg/m^3) | unitless | `rm_fluidtwophase_fitting_multiplier_homogeneous` |
| `FLUIDTWOPHASE.FITTING_MULTIPLIER_CHISHOLM` | x (unitless); rho_liquid (kg/m^3); rho_gas (kg/m^3); b (unitless) | unitless | `rm_fluidtwophase_fitting_multiplier_chisholm` |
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
| `FLUIDTWOPHASE.HOMOGENEOUS_VOID_FRACTION_U` | values (the 5 plain inputs, phases as four numbers); std_devs; corr (optional) | value, std_dev, note | `rm_fluidtwophase_homogeneous_void_fraction_propagate` |
| `FLUIDTWOPHASE.HOMOGENEOUS_DENSITY_U` | values (the 5 plain inputs, phases as four numbers); std_devs; corr (optional) | value, std_dev, note | `rm_fluidtwophase_homogeneous_density_propagate` |
| `FLUIDTWOPHASE.MCADAMS_VISCOSITY_U` | values (the 5 plain inputs, phases as four numbers); std_devs; corr (optional) | value, std_dev, note | `rm_fluidtwophase_mcadams_viscosity_propagate` |
| `FLUIDTWOPHASE.LOCKHART_MARTINELLI_XTT_U` | values (the 5 plain inputs, phases as four numbers); std_devs; corr (optional) | value, std_dev, note | `rm_fluidtwophase_lockhart_martinelli_xtt_propagate` |
| `FLUIDTWOPHASE.SLIP_VOID_FRACTION_U` | values (the 6 plain inputs, phases as four numbers); std_devs; corr (optional) | value, std_dev, note | `rm_fluidtwophase_slip_void_fraction_propagate` |
| `FLUIDTWOPHASE.ZIVI_VOID_FRACTION_U` | values (the 5 plain inputs, phases as four numbers); std_devs; corr (optional) | value, std_dev, note | `rm_fluidtwophase_zivi_void_fraction_propagate` |
| `FLUIDTWOPHASE.CHISHOLM_VOID_FRACTION_U` | values (the 5 plain inputs, phases as four numbers); std_devs; corr (optional) | value, std_dev, note | `rm_fluidtwophase_chisholm_void_fraction_propagate` |
| `FLUIDTWOPHASE.SMITH_VOID_FRACTION_U` | values (the 5 plain inputs, phases as four numbers); std_devs; corr (optional) | value, std_dev, note | `rm_fluidtwophase_smith_void_fraction_propagate` |
| `FLUIDTWOPHASE.ARMAND_VOID_FRACTION_U` | values (the 5 plain inputs, phases as four numbers); std_devs; corr (optional) | value, std_dev, note | `rm_fluidtwophase_armand_void_fraction_propagate` |
| `FLUIDTWOPHASE.LOCKHART_MARTINELLI_VOID_FRACTION_U` | values (the 5 plain inputs, phases as four numbers); std_devs; corr (optional) | value, std_dev, note | `rm_fluidtwophase_lockhart_martinelli_void_fraction_propagate` |
| `FLUIDTWOPHASE.MARTINELLI_PARAMETER_U` | values (the 2 plain inputs, phases as four numbers); std_devs; corr (optional) | value, std_dev, note | `rm_fluidtwophase_martinelli_parameter_propagate` |
| `FLUIDTWOPHASE.CHISHOLM_LIQUID_MULTIPLIER_U` | values (the 2 plain inputs, phases as four numbers); std_devs; corr (optional) | value, std_dev, note | `rm_fluidtwophase_chisholm_liquid_multiplier_propagate` |
| `FLUIDTWOPHASE.CHISHOLM_GAS_MULTIPLIER_U` | values (the 2 plain inputs, phases as four numbers); std_devs; corr (optional) | value, std_dev, note | `rm_fluidtwophase_chisholm_gas_multiplier_propagate` |
| `FLUIDTWOPHASE.LOCKHART_MARTINELLI_GRADIENT_U` | values (the 3 plain inputs, phases as four numbers); std_devs; corr (optional) | value, std_dev, note | `rm_fluidtwophase_lockhart_martinelli_gradient_propagate` |
| `FLUIDTWOPHASE.EQUILIBRIUM_QUALITY_U` | values (the 3 plain inputs, phases as four numbers); std_devs; corr (optional) | value, std_dev, note | `rm_fluidtwophase_equilibrium_quality_propagate` |
| `FLUIDTWOPHASE.TWO_PHASE_FROUDE_NUMBER_U` | values (the 4 plain inputs, phases as four numbers); std_devs; corr (optional) | value, std_dev, note | `rm_fluidtwophase_two_phase_froude_number_propagate` |
| `FLUIDTWOPHASE.TWO_PHASE_WEBER_NUMBER_U` | values (the 4 plain inputs, phases as four numbers); std_devs; corr (optional) | value, std_dev, note | `rm_fluidtwophase_two_phase_weber_number_propagate` |
| `FLUIDTWOPHASE.FRICTION_GRADIENT_U` | values (the 4 plain inputs, phases as four numbers); std_devs; corr (optional) | value, std_dev, note | `rm_fluidtwophase_friction_gradient_propagate` |
| `FLUIDTWOPHASE.MULLER_STEINHAGEN_HECK_GRADIENT_U` | values (the 3 plain inputs, phases as four numbers); std_devs; corr (optional) | value, std_dev, note | `rm_fluidtwophase_muller_steinhagen_heck_gradient_propagate` |
| `FLUIDTWOPHASE.SUPERFICIAL_GAS_VELOCITY_U` | values (the 6 plain inputs, phases as four numbers); std_devs; corr (optional) | value, std_dev, note | `rm_fluidtwophase_superficial_gas_velocity_propagate` |
| `FLUIDTWOPHASE.SUPERFICIAL_LIQUID_VELOCITY_U` | values (the 6 plain inputs, phases as four numbers); std_devs; corr (optional) | value, std_dev, note | `rm_fluidtwophase_superficial_liquid_velocity_propagate` |
| `FLUIDTWOPHASE.SLIP_QUALITY_U` | values (the 6 plain inputs, phases as four numbers); std_devs; corr (optional) | value, std_dev, note | `rm_fluidtwophase_slip_quality_propagate` |
| `FLUIDTWOPHASE.SLIP_RATIO_U` | values (the 6 plain inputs, phases as four numbers); std_devs; corr (optional) | value, std_dev, note | `rm_fluidtwophase_slip_ratio_propagate` |
| `FLUIDTWOPHASE.FRIEDEL_MULTIPLIER_U` | values (the 11 plain inputs, phases as four numbers); std_devs; corr (optional) | value, std_dev, note | `rm_fluidtwophase_friedel_multiplier_propagate` |
| `FLUIDTWOPHASE.VOID_WEIGHTED_DENSITY_U` | values (the 5 plain inputs, phases as four numbers); std_devs; corr (optional) | value, std_dev, note | `rm_fluidtwophase_void_weighted_density_propagate` |
| `FLUIDTWOPHASE.MOMENTUM_DENSITY_U` | values (the 6 plain inputs, phases as four numbers); std_devs; corr (optional) | value, std_dev, note | `rm_fluidtwophase_momentum_density_propagate` |
| `FLUIDTWOPHASE.HYDROSTATIC_GRADIENT_U` | values (the 7 plain inputs, phases as four numbers); std_devs; corr (optional) | value, std_dev, note | `rm_fluidtwophase_hydrostatic_gradient_propagate` |
| `FLUIDTWOPHASE.GAS_VELOCITY_U` | values (the 7 plain inputs, phases as four numbers); std_devs; corr (optional) | value, std_dev, note | `rm_fluidtwophase_gas_velocity_propagate` |
| `FLUIDTWOPHASE.LIQUID_VELOCITY_U` | values (the 7 plain inputs, phases as four numbers); std_devs; corr (optional) | value, std_dev, note | `rm_fluidtwophase_liquid_velocity_propagate` |
| `FLUIDTWOPHASE.DRIFT_FLUX_VOID_FRACTION_U` | values (the 8 plain inputs, phases as four numbers); std_devs; corr (optional) | value, std_dev, note | `rm_fluidtwophase_drift_flux_void_fraction_propagate` |
| `FLUIDTWOPHASE.ROUHANI_AXELSSON_VOID_FRACTION_U` | values (the 8 plain inputs, phases as four numbers); std_devs; corr (optional) | value, std_dev, note | `rm_fluidtwophase_rouhani_axelsson_void_fraction_propagate` |
| `FLUIDTWOPHASE.CHISHOLM_B_COEFFICIENT_U` | values (the 2 plain inputs, phases as four numbers); std_devs; corr (optional) | value, std_dev, note | `rm_fluidtwophase_chisholm_b_coefficient_propagate` |
| `FLUIDTWOPHASE.CHISHOLM_B_MULTIPLIER_U` | values (the 4 plain inputs, phases as four numbers); std_devs; corr (optional) | value, std_dev, note | `rm_fluidtwophase_chisholm_b_multiplier_propagate` |
| `FLUIDTWOPHASE.CHISHOLM_B_GRADIENT_U` | values (the 4 plain inputs, phases as four numbers); std_devs; corr (optional) | value, std_dev, note | `rm_fluidtwophase_chisholm_b_gradient_propagate` |
| `FLUIDTWOPHASE.DRIFT_FLUX_QUALITY_U` | values (the 8 plain inputs, phases as four numbers); std_devs; corr (optional) | value, std_dev, note | `rm_fluidtwophase_drift_flux_quality_propagate` |
| `FLUIDTWOPHASE.TOTAL_SUPERFICIAL_VELOCITY_U` | values (the 6 plain inputs, phases as four numbers); std_devs; corr (optional) | value, std_dev, note | `rm_fluidtwophase_total_superficial_velocity_propagate` |
| `FLUIDTWOPHASE.THOM_VOID_FRACTION_U` | values (the 2 plain inputs, phases as four numbers); std_devs; corr (optional) | value, std_dev, note | `rm_fluidtwophase_thom_void_fraction_propagate` |
| `FLUIDTWOPHASE.THOM_BOILING_SUPERHEAT_U` | values (the 2 plain inputs, phases as four numbers); std_devs; corr (optional) | value, std_dev, note | `rm_fluidtwophase_thom_boiling_superheat_propagate` |
| `FLUIDTWOPHASE.COOPER_POOL_BOILING_HTC_U` | values (the 4 plain inputs, phases as four numbers); std_devs; corr (optional) | value, std_dev, note | `rm_fluidtwophase_cooper_pool_boiling_htc_propagate` |
| `FLUIDTWOPHASE.CHEN_ENHANCEMENT_FACTOR_U` | values (the 1 plain inputs, phases as four numbers); std_devs; corr (optional) | value, std_dev, note | `rm_fluidtwophase_chen_enhancement_factor_propagate` |
| `FLUIDTWOPHASE.CHEN_SUPPRESSION_FACTOR_U` | values (the 1 plain inputs, phases as four numbers); std_devs; corr (optional) | value, std_dev, note | `rm_fluidtwophase_chen_suppression_factor_propagate` |
| `FLUIDTWOPHASE.NUSSELT_VERTICAL_CONDENSATION_HTC_U` | values (the 8 plain inputs, phases as four numbers); std_devs; corr (optional) | value, std_dev, note | `rm_fluidtwophase_nusselt_vertical_condensation_htc_propagate` |
| `FLUIDTWOPHASE.SHAH_CONDENSATION_HTC_U` | values (the 3 plain inputs, phases as four numbers); std_devs; corr (optional) | value, std_dev, note | `rm_fluidtwophase_shah_condensation_htc_propagate` |
| `FLUIDTWOPHASE.CRITICAL_PRESSURE_RATIO_LEUNG_U` | values (the 1 plain inputs, phases as four numbers); std_devs; corr (optional) | value, std_dev, note | `rm_fluidtwophase_critical_pressure_ratio_leung_propagate` |
| `FLUIDTWOPHASE.CRITICAL_MASS_FLUX_LEUNG_U` | values (the 3 plain inputs, phases as four numbers); std_devs; corr (optional) | value, std_dev, note | `rm_fluidtwophase_critical_mass_flux_leung_propagate` |
| `FLUIDTWOPHASE.CRITICAL_SLIP_RATIO_FAUSKE_U` | values (the 2 plain inputs, phases as four numbers); std_devs; corr (optional) | value, std_dev, note | `rm_fluidtwophase_critical_slip_ratio_fauske_propagate` |
| `FLUIDTWOPHASE.CRITICAL_SLIP_RATIO_MOODY_U` | values (the 2 plain inputs, phases as four numbers); std_devs; corr (optional) | value, std_dev, note | `rm_fluidtwophase_critical_slip_ratio_moody_propagate` |
| `FLUIDTWOPHASE.FITTING_MULTIPLIER_HOMOGENEOUS_U` | values (the 3 plain inputs, phases as four numbers); std_devs; corr (optional) | value, std_dev, note | `rm_fluidtwophase_fitting_multiplier_homogeneous_propagate` |
| `FLUIDTWOPHASE.FITTING_MULTIPLIER_CHISHOLM_U` | values (the 4 plain inputs, phases as four numbers); std_devs; corr (optional) | value, std_dev, note | `rm_fluidtwophase_fitting_multiplier_chisholm_propagate` |
| `FLUIDTWOPHASE.GRONNERUD_MULTIPLIER_U` | values (the 8 plain inputs, phases as four numbers); std_devs; corr (optional) | value, std_dev, note | `rm_fluidtwophase_gronnerud_multiplier_propagate` |
| `FLUIDTWOPHASE.GRONNERUD_GRADIENT_U` | values (the 9 plain inputs, phases as four numbers); std_devs; corr (optional) | value, std_dev, note | `rm_fluidtwophase_gronnerud_gradient_propagate` |
| `FLUIDTWOPHASE.ACCELERATION_PRESSURE_CHANGE_U` | values (the 13 plain inputs, phases as four numbers); std_devs; corr (optional) | value, std_dev, note | `rm_fluidtwophase_acceleration_pressure_change_propagate` |
| `FLUIDTWOPHASE.HOMOGENEOUS_ACCELERATION_PRESSURE_CHANGE_U` | values (the 11 plain inputs, phases as four numbers); std_devs; corr (optional) | value, std_dev, note | `rm_fluidtwophase_homogeneous_acceleration_pressure_change_propagate` |
| `FLUIDTWOPHASE.GREGORY_SCOTT_VOID_FRACTION_U` | values (the 5 plain inputs, phases as four numbers); std_devs; corr (optional) | value, std_dev, note | `rm_fluidtwophase_gregory_scott_void_fraction_propagate` |
| `FLUIDTWOPHASE.NICKLIN_WILKES_DAVIDSON_VOID_FRACTION_U` | values (the 8 plain inputs, phases as four numbers); std_devs; corr (optional) | value, std_dev, note | `rm_fluidtwophase_nicklin_wilkes_davidson_void_fraction_propagate` |
| `FLUIDTWOPHASE.DIX_VOID_FRACTION_U` | values (the 8 plain inputs, phases as four numbers); std_devs; corr (optional) | value, std_dev, note | `rm_fluidtwophase_dix_void_fraction_propagate` |
| `FLUIDTWOPHASE.ROUHANI_AXELSSON_2_VOID_FRACTION_U` | values (the 9 plain inputs, phases as four numbers); std_devs; corr (optional) | value, std_dev, note | `rm_fluidtwophase_rouhani_axelsson_2_void_fraction_propagate` |
| `FLUIDTWOPHASE.FAUSKE_VOID_FRACTION_U` | values (the 5 plain inputs, phases as four numbers); std_devs; corr (optional) | value, std_dev, note | `rm_fluidtwophase_fauske_void_fraction_propagate` |
| `FLUIDTWOPHASE.HUQ_LOTH_VOID_FRACTION_U` | values (the 5 plain inputs, phases as four numbers); std_devs; corr (optional) | value, std_dev, note | `rm_fluidtwophase_huq_loth_void_fraction_propagate` |
| `FLUIDTWOPHASE.BAROCZY_VOID_FRACTION_U` | values (the 5 plain inputs, phases as four numbers); std_devs; corr (optional) | value, std_dev, note | `rm_fluidtwophase_baroczy_void_fraction_propagate` |

The unitless C constants (prefix `RM_FLUIDTWOPHASE_`, not separate UDFs) are `CHISHOLM_C_TT = 20`, `CHISHOLM_C_VT = 12`, `CHISHOLM_C_TV = 10`, `CHISHOLM_C_VV = 5` and `SMITH_K = 0.4`. For Chisholm, the first suffix describes liquid, the second gas: T is turbulent, V viscous (laminar). Pass the desired C number to multiplier/gradient UDFs.

## Uncertain forms (_U)

Each `FLUIDTWOPHASE.<NAME>_U(values, std_devs, corr)` calls the `_propagate` form of the C library. `values` holds the
plain inputs in the order of the plain call (a phases argument as four numbers: rho_liquid, rho_gas, mu_liquid, mu_gas).
`std_devs` has one number for each value. `corr` is an optional N by N matrix; leave it out for independent inputs.
The result is a row of three numbers: value (the bits of the plain result), std_dev and note. A seam jump (status
unavailable) gives `#N/A`. `python3 -I tools/xll_inventory.py` lists the functions that have no `_U` form yet.

Every `_U` function in the table above (all functions with a `_U` name) is called the same way. Example with `homogeneous_void_fraction`: set A1:E1 to `0.4`, `900`, `5`, `0.001`, `0.00001` and A2:E2 to `0.02`, `9`, `0.05`, `0.00001`, `0.0000001`.

```text
Plain call:        =FLUIDTWOPHASE.HOMOGENEOUS_VOID_FRACTION(0.4,B1:E1)
With uncertainty:  =FLUIDTWOPHASE.HOMOGENEOUS_VOID_FRACTION_U(A1:E1,A2:E2)
With correlation:  =FLUIDTWOPHASE.HOMOGENEOUS_VOID_FRACTION_U(A1:E1,A2:E2,G1:K5)
```

The second formula gives three cells (value, std_dev, note); enter it as an array formula.

## Errors

`#NUM!` means an invalid numeric input or no finite result (including overflow): for example, a negative quality or an invalid phase property. `#VALUE!` means a range could not be coerced, has the wrong size or contains nonnumeric cells; it also represents other boundary/internal errors. The Excel error enum numbers are `xlerrNum = 36` and `xlerrValue = 15`. They are different from the C status kinds: `OK = 0`, `INVALID_INPUT = 1`, `NO_VALUE = 2`, `NULL_POINTER = 3`, `PANIC = 4`, `UNKNOWN_ERROR = 5` (prefix `RM_FLUIDTWOPHASE_`). The XLL maps kinds
1 and 2 to `#NUM!`, other nonzero kinds to `#VALUE!`.

## Install and unblock

The XLL supports **64-bit Excel for Windows only**. It is not signed. The add-in is never code-signed; builds contain no signing step or certificate placeholder. The library and these original interface declarations use the repository licence, MIT OR Apache-2.0.

1. Copy `ricemath_fluidtwophase.xll` to a trusted local folder whose contents you control. Use only an add-in whose origin you trust.
2. For a downloaded file, right-click the XLL in Windows Explorer, choose **Properties**, tick **Unblock** if shown, and choose **Apply**, then **OK**. Do this before adding the file to Excel.
3. In 64-bit Excel for Windows, choose **File > Options > Add-ins**. At the bottom, select **Excel Add-ins**, choose **Go**, then **Browse**. Select the XLL, enable its checkbox and confirm.
4. Load only this route or the Office.js route. Call the functions from a cell using the `FLUIDTWOPHASE.` prefix.

The add-in is **never signed**. Windows SmartScreen or Excel may warn about an unsigned add-in or block it under an organization policy. Unblock does not override that policy; you must follow the organization's installation process. There is no certificate to install and no signing step in the build.

## The declarations

[The ABI header](../excel-xll/src/xll_abi.h) contains the project's own interface text for the public Excel C API reference, rather than copied Microsoft SDK text. No Microsoft SDK file is in the tree or fetched by the build. The original declarations are covered by this repository's MIT OR Apache-2.0 licence; they do not incorporate or relicense an SDK. No additional reference text was read for this guide and no external citation locator is claimed.

The declarations cover only the required 64-bit ABI. Compile-time size checks pin UTF-16 `XCHAR` to 2 bytes, `XLOPER12` to 32 bytes and its type field to offset
24, after the 24-byte union. These checks catch layout drift; they do not make this a 32-bit interface. The harness emulates the required callbacks and checks registration names, type strings, argument labels, help text and lifecycle calls.

## Example

Set A1:D1 to `900`, `5`, `0.001`, `0.00001` for the four SI phase properties. The harness calls the exported UDFs corresponding to these worksheet formulas:

```text
=FLUIDTWOPHASE.HOMOGENEOUS_VOID_FRACTION(0.4,A1:D1)
=FLUIDTWOPHASE.ZIVI_VOID_FRACTION(0.4,A1:D1)
=FLUIDTWOPHASE.EQUILIBRIUM_QUALITY(1400,400,2600)
=FLUIDTWOPHASE.HOMOGENEOUS_VOID_FRACTION(-1,A1:D1)
```

These cover `basic`, `void_slip` and `flow`. The fourth call has invalid quality. Numeric output uses 12 significant digits (`%.12g`); Excel's displayed digits depend on cell formatting. The following block is checked against the exports.

<!-- expected output of the XLL harness example -->
```text
homogeneous_void_fraction: 0.99173553719
zivi_void_fraction: 0.955062584889
equilibrium_quality: 0.454545454545
invalid x: #NUM!
```

## Boiling, condensation, critical flow and fittings

- `FLUIDTWOPHASE.THOM_VOID_FRACTION(x, gamma)`
- `FLUIDTWOPHASE.THOM_BOILING_SUPERHEAT(heat_flux, pressure)`
- `FLUIDTWOPHASE.COOPER_POOL_BOILING_HTC(p_r, roughness_um, molar_mass, heat_flux)`
- `FLUIDTWOPHASE.CHEN_ENHANCEMENT_FACTOR(x_tt)`
- `FLUIDTWOPHASE.CHEN_SUPPRESSION_FACTOR(re_tp)`
- `FLUIDTWOPHASE.NUSSELT_VERTICAL_CONDENSATION_HTC(rho_liquid, rho_gas, mu_liquid, k_liquid, h_fg, g, length, delta_t)`
- `FLUIDTWOPHASE.SHAH_CONDENSATION_HTC(h_liquid, x, p_r)`
- `FLUIDTWOPHASE.CRITICAL_PRESSURE_RATIO_LEUNG(w)`
- `FLUIDTWOPHASE.CRITICAL_MASS_FLUX_LEUNG(w, p0, rho0)`
- `FLUIDTWOPHASE.CRITICAL_SLIP_RATIO_FAUSKE(rho_liquid, rho_gas)`
- `FLUIDTWOPHASE.CRITICAL_SLIP_RATIO_MOODY(rho_liquid, rho_gas)`
- `FLUIDTWOPHASE.FITTING_MULTIPLIER_HOMOGENEOUS(x, rho_liquid, rho_gas)`
- `FLUIDTWOPHASE.FITTING_MULTIPLIER_CHISHOLM(x, rho_liquid, rho_gas, b)`

Scalar arguments use SI units and the Rust domains. All functions return f64 values;
invalid inputs or missing values return #NUM!. Each function is registered and fixture-replayed.

## Technical notes

`cargo test --test xll_coverage` (part of `tools/gate.sh`) fails when a function with an uncertainty form in the C header has no `_U` form here.

### Build

Run from the repository root with cargo, python3, mingw-w64 (`x86_64-w64-mingw32-gcc`), the Rust `x86_64-pc-windows-gnu` target and wine installed. clang-tidy and cppcheck enable the optional C lint steps. The gate uses offline, locked Rust builds and two build jobs:

```sh
nice -n 10 tools/gate.sh
```

The gate builds the C static library and links the add-in to `target/xll/ricemath_fluidtwophase.xll` and the harness to `target/xll/harness.exe`. The exact cross-build commands are in [tools/gate.sh](../tools/gate.sh), steps “XLL: capi static library (windows-gnu)” and “XLL: cross build with -Werror”. A missing prerequisite produces a skipped step, which does not prove Windows behavior. A complete gate run ends with `GATE GREEN`.

The wine harness does not test Excel's user interface or the installation steps.

### Lint and tests

The gcc flags are `-std=c11 -O2 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer`, with include paths `capi/include` and `excel-xll/src`. The gate also runs clang-tidy with `excel-xll/.clang-tidy` and cppcheck with `--platform=win64 --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c11`. Exceptions use only `// NOLINT(<check>): <reason>` or `// cppcheck-suppress <id> ; <reason>` and must fit the fixed lint baseline.

The gate compiles `excel-xll/tests/harness.c`, including the documentation test in `excel-xll/tests/docs.h`, into `target/xll/harness.exe`. Its checks include registration of every UDF, C/native bit equality, fixture replay, invalid inputs, phase range shapes and coercion failures. The documentation test requires exactly one table row for every registered Excel id and compares the example in the Example section line by line; it reports the first differing example line. Run from the repository root so the relative documentation path resolves:

```sh
cargo run --offline --locked -j 2 --quiet -p ricemath-fluid-twophase-wasm --example fixture_results > target/xll/fixture_results.tsv
WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" wine target/xll/harness.exe target/xll/ricemath_fluidtwophase.xll target/xll/fixture_results.tsv tests/fixtures
```

The private wine prefix is `target/xll/wine`. The DLL overrides disable `mscoree` and `mshtml` so the harness needs neither .NET nor an HTML engine. The harness supplies the Excel callbacks; Excel itself is not needed for this test. Removing the guide, changing an example line or removing a function table row makes the check fail. No fixtures are generated or changed by this test.
