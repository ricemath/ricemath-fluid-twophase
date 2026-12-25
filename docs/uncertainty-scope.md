# Uncertain numbers: scope, limits and seams

This page lists every public function of the crate. It says which functions can take a number with an
uncertainty, which input limits each function checks, and where the result changes its formula (a seam).
It is written by `python3 -I tools/oracle/gen_uncertainty_scope.py` (mpmath, 50 digits). Do not edit it by hand.

## Rules

- In scope: a function that takes real numbers (f64 or f32) and returns a number or a small record of numbers.
- Not in scope: functions with exact or integer arguments (the crate has none), functions that take slices or
  callbacks, batch and SIMD functions, and helpers (accessors, kernel names).
- A seam is a place where the formula, a table row, a clamp or a regime changes. The step is the value on the
  right minus the value on the left. The slopes are the derivatives of the two branches at the seam.
- Result: corner when the step is at most 1 % of the std_dev that the caller can expect, else jump.
- Typical std_dev: 1 % of the value of the result (an input uncertainty of about 1 % with a slope near 1).
  So a step above 0.0001 of the value is a jump.
- Limits are read from the `check_*` calls in the body of each function. A function that passes its inputs to
  another function also has the limits of that function.

## Functions

| Function | In scope | Reason | Input limits |
|---|---|---|---|
| `basic::slip_void_fraction` | yes | takes real numbers, returns a number | 0 <= x <= 1; slip > 0; Phases: all four properties > 0, rho_gas < rho_liquid |
| `basic::homogeneous_void_fraction` | yes | takes real numbers, returns a number | 0 <= x <= 1; Phases: all four properties > 0, rho_gas < rho_liquid |
| `basic::homogeneous_density` | yes | takes real numbers, returns a number | 0 <= x <= 1; Phases: all four properties > 0, rho_gas < rho_liquid |
| `basic::mcadams_viscosity` | yes | takes real numbers, returns a number | 0 <= x <= 1; Phases: all four properties > 0, rho_gas < rho_liquid |
| `basic::lockhart_martinelli_xtt` | yes | takes real numbers, returns a number | 0 <= x <= 1; Phases: all four properties > 0, rho_gas < rho_liquid |
| `batch::homogeneous_void_fraction_batch` | no | batch and SIMD function: takes slices of numbers and writes a slice of results | - |
| `batch::homogeneous_density_batch` | no | batch and SIMD function: takes slices of numbers and writes a slice of results | - |
| `batch::mcadams_viscosity_batch` | no | batch and SIMD function: takes slices of numbers and writes a slice of results | - |
| `batch::slip_void_fraction_batch` | no | batch and SIMD function: takes slices of numbers and writes a slice of results | - |
| `boiling_condensation::thom_void_fraction` | yes | takes real numbers, returns a number | 0 <= x <= 1; gamma > 0 |
| `boiling_condensation::thom_boiling_superheat` | yes | takes real numbers, returns a number | heat_flux >= 0; pressure >= 0 |
| `boiling_condensation::cooper_pool_boiling_htc` | yes | takes real numbers, returns a number | 0 < p_r < 1; roughness_um > 0; molar_mass > 0; heat_flux > 0 |
| `boiling_condensation::chen_enhancement_factor` | yes | takes real numbers, returns a number | x_tt > 0 |
| `boiling_condensation::chen_suppression_factor` | yes | takes real numbers, returns a number | re_tp >= 0 |
| `boiling_condensation::nusselt_vertical_condensation_htc` | yes | takes real numbers, returns a number | rho_liquid > 0; rho_gas > 0; mu_liquid > 0; k_liquid > 0; h_fg > 0; g > 0; length > 0; delta_t > 0 |
| `boiling_condensation::shah_condensation_htc` | yes | takes real numbers, returns a number | h_liquid >= 0; 0 <= x <= 1; 0 < p_r < 1 |
| `chisholm::martinelli_parameter` | yes | takes real numbers, returns a number | dp_liquid >= 0; dp_gas > 0 |
| `chisholm::chisholm_liquid_multiplier` | yes | takes real numbers, returns a number | martinelli > 0; c >= 0 |
| `chisholm::chisholm_gas_multiplier` | yes | takes real numbers, returns a number | martinelli >= 0; c >= 0 |
| `chisholm::lockhart_martinelli_gradient` | yes | takes real numbers, returns a number | dp_liquid >= 0; dp_gas >= 0; c >= 0 |
| `chisholm::chisholm_b_coefficient` | yes | takes real numbers, returns a number | gamma > 0; mass_flux > 0 |
| `chisholm::chisholm_b_multiplier` | yes | takes real numbers, returns a number | 0 <= x <= 1; dp_liquid_only > 0; dp_gas_only > 0; mass_flux > 0 |
| `chisholm::chisholm_b_gradient` | yes | takes real numbers, returns a number | none checked here (see callee) |
| `critical_fittings::critical_pressure_ratio_leung` | yes | takes real numbers, returns a number | w > 0 |
| `critical_fittings::critical_mass_flux_leung` | yes | takes real numbers, returns a number | w > 0; p0 > 0; rho0 > 0 |
| `critical_fittings::critical_slip_ratio_fauske` | yes | takes real numbers, returns a number | none checked here (see callee) |
| `critical_fittings::critical_slip_ratio_moody` | yes | takes real numbers, returns a number | none checked here (see callee) |
| `critical_fittings::fitting_multiplier_homogeneous` | yes | takes real numbers, returns a number | 0 <= x <= 1 |
| `critical_fittings::fitting_multiplier_chisholm` | yes | takes real numbers, returns a number | 0 <= x <= 1; 0.0 <= b |
| `flow::drift_flux_quality` | yes | takes real numbers, returns a number | 0 <= alpha <= 1; mass_flux > 0; 1.0 <= c0; drift_velocity >= 0; Phases: all four properties > 0, rho_gas < rho_liquid |
| `flow::total_superficial_velocity` | yes | takes real numbers, returns a number | 0 <= x <= 1; mass_flux >= 0; Phases: all four properties > 0, rho_gas < rho_liquid |
| `flow::superficial_gas_velocity` | yes | takes real numbers, returns a number | 0 <= x <= 1; mass_flux >= 0; Phases: all four properties > 0, rho_gas < rho_liquid |
| `flow::superficial_liquid_velocity` | yes | takes real numbers, returns a number | 0 <= x <= 1; mass_flux >= 0; Phases: all four properties > 0, rho_gas < rho_liquid |
| `flow::equilibrium_quality` | yes | takes real numbers, returns a number | enthalpy finite; h_liquid finite; h_gas finite |
| `flow::slip_quality` | yes | takes real numbers, returns a number | 0 <= alpha <= 1; slip > 0; Phases: all four properties > 0, rho_gas < rho_liquid |
| `flow::slip_ratio` | yes | takes real numbers, returns a number | 0 < x < 1; 0 < alpha < 1; Phases: all four properties > 0, rho_gas < rho_liquid |
| `friedel::friedel_multiplier` | yes | takes real numbers, returns a number | 0 <= x <= 1; sigma > 0; mass_flux > 0; diameter > 0; f_liquid_only > 0; f_gas_only > 0; g > 0; Phases: all four properties > 0, rho_gas < rho_liquid |
| `friedel::two_phase_froude_number` | yes | takes real numbers, returns a number | mass_flux >= 0; density > 0; diameter > 0; g > 0 |
| `friedel::two_phase_weber_number` | yes | takes real numbers, returns a number | mass_flux >= 0; density > 0; diameter > 0; sigma > 0 |
| `gradient::friction_gradient` | yes | takes real numbers, returns a number | darcy_f > 0; mass_flux >= 0; diameter > 0; density > 0 |
| `gradient::muller_steinhagen_heck_gradient` | yes | takes real numbers, returns a number | 0 <= x <= 1; dp_liquid_only >= 0; dp_gas_only >= 0 |
| `gradient::gronnerud_multiplier` | yes | takes real numbers, returns a number | 0 <= x <= 1; mass_flux > 0; diameter > 0; g > 0; Phases: all four properties > 0, rho_gas < rho_liquid |
| `gradient::gronnerud_gradient` | yes | takes real numbers, returns a number | 0 <= x <= 1; dp_liquid_only >= 0; Phases: all four properties > 0, rho_gas < rho_liquid |
| `phases::new` | yes | takes four real numbers, returns a small record (`Phases`) | rho_liquid > 0; rho_gas > 0; mu_liquid > 0; mu_gas > 0 |
| `phases::rho_liquid` | no | helper: accessor of a checked record, takes no real number | - |
| `phases::rho_gas` | no | helper: accessor of a checked record, takes no real number | - |
| `phases::mu_liquid` | no | helper: accessor of a checked record, takes no real number | - |
| `phases::mu_gas` | no | helper: accessor of a checked record, takes no real number | - |
| `separated::void_weighted_density` | yes | takes real numbers, returns a number | 0 <= alpha <= 1; Phases: all four properties > 0, rho_gas < rho_liquid |
| `separated::momentum_density` | yes | takes real numbers, returns a number | 0 <= x <= 1; 0 < alpha < 1; Phases: all four properties > 0, rho_gas < rho_liquid |
| `separated::acceleration_pressure_change` | yes | takes real numbers, returns a number | mass_flux > 0; 0 <= x_in <= 1; 0 < alpha_in < 1; 0 <= x_out <= 1; 0 < alpha_out < 1; Phases: all four properties > 0, rho_gas < rho_liquid |
| `separated::homogeneous_acceleration_pressure_change` | yes | takes real numbers, returns a number | mass_flux > 0; 0 <= x_in <= 1; 0 <= x_out <= 1; Phases: all four properties > 0, rho_gas < rho_liquid |
| `separated::hydrostatic_gradient` | yes | takes real numbers, returns a number | 0 <= alpha <= 1; g > 0; -1.0 <= sin_angle <= 1.0; Phases: all four properties > 0, rho_gas < rho_liquid |
| `separated::gas_velocity` | yes | takes real numbers, returns a number | 0 <= x <= 1; 0 < alpha < 1; mass_flux >= 0; Phases: all four properties > 0, rho_gas < rho_liquid |
| `separated::liquid_velocity` | yes | takes real numbers, returns a number | 0 <= x <= 1; 0 < alpha < 1; mass_flux >= 0; Phases: all four properties > 0, rho_gas < rho_liquid |
| `void_drift::drift_flux_void_fraction` | yes | takes real numbers, returns a number | 0 <= x <= 1; mass_flux > 0; 1.0 <= c0; drift_velocity >= 0; Phases: all four properties > 0, rho_gas < rho_liquid |
| `void_drift::rouhani_axelsson_void_fraction` | yes | takes real numbers, returns a number | 0 <= x <= 1; sigma > 0; mass_flux > 0; g > 0; Phases: all four properties > 0, rho_gas < rho_liquid |
| `void_drift::gregory_scott_void_fraction` | yes | takes real numbers, returns a number | 0 <= x <= 1; Phases: all four properties > 0, rho_gas < rho_liquid |
| `void_drift::nicklin_wilkes_davidson_void_fraction` | yes | takes real numbers, returns a number | 0 <= x <= 1; mass_flux > 0; diameter > 0; g > 0; Phases: all four properties > 0, rho_gas < rho_liquid |
| `void_drift::dix_void_fraction` | yes | takes real numbers, returns a number | 0 <= x <= 1; sigma > 0; mass_flux > 0; g > 0; Phases: all four properties > 0, rho_gas < rho_liquid |
| `void_drift::rouhani_axelsson_2_void_fraction` | yes | takes real numbers, returns a number | 0 <= x <= 1; sigma > 0; mass_flux > 0; diameter > 0; g > 0; Phases: all four properties > 0, rho_gas < rho_liquid |
| `void_slip::zivi_void_fraction` | yes | takes real numbers, returns a number | 0 <= x <= 1; Phases: all four properties > 0, rho_gas < rho_liquid |
| `void_slip::chisholm_void_fraction` | yes | takes real numbers, returns a number | 0 <= x <= 1; Phases: all four properties > 0, rho_gas < rho_liquid |
| `void_slip::smith_void_fraction` | yes | takes real numbers, returns a number | 0 <= x <= 1; Phases: all four properties > 0, rho_gas < rho_liquid |
| `void_slip::armand_void_fraction` | yes | takes real numbers, returns a number | 0 <= x <= 1; Phases: all four properties > 0, rho_gas < rho_liquid |
| `void_slip::lockhart_martinelli_void_fraction` | yes | takes real numbers, returns a number | 0 <= x <= 1; Phases: all four properties > 0, rho_gas < rho_liquid |
| `void_slip::fauske_void_fraction` | yes | takes real numbers, returns a number | 0 <= x <= 1; Phases: all four properties > 0, rho_gas < rho_liquid |
| `void_slip::huq_loth_void_fraction` | yes | takes real numbers, returns a number | 0 <= x <= 1; Phases: all four properties > 0, rho_gas < rho_liquid |
| `void_slip::baroczy_void_fraction` | yes | takes real numbers, returns a number | 0 <= x <= 1; Phases: all four properties > 0, rho_gas < rho_liquid |

## Seams

Values are at the stated point; step, slopes and value use 6 significant digits.
The slope is along the variable named in the column Variable.

| Function | Seam | Variable | Point | Step | Slope left | Slope right | Value | Result |
|---|---|---|---|---|---|---|---|---|
| `chen_enhancement_factor` | 1/x_tt = 0.1 | x_tt | x_tt=10 | 0.00048689 | -0.0235029 | 0.0 | 0.999757 | jump |
| `chisholm_b_coefficient` | G = 500, gamma <= 9.5 | G | gamma=5.0, G=500.0 | 0.0 | 0.0 | -0.0096 | 4.8 | corner |
| `chisholm_b_coefficient` | G = 1900, gamma <= 9.5 | G | gamma=5.0, G=1900.0 | -0.00137136 | -0.00066482 | -0.000332049 | 1.26247 | jump |
| `chisholm_b_coefficient` | G = 600, 9.5 < gamma <= 28 | G | gamma=15.0, G=600.0 | -0.0152607 | -0.00117938 | 0.0 | 1.40763 | jump |
| `chisholm_b_coefficient` | gamma = 9.5 | gamma | gamma=9.5, G=300 | -1.63977 | 0.0 | -0.332656 | 3.98012 | jump |
| `chisholm_b_coefficient` | gamma = 9.5 | gamma | gamma=9.5, G=1000 | -0.189474 | 0.0 | -0.232687 | 2.30526 | jump |
| `chisholm_b_coefficient` | gamma = 9.5 | gamma | gamma=9.5, G=3000 | 1.20637 | 0.0 | -0.232687 | 1.60734 | jump |
| `chisholm_b_coefficient` | gamma = 28 | gamma | gamma=28, G=300 | 0.0324023 | -0.0382936 | -0.0789017 | 1.08842 | jump |
| `chisholm_b_coefficient` | gamma = 28 | gamma | gamma=28, G=1000 | -0.144972 | -0.0267857 | -0.0432163 | 0.677514 | jump |
| `chisholm_b_multiplier` | G = 500, gamma <= 9.5 | G | gamma=5.0, G=500.0 | 0.0 | 0.0 | -0.0588064 | 33.3218 | corner |
| `chisholm_b_multiplier` | G = 1900, gamma <= 9.5 | G | gamma=5.0, G=1900.0 | -0.00840048 | -0.00407246 | -0.00203402 | 11.6521 | jump |
| `chisholm_b_multiplier` | G = 600, 9.5 < gamma <= 28 | G | gamma=15.0, G=600.0 | -0.8725 | -0.0674288 | 0.0 | 108.718 | jump |
| `chisholm_b_multiplier` | gamma = 9.5 | gamma | gamma=9.5, G=300 | -37.3536 | 25.5881 | 10.0582 | 102.52 | jump |
| `chisholm_b_multiplier` | gamma = 9.5 | gamma | gamma=9.5, G=1000 | -4.31617 | 13.9493 | 7.7299 | 64.367 | jump |
| `chisholm_b_multiplier` | gamma = 9.5 | gamma | gamma=9.5, G=3000 | 27.4808 | 7.1802 | 7.7299 | 48.4685 | jump |
| `chisholm_b_multiplier` | gamma = 28 | gamma | gamma=28, G=300 | 6.47559 | 14.4826 | 6.83019 | 313.74 | jump |
| `chisholm_b_multiplier` | gamma = 28 | gamma | gamma=28, G=1000 | -28.9727 | 12.1768 | 6.82108 | 231.62 | jump |
| `chisholm_b_gradient` | G = 500, gamma <= 9.5 | G | gamma=5.0, G=500.0 | 0.0 | 0.0 | -0.0588064 | 33.3218 | corner (times dp_liquid_only) |
| `chisholm_b_gradient` | G = 1900, gamma <= 9.5 | G | gamma=5.0, G=1900.0 | -0.00840048 | -0.00407246 | -0.00203402 | 11.6521 | jump (times dp_liquid_only) |
| `chisholm_b_gradient` | G = 600, 9.5 < gamma <= 28 | G | gamma=15.0, G=600.0 | -0.8725 | -0.0674288 | 0.0 | 108.718 | jump (times dp_liquid_only) |
| `chisholm_b_gradient` | gamma = 9.5 | gamma | gamma=9.5, G=300 | -37.3536 | 25.5881 | 10.0582 | 102.52 | jump (times dp_liquid_only) |
| `chisholm_b_gradient` | gamma = 9.5 | gamma | gamma=9.5, G=1000 | -4.31617 | 13.9493 | 7.7299 | 64.367 | jump (times dp_liquid_only) |
| `chisholm_b_gradient` | gamma = 9.5 | gamma | gamma=9.5, G=3000 | 27.4808 | 7.1802 | 7.7299 | 48.4685 | jump (times dp_liquid_only) |
| `chisholm_b_gradient` | gamma = 28 | gamma | gamma=28, G=300 | 6.47559 | 14.4826 | 6.83019 | 313.74 | jump (times dp_liquid_only) |
| `chisholm_b_gradient` | gamma = 28 | gamma | gamma=28, G=1000 | -28.9727 | 12.1768 | 6.82108 | 231.62 | jump (times dp_liquid_only) |
| `gronnerud_multiplier` | Froude = 1 | mass_flux | x=0.3, d=0.05, water and air | 0.0 | 0.197593 | 0.0 | 231.146 | corner |
| `gronnerud_gradient` | Froude = 1 | mass_flux | x=0.3, d=0.05, water and air | 0.0 | 0.197593 | 0.0 | 231.146 | corner (times dp_liquid_only) |

Functions with a seam note:

- `chisholm_b_multiplier`: x = 0 and equal gradients return 1 early; the formula also gives 1 there, so these are no seams.
- `critical_pressure_ratio_leung`: bisection on a smooth residual (at most 200 steps): no seam; the slope follows the implicit function rule.
- `drift_flux_quality`: an alpha with denominator <= 0 or quality > 1 gives an error (domain edge), not a jump.
- Every other function in scope has no seam: one formula over the whole input range.
- `chisholm_b_gradient` and `gronnerud_gradient` have the seams of the multiplier they scale; their
  step and slopes are those of the multiplier times `dp_liquid_only`. Rows above show the multiplier.
