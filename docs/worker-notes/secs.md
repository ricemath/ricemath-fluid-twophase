### `slip_void_fraction`

- **In plain words:** Tells you how much of the pipe cross-section the gas fills, when you know the quality and how much faster the gas moves than the liquid. Use it when you have a measured or chosen slip ratio.

- **Call:** `Math::RiceMath::FluidTwophase::slip_void_fraction(x, phases, slip)`. The `slip_void_fraction_f32` partner rounds the inputs to single precision, calculates in single precision and widens the result to a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | none | the quality | From 0 to 1, both included. |
  | `phases` | hash reference | kg/m³ and Pa s | the densities and viscosities of the two phases | All four keys. See [The phases hash](#the-phases-hash). |
  | `slip` | number | none | the slip ratio | More than 0. |

- **Result:** A Perl number. The void fraction, no unit, from 0 to 1.
- **Errors:** An input is not finite or is outside the range above (`InvalidInput`, with the name of the first bad input). The result is too big for the number (`NoValue`). For `InvalidInput`, read `field` and `position`, then correct that input. For `NoValue`, use inputs that give a finite result. The exception is an object. See [Errors](#errors).
- **Example:**

  ```perl
  use Math::RiceMath::FluidTwophase qw(slip_void_fraction);
  my $phases = { rho_liquid => 1000, rho_gas => 1, mu_liquid => 0.001, mu_gas => 0.000018 };
  printf "%.6f\n", slip_void_fraction(0.1, $phases, 2);
  ```

  ```text
  0.982318
  ```

- **Method:** It balances the mass flow of each phase with the area that each phase fills.

### `homogeneous_void_fraction`

- **In plain words:** Tells you how much of the pipe cross-section the gas fills, when gas and liquid move at the same speed. Use it for a first estimate, or for a well mixed flow.

- **Call:** `Math::RiceMath::FluidTwophase::homogeneous_void_fraction(x, phases)`. The `homogeneous_void_fraction_f32` partner rounds the inputs to single precision, calculates in single precision and widens the result to a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | none | the quality | From 0 to 1, both included. |
  | `phases` | hash reference | kg/m³ and Pa s | the densities and viscosities of the two phases | All four keys. See [The phases hash](#the-phases-hash). |

- **Result:** A Perl number. The void fraction, no unit, from 0 to 1.
- **Errors:** An input is not finite or is outside the range above (`InvalidInput`). The result is too big for the number (`NoValue`). For `InvalidInput`, read `field` and `position`, then correct that input. For `NoValue`, use inputs that give a finite result. The exception is an object. See [Errors](#errors).
- **Example:**

  ```perl
  use Math::RiceMath::FluidTwophase qw(homogeneous_void_fraction);
  my $phases = { rho_liquid => 1000, rho_gas => 1, mu_liquid => 0.001, mu_gas => 0.000018 };
  printf "%.6f\n", homogeneous_void_fraction(0.1, $phases);
  ```

  ```text
  0.991080
  ```

- **Method:** It is the slip formula with a slip ratio of 1.

### `homogeneous_density`

- **In plain words:** Tells you the density of the gas-liquid mixture, when gas and liquid move at the same speed. Use it when you need the weight of the mixture in the pipe.

- **Call:** `Math::RiceMath::FluidTwophase::homogeneous_density(x, phases)`. The `homogeneous_density_f32` partner rounds the inputs to single precision, calculates in single precision and widens the result to a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | none | the quality | From 0 to 1, both included. |
  | `phases` | hash reference | kg/m³ and Pa s | the densities and viscosities of the two phases | All four keys. See [The phases hash](#the-phases-hash). |

- **Result:** A Perl number. The mixture density, in the density unit of `phases` (for example kg/m³).
- **Errors:** An input is not finite or is outside the range above (`InvalidInput`). The result is too big for the number (`NoValue`). For `InvalidInput`, read `field` and `position`, then correct that input. For `NoValue`, use inputs that give a finite result. The exception is an object. See [Errors](#errors).
- **Example:**

  ```perl
  use Math::RiceMath::FluidTwophase qw(homogeneous_density);
  my $phases = { rho_liquid => 1000, rho_gas => 1, mu_liquid => 0.001, mu_gas => 0.000018 };
  printf "%.6f\n", homogeneous_density(0.1, $phases);
  ```

  ```text
  9.910803
  ```

- **Method:** It adds the volume of the gas and the volume of the liquid for one kilogram of mixture.

### `mcadams_viscosity`

- **In plain words:** Tells you the viscosity of the gas-liquid mixture, when you treat it as one fluid. Use it when you need one viscosity for the whole flow.

- **Call:** `Math::RiceMath::FluidTwophase::mcadams_viscosity(x, phases)`. The `mcadams_viscosity_f32` partner rounds the inputs to single precision, calculates in single precision and widens the result to a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | none | the quality | From 0 to 1, both included. |
  | `phases` | hash reference | kg/m³ and Pa s | the densities and viscosities of the two phases | All four keys. See [The phases hash](#the-phases-hash). |

- **Result:** A Perl number. The mixture viscosity, in the viscosity unit of `phases` (for example Pa s).
- **Errors:** An input is not finite or is outside the range above (`InvalidInput`). The result is too big for the number (`NoValue`). For `InvalidInput`, read `field` and `position`, then correct that input. For `NoValue`, use inputs that give a finite result. The exception is an object. See [Errors](#errors).
- **Example:**

  ```perl
  use Math::RiceMath::FluidTwophase qw(mcadams_viscosity);
  my $phases = { rho_liquid => 1000, rho_gas => 1, mu_liquid => 0.001, mu_gas => 0.000018 };
  printf "%.6f\n", mcadams_viscosity(0.1, $phases);
  ```

  ```text
  0.000155
  ```

- **Method:** It uses the average of McAdams, which weights the viscosities by the mass shares.

### `lockhart_martinelli_xtt`

- **In plain words:** Tells you how much the liquid dominates the flow, as one number. A small number means mostly gas. A large number means mostly liquid. Use it with the Lockhart-Martinelli methods, when both phases flow fast and in a rough, swirling way (turbulent).

- **Call:** `Math::RiceMath::FluidTwophase::lockhart_martinelli_xtt(x, phases)`. The `lockhart_martinelli_xtt_f32` partner rounds the inputs to single precision, calculates in single precision and widens the result to a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | none | the quality | More than 0 and not more than 1. |
  | `phases` | hash reference | kg/m³ and Pa s | the densities and viscosities of the two phases | All four keys. See [The phases hash](#the-phases-hash). |

- **Result:** A Perl number. The Lockhart-Martinelli parameter `Xtt`, no unit.
- **Errors:** An input is not finite or is outside the range above (`InvalidInput`). The quality is 0, or the result is too big for the number (`NoValue`). For `InvalidInput`, read `field` and `position`, then correct that input. For `NoValue`, use inputs that give a finite result. The exception is an object. See [Errors](#errors).
- **Example:**

  ```perl
  use Math::RiceMath::FluidTwophase qw(lockhart_martinelli_xtt);
  my $phases = { rho_liquid => 1000, rho_gas => 1, mu_liquid => 0.001, mu_gas => 0.000018 };
  printf "%.6f\n", lockhart_martinelli_xtt(0.1, $phases);
  ```

  ```text
  0.341422
  ```

- **Method:** It uses the power-law form of Lockhart and Martinelli for turbulent liquid and turbulent gas.


### `martinelli_parameter`

- **In plain words:** Tells you how much the liquid dominates the pressure loss. Use it when you have the pressure loss of each phase alone.

- **Call:** `Math::RiceMath::FluidTwophase::martinelli_parameter(dp_liquid, dp_gas)`. The `martinelli_parameter_f32` partner rounds the inputs to single precision, calculates in single precision and widens the result to a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `dp_liquid` | number | Pa/m | the friction pressure gradient of the liquid alone | 0 or more. |
  | `dp_gas` | number | the same unit | the friction pressure gradient of the gas alone | More than 0. |

- **Result:** A Perl number. The Martinelli parameter, no unit.
- **Errors:** An input is not finite or is outside the range above (`InvalidInput`). The result is too big for the number (`NoValue`). For `InvalidInput`, read `field` and `position`, then correct that input. For `NoValue`, use inputs that give a finite result. The exception is an object. See [Errors](#errors).
- **Example:**

  ```perl
  use Math::RiceMath::FluidTwophase qw(martinelli_parameter);
  printf "%.6f\n", martinelli_parameter(100, 200);
  ```

  ```text
  0.707107
  ```

- **Method:** It divides the square root of the liquid gradient by the square root of the gas gradient.

### `chisholm_liquid_multiplier`

- **In plain words:** Tells you how many times the two-phase pressure loss is bigger than the loss of the liquid alone. Use it with the Martinelli parameter.

- **Call:** `Math::RiceMath::FluidTwophase::chisholm_liquid_multiplier(martinelli, c)`. The `chisholm_liquid_multiplier_f32` partner rounds the inputs to single precision, calculates in single precision and widens the result to a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `martinelli` | number | none | the Martinelli parameter | More than 0. |
  | `c` | number | none | the Chisholm constant | 0 or more. Use one of the constants `CHISHOLM_C_TT` (20), `CHISHOLM_C_VT` (12), `CHISHOLM_C_TV` (10) or `CHISHOLM_C_VV` (5). |

- **Result:** A Perl number. The liquid multiplier, no unit.
- **Errors:** An input is not finite or is outside the range above (`InvalidInput`). The result is too big for the number (`NoValue`). For `InvalidInput`, read `field` and `position`, then correct that input. For `NoValue`, use inputs that give a finite result. The exception is an object. See [Errors](#errors).
- **Example:**

  ```perl
  use Math::RiceMath::FluidTwophase qw(chisholm_liquid_multiplier);
  printf "%.6f\n", chisholm_liquid_multiplier(1.5, 20);
  ```

  ```text
  14.777778
  ```

- **Method:** It uses the formula of Chisholm for the Lockhart-Martinelli method.

### `chisholm_gas_multiplier`

- **In plain words:** Tells you how many times the two-phase pressure loss is bigger than the loss of the gas alone. Use it with the Martinelli parameter.

- **Call:** `Math::RiceMath::FluidTwophase::chisholm_gas_multiplier(martinelli, c)`. The `chisholm_gas_multiplier_f32` partner rounds the inputs to single precision, calculates in single precision and widens the result to a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `martinelli` | number | none | the Martinelli parameter | 0 or more. |
  | `c` | number | none | the Chisholm constant | 0 or more. Use one of the constants `CHISHOLM_C_TT`, `CHISHOLM_C_VT`, `CHISHOLM_C_TV` or `CHISHOLM_C_VV`. |

- **Result:** A Perl number. The gas multiplier, no unit.
- **Errors:** An input is not finite or is outside the range above (`InvalidInput`). The result is too big for the number (`NoValue`). For `InvalidInput`, read `field` and `position`, then correct that input. For `NoValue`, use inputs that give a finite result. The exception is an object. See [Errors](#errors).
- **Example:**

  ```perl
  use Math::RiceMath::FluidTwophase qw(chisholm_gas_multiplier);
  printf "%.6f\n", chisholm_gas_multiplier(1.5, 20);
  ```

  ```text
  33.250000
  ```

- **Method:** It uses the formula of Chisholm for the Lockhart-Martinelli method.

### `lockhart_martinelli_gradient`

- **In plain words:** Tells you the pressure loss for each metre of pipe for the gas-liquid flow, when you know the loss of each phase alone. Use it for a first design estimate.

- **Call:** `Math::RiceMath::FluidTwophase::lockhart_martinelli_gradient(dp_liquid, dp_gas, c)`. The `lockhart_martinelli_gradient_f32` partner rounds the inputs to single precision, calculates in single precision and widens the result to a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `dp_liquid` | number | Pa/m | the friction pressure gradient of the liquid alone | 0 or more. |
  | `dp_gas` | number | the same unit | the friction pressure gradient of the gas alone | 0 or more. |
  | `c` | number | none | the Chisholm constant | 0 or more. |

- **Result:** A Perl number. The two-phase friction pressure gradient, in the unit of the inputs.
- **Errors:** An input is not finite or is outside the range above (`InvalidInput`). The result is too big for the number (`NoValue`). For `InvalidInput`, read `field` and `position`, then correct that input. For `NoValue`, use inputs that give a finite result. The exception is an object. See [Errors](#errors).
- **Example:**

  ```perl
  use Math::RiceMath::FluidTwophase qw(lockhart_martinelli_gradient);
  printf "%.6f\n", lockhart_martinelli_gradient(100, 200, 20);
  ```

  ```text
  3128.427125
  ```

- **Method:** It uses the Lockhart-Martinelli method with the constant of Chisholm.

### `chisholm_b_coefficient`

- **In plain words:** Tells you the B coefficient that the Chisholm B method needs. It depends on the ratio of the two phase-alone losses and on the mass flux. Use it only when you want to see this number.

- **Call:** `Math::RiceMath::FluidTwophase::chisholm_b_coefficient(gamma, mass_flux)`. The `chisholm_b_coefficient_f32` partner rounds the inputs to single precision, calculates in single precision and widens the result to a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gamma` | number | none | the square root of the gas-only gradient divided by the square root of the liquid-only gradient | More than 0. |
  | `mass_flux` | number | kg/(m² s) | the total mass flow for each unit of pipe cross-section | More than 0. |

- **Result:** A Perl number. The coefficient B, no unit.
- **Errors:** An input is not finite or is outside the range above (`InvalidInput`). The result is too big for the number (`NoValue`). For `InvalidInput`, read `field` and `position`, then correct that input. For `NoValue`, use inputs that give a finite result. The exception is an object. See [Errors](#errors).
- **Example:**

  ```perl
  use Math::RiceMath::FluidTwophase qw(chisholm_b_coefficient);
  printf "%.6f\n", chisholm_b_coefficient(5, 100);
  ```

  ```text
  4.800000
  ```

- **Method:** It picks a formula from ranges of `gamma` and of the mass flux.

### `chisholm_b_multiplier`

- **In plain words:** Tells you how many times the two-phase pressure loss is bigger than the loss of the liquid alone, with the Chisholm B method. Use it for a design estimate.

- **Call:** `Math::RiceMath::FluidTwophase::chisholm_b_multiplier(x, dp_liquid_only, dp_gas_only, mass_flux)`. The `chisholm_b_multiplier_f32` partner rounds the inputs to single precision, calculates in single precision and widens the result to a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | none | the quality | From 0 to 1, both included. |
  | `dp_liquid_only` | number | Pa/m | the friction pressure gradient when all the flow is liquid | More than 0. |
  | `dp_gas_only` | number | the same unit | the friction pressure gradient when all the flow is gas | More than 0. |
  | `mass_flux` | number | kg/(m² s) | the total mass flow for each unit of pipe cross-section | More than 0. |

- **Result:** A Perl number. The multiplier, no unit.
- **Errors:** An input is not finite or is outside the range above (`InvalidInput`). The result is too big for the number (`NoValue`). For `InvalidInput`, read `field` and `position`, then correct that input. For `NoValue`, use inputs that give a finite result. The exception is an object. See [Errors](#errors).
- **Example:**

  ```perl
  use Math::RiceMath::FluidTwophase qw(chisholm_b_multiplier);
  printf "%.6f\n", chisholm_b_multiplier(0.1, 100, 200, 100);
  ```

  ```text
  1.601501
  ```

- **Method:** It uses the B method of Chisholm with an exponent of 0.25.

### `chisholm_b_gradient`

- **In plain words:** Tells you the pressure loss for each metre of pipe for the gas-liquid flow, with the Chisholm B method. Use it for a design estimate.

- **Call:** `Math::RiceMath::FluidTwophase::chisholm_b_gradient(x, dp_liquid_only, dp_gas_only, mass_flux)`. The `chisholm_b_gradient_f32` partner rounds the inputs to single precision, calculates in single precision and widens the result to a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | none | the quality | From 0 to 1, both included. |
  | `dp_liquid_only` | number | Pa/m | the friction pressure gradient when all the flow is liquid | More than 0. |
  | `dp_gas_only` | number | the same unit | the friction pressure gradient when all the flow is gas | More than 0. |
  | `mass_flux` | number | kg/(m² s) | the total mass flow for each unit of pipe cross-section | More than 0. |

- **Result:** A Perl number. The two-phase friction pressure gradient, in the unit of the inputs.
- **Errors:** An input is not finite or is outside the range above (`InvalidInput`). The result is too big for the number (`NoValue`). For `InvalidInput`, read `field` and `position`, then correct that input. For `NoValue`, use inputs that give a finite result. The exception is an object. See [Errors](#errors).
- **Example:**

  ```perl
  use Math::RiceMath::FluidTwophase qw(chisholm_b_gradient);
  printf "%.6f\n", chisholm_b_gradient(0.1, 100, 200, 100);
  ```

  ```text
  160.150126
  ```

- **Method:** It multiplies the liquid-only gradient by the Chisholm B multiplier.

### `drift_flux_quality`

- **In plain words:** Tells you the quality that gives a void fraction that you know, in the drift-flux model. It is the reverse of `drift_flux_void_fraction`. Use it when you measured the void fraction.

- **Call:** `Math::RiceMath::FluidTwophase::drift_flux_quality(alpha, phases, mass_flux, c0, drift_velocity)`. The `drift_flux_quality_f32` partner rounds the inputs to single precision, calculates in single precision and widens the result to a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `alpha` | number | none | the void fraction | From 0 to 1, both included. |
  | `phases` | hash reference | kg/m³ and Pa s | the densities and viscosities of the two phases | All four keys. See [The phases hash](#the-phases-hash). |
  | `mass_flux` | number | kg/(m² s) | the total mass flow for each unit of pipe cross-section | More than 0. |
  | `c0` | number | none | the distribution parameter | 1 or more. |
  | `drift_velocity` | number | m/s | the speed at which the gas rises through the liquid | 0 or more. |

- **Result:** A Perl number. The quality, no unit, from 0 to 1.
- **Errors:** An input is not finite or is outside the range above (`InvalidInput`). No quality gives that void fraction, or the quality would be more than 1 (`NoValue`). For `InvalidInput`, read `field` and `position`, then correct that input. For `NoValue`, use inputs that give a finite result. The exception is an object. See [Errors](#errors).
- **Example:**

  ```perl
  use Math::RiceMath::FluidTwophase qw(drift_flux_quality);
  my $phases = { rho_liquid => 1000, rho_gas => 1, mu_liquid => 0.001, mu_gas => 0.000018 };
  printf "%.6f\n", drift_flux_quality(0.5, $phases, 100, 1.2, 0.2);
  ```

  ```text
  0.003994
  ```

- **Method:** It solves the drift-flux relation for the quality.


### `total_superficial_velocity`

- **In plain words:** Tells you the speed that the whole flow would have in the pipe. It is the gas part and the liquid part added. Use it for a flow map or a drift-flux model.

- **Call:** `Math::RiceMath::FluidTwophase::total_superficial_velocity(x, phases, mass_flux)`. The `total_superficial_velocity_f32` partner rounds the inputs to single precision, calculates in single precision and widens the result to a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | none | the quality | From 0 to 1, both included. |
  | `phases` | hash reference | kg/m³ and Pa s | the densities and viscosities of the two phases | All four keys. See [The phases hash](#the-phases-hash). |
  | `mass_flux` | number | kg/(m² s) | the total mass flow for each unit of pipe cross-section | 0 or more. |

- **Result:** A Perl number. The total superficial velocity, in m/s.
- **Errors:** An input is not finite or is outside the range above (`InvalidInput`). The result is too big for the number (`NoValue`). For `InvalidInput`, read `field` and `position`, then correct that input. For `NoValue`, use inputs that give a finite result. The exception is an object. See [Errors](#errors).
- **Example:**

  ```perl
  use Math::RiceMath::FluidTwophase qw(total_superficial_velocity);
  my $phases = { rho_liquid => 1000, rho_gas => 1, mu_liquid => 0.001, mu_gas => 0.000018 };
  printf "%.6f\n", total_superficial_velocity(0.1, $phases, 100);
  ```

  ```text
  10.090000
  ```

- **Method:** It adds the two superficial velocities.

### `superficial_gas_velocity`

- **In plain words:** Tells you how fast the gas would move if it filled the whole pipe cross-section alone. Use it to place a flow on a flow map.

- **Call:** `Math::RiceMath::FluidTwophase::superficial_gas_velocity(x, phases, mass_flux)`. The `superficial_gas_velocity_f32` partner rounds the inputs to single precision, calculates in single precision and widens the result to a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | none | the quality | From 0 to 1, both included. |
  | `phases` | hash reference | kg/m³ and Pa s | the densities and viscosities of the two phases | All four keys. See [The phases hash](#the-phases-hash). |
  | `mass_flux` | number | kg/(m² s) | the total mass flow for each unit of pipe cross-section | 0 or more. |

- **Result:** A Perl number. The superficial gas velocity, in m/s.
- **Errors:** An input is not finite or is outside the range above (`InvalidInput`). The result is too big for the number (`NoValue`). For `InvalidInput`, read `field` and `position`, then correct that input. For `NoValue`, use inputs that give a finite result. The exception is an object. See [Errors](#errors).
- **Example:**

  ```perl
  use Math::RiceMath::FluidTwophase qw(superficial_gas_velocity);
  my $phases = { rho_liquid => 1000, rho_gas => 1, mu_liquid => 0.001, mu_gas => 0.000018 };
  printf "%.6f\n", superficial_gas_velocity(0.1, $phases, 100);
  ```

  ```text
  10.000000
  ```

- **Method:** It divides the gas mass flux by the gas density.

### `superficial_liquid_velocity`

- **In plain words:** Tells you how fast the liquid would move if it filled the whole pipe cross-section alone. Use it to place a flow on a flow map.

- **Call:** `Math::RiceMath::FluidTwophase::superficial_liquid_velocity(x, phases, mass_flux)`. The `superficial_liquid_velocity_f32` partner rounds the inputs to single precision, calculates in single precision and widens the result to a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | none | the quality | From 0 to 1, both included. |
  | `phases` | hash reference | kg/m³ and Pa s | the densities and viscosities of the two phases | All four keys. See [The phases hash](#the-phases-hash). |
  | `mass_flux` | number | kg/(m² s) | the total mass flow for each unit of pipe cross-section | 0 or more. |

- **Result:** A Perl number. The superficial liquid velocity, in m/s.
- **Errors:** An input is not finite or is outside the range above (`InvalidInput`). The result is too big for the number (`NoValue`). For `InvalidInput`, read `field` and `position`, then correct that input. For `NoValue`, use inputs that give a finite result. The exception is an object. See [Errors](#errors).
- **Example:**

  ```perl
  use Math::RiceMath::FluidTwophase qw(superficial_liquid_velocity);
  my $phases = { rho_liquid => 1000, rho_gas => 1, mu_liquid => 0.001, mu_gas => 0.000018 };
  printf "%.6f\n", superficial_liquid_velocity(0.1, $phases, 100);
  ```

  ```text
  0.090000
  ```

- **Method:** It divides the liquid mass flux by the liquid density.

### `equilibrium_quality`

- **In plain words:** Tells you the quality from the heat content of the fluid. Use it for a boiling flow, when you know the enthalpy of the mixture and of each phase.

- **Call:** `Math::RiceMath::FluidTwophase::equilibrium_quality(enthalpy, h_liquid, h_gas)`. The `equilibrium_quality_f32` partner rounds the inputs to single precision, calculates in single precision and widens the result to a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `enthalpy` | number | J/kg | the enthalpy of the mixture | Any finite number. |
  | `h_liquid` | number | J/kg | the enthalpy of the liquid | Any finite number. |
  | `h_gas` | number | J/kg | the enthalpy of the gas | It must be more than `h_liquid`. |

- **Result:** A Perl number. The quality, no unit. It is not limited to the range 0 to 1.
- **Errors:** An input is not finite (`InvalidInput`). `h_gas` is not more than `h_liquid`, or the result is too big for the number (`NoValue`). For `InvalidInput`, read `field` and `position`, then correct that input. For `NoValue`, use inputs that give a finite result. The exception is an object. See [Errors](#errors).
- **Example:**

  ```perl
  use Math::RiceMath::FluidTwophase qw(equilibrium_quality);
  printf "%.6f\n", equilibrium_quality(1500000.0, 1000000.0, 2500000.0);
  ```

  ```text
  0.333333
  ```

- **Method:** It places the enthalpy between the liquid value and the gas value.

### `slip_quality`

- **In plain words:** Tells you the quality from the void fraction and the slip ratio. It is the reverse of `slip_void_fraction`. Use it when you measured the void fraction.

- **Call:** `Math::RiceMath::FluidTwophase::slip_quality(alpha, phases, slip)`. The `slip_quality_f32` partner rounds the inputs to single precision, calculates in single precision and widens the result to a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `alpha` | number | none | the void fraction | From 0 to 1, both included. |
  | `phases` | hash reference | kg/m³ and Pa s | the densities and viscosities of the two phases | All four keys. See [The phases hash](#the-phases-hash). |
  | `slip` | number | none | the slip ratio | More than 0. |

- **Result:** A Perl number. The quality, no unit, from 0 to 1.
- **Errors:** An input is not finite or is outside the range above (`InvalidInput`). The result is too big for the number (`NoValue`). For `InvalidInput`, read `field` and `position`, then correct that input. For `NoValue`, use inputs that give a finite result. The exception is an object. See [Errors](#errors).
- **Example:**

  ```perl
  use Math::RiceMath::FluidTwophase qw(slip_quality);
  my $phases = { rho_liquid => 1000, rho_gas => 1, mu_liquid => 0.001, mu_gas => 0.000018 };
  printf "%.6f\n", slip_quality(0.5, $phases, 2);
  ```

  ```text
  0.001996
  ```

- **Method:** It solves the slip formula for the quality.

### `slip_ratio`

- **In plain words:** Tells you how much faster the gas moves than the liquid, when you know the quality and the void fraction. Use it to check a void fraction that you measured.

- **Call:** `Math::RiceMath::FluidTwophase::slip_ratio(x, alpha, phases)`. The `slip_ratio_f32` partner rounds the inputs to single precision, calculates in single precision and widens the result to a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | none | the quality | More than 0 and less than 1. |
  | `alpha` | number | none | the void fraction | More than 0 and less than 1. |
  | `phases` | hash reference | kg/m³ and Pa s | the densities and viscosities of the two phases | All four keys. See [The phases hash](#the-phases-hash). |

- **Result:** A Perl number. The slip ratio, no unit.
- **Errors:** An input is not finite or is outside the range above (`InvalidInput`). The result is too big for the number (`NoValue`). For `InvalidInput`, read `field` and `position`, then correct that input. For `NoValue`, use inputs that give a finite result. The exception is an object. See [Errors](#errors).
- **Example:**

  ```perl
  use Math::RiceMath::FluidTwophase qw(slip_ratio);
  my $phases = { rho_liquid => 1000, rho_gas => 1, mu_liquid => 0.001, mu_gas => 0.000018 };
  printf "%.6f\n", slip_ratio(0.1, 0.5, $phases);
  ```

  ```text
  111.111111
  ```

- **Method:** It compares the mass flows and the areas of the two phases.


### `friedel_multiplier`

- **In plain words:** Tells you how many times the two-phase pressure loss is bigger than the loss of the whole flow as liquid. Use it when you know the friction factors of the two single-phase flows.

- **Call:** `Math::RiceMath::FluidTwophase::friedel_multiplier(x, phases, sigma, mass_flux, diameter, f_liquid_only, f_gas_only, g)`. The `friedel_multiplier_f32` partner rounds the inputs to single precision, calculates in single precision and widens the result to a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | none | the quality | From 0 to 1, both included. |
  | `phases` | hash reference | kg/m³ and Pa s | the densities and viscosities of the two phases | All four keys. See [The phases hash](#the-phases-hash). |
  | `sigma` | number | N/m | the surface tension of the liquid | More than 0. |
  | `mass_flux` | number | kg/(m² s) | the total mass flow for each unit of pipe cross-section | More than 0. |
  | `diameter` | number | m | the inside diameter of the pipe | More than 0. |
  | `f_liquid_only` | number | none | the friction factor when all the flow is liquid | More than 0. |
  | `f_gas_only` | number | none | the friction factor when all the flow is gas | More than 0. Use the same type of factor (Darcy or Fanning) as for the liquid. |
  | `g` | number | m/s² | the acceleration of gravity | More than 0. |

- **Result:** A Perl number. The multiplier, no unit.
- **Errors:** An input is not finite or is outside the range above (`InvalidInput`). The result is too big for the number (`NoValue`). For `InvalidInput`, read `field` and `position`, then correct that input. For `NoValue`, use inputs that give a finite result. The exception is an object. See [Errors](#errors).
- **Example:**

  ```perl
  use Math::RiceMath::FluidTwophase qw(friedel_multiplier);
  my $phases = { rho_liquid => 1000, rho_gas => 1, mu_liquid => 0.001, mu_gas => 0.000018 };
  printf "%.6f\n", friedel_multiplier(0.1, $phases, 0.07, 100, 0.05, 0.02, 0.03, 9.81);
  ```

  ```text
  96.902743
  ```

- **Method:** It uses the correlation of Friedel.

### `two_phase_froude_number`

- **In plain words:** Tells you how strong the push of the flow is compared to gravity, for the mixture. Use it when a correlation asks for a Froude number.

- **Call:** `Math::RiceMath::FluidTwophase::two_phase_froude_number(mass_flux, density, diameter, g)`. The `two_phase_froude_number_f32` partner rounds the inputs to single precision, calculates in single precision and widens the result to a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `mass_flux` | number | kg/(m² s) | the total mass flow for each unit of pipe cross-section | 0 or more. |
  | `density` | number | kg/m³ | the density of the mixture | More than 0. |
  | `diameter` | number | m | the inside diameter of the pipe | More than 0. |
  | `g` | number | m/s² | the acceleration of gravity | More than 0. |

- **Result:** A Perl number. The Froude number, no unit.
- **Errors:** An input is not finite or is outside the range above (`InvalidInput`). The result is too big for the number (`NoValue`). For `InvalidInput`, read `field` and `position`, then correct that input. For `NoValue`, use inputs that give a finite result. The exception is an object. See [Errors](#errors).
- **Example:**

  ```perl
  use Math::RiceMath::FluidTwophase qw(two_phase_froude_number);
  printf "%.6f\n", two_phase_froude_number(100, 500, 0.05, 9.81);
  ```

  ```text
  0.081549
  ```

- **Method:** It divides the square of the mass flux by gravity, diameter and the square of the density.

### `two_phase_weber_number`

- **In plain words:** Tells you how strong the push of the flow is compared to surface tension, for the mixture. Use it when a correlation asks for a Weber number.

- **Call:** `Math::RiceMath::FluidTwophase::two_phase_weber_number(mass_flux, density, diameter, sigma)`. The `two_phase_weber_number_f32` partner rounds the inputs to single precision, calculates in single precision and widens the result to a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `mass_flux` | number | kg/(m² s) | the total mass flow for each unit of pipe cross-section | 0 or more. |
  | `density` | number | kg/m³ | the density of the mixture | More than 0. |
  | `diameter` | number | m | the inside diameter of the pipe | More than 0. |
  | `sigma` | number | N/m | the surface tension of the liquid | More than 0. |

- **Result:** A Perl number. The Weber number, no unit.
- **Errors:** An input is not finite or is outside the range above (`InvalidInput`). The result is too big for the number (`NoValue`). For `InvalidInput`, read `field` and `position`, then correct that input. For `NoValue`, use inputs that give a finite result. The exception is an object. See [Errors](#errors).
- **Example:**

  ```perl
  use Math::RiceMath::FluidTwophase qw(two_phase_weber_number);
  printf "%.6f\n", two_phase_weber_number(100, 500, 0.05, 0.07);
  ```

  ```text
  14.285714
  ```

- **Method:** It divides the square of the mass flux times the diameter by surface tension and density.

### `friction_gradient`

- **In plain words:** Tells you the pressure loss for each metre of pipe for one fluid. Use it to get the liquid-only and gas-only values that the two-phase methods need.

- **Call:** `Math::RiceMath::FluidTwophase::friction_gradient(darcy_f, mass_flux, diameter, density)`. The `friction_gradient_f32` partner rounds the inputs to single precision, calculates in single precision and widens the result to a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `darcy_f` | number | none | the Darcy friction factor | More than 0. |
  | `mass_flux` | number | kg/(m² s) | the mass flow for each unit of pipe cross-section | 0 or more. |
  | `diameter` | number | m | the inside diameter of the pipe | More than 0. |
  | `density` | number | kg/m³ | the density of the fluid | More than 0. |

- **Result:** A Perl number. The friction pressure gradient, in Pa/m.
- **Errors:** An input is not finite or is outside the range above (`InvalidInput`). The result is too big for the number (`NoValue`). For `InvalidInput`, read `field` and `position`, then correct that input. For `NoValue`, use inputs that give a finite result. The exception is an object. See [Errors](#errors).
- **Example:**

  ```perl
  use Math::RiceMath::FluidTwophase qw(friction_gradient);
  printf "%.6f\n", friction_gradient(0.02, 100, 0.05, 500);
  ```

  ```text
  4.000000
  ```

- **Method:** It uses the Darcy-Weisbach equation.

### `muller_steinhagen_heck_gradient`

- **In plain words:** Tells you the pressure loss for each metre of pipe for the gas-liquid flow, from the loss of each phase alone and the quality. Use it for a quick estimate over the whole range of the quality.

- **Call:** `Math::RiceMath::FluidTwophase::muller_steinhagen_heck_gradient(x, dp_liquid_only, dp_gas_only)`. The `muller_steinhagen_heck_gradient_f32` partner rounds the inputs to single precision, calculates in single precision and widens the result to a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | none | the quality | From 0 to 1, both included. |
  | `dp_liquid_only` | number | Pa/m | the friction pressure gradient when all the flow is liquid | 0 or more. |
  | `dp_gas_only` | number | the same unit | the friction pressure gradient when all the flow is gas | 0 or more. |

- **Result:** A Perl number. The two-phase friction pressure gradient, in the unit of the inputs.
- **Errors:** An input is not finite or is outside the range above (`InvalidInput`). The result is too big for the number (`NoValue`). For `InvalidInput`, read `field` and `position`, then correct that input. For `NoValue`, use inputs that give a finite result. The exception is an object. See [Errors](#errors).
- **Example:**

  ```perl
  use Math::RiceMath::FluidTwophase qw(muller_steinhagen_heck_gradient);
  printf "%.6f\n", muller_steinhagen_heck_gradient(0.1, 100, 200);
  ```

  ```text
  116.058726
  ```

- **Method:** It uses the interpolation of Muller-Steinhagen and Heck.

### `gronnerud_multiplier`

- **In plain words:** Tells you how many times the two-phase pressure loss is bigger than the loss of the whole flow as liquid. Use it for refrigerant in a pipe.

- **Call:** `Math::RiceMath::FluidTwophase::gronnerud_multiplier(x, phases, mass_flux, diameter, g)`. The `gronnerud_multiplier_f32` partner rounds the inputs to single precision, calculates in single precision and widens the result to a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | none | the quality | From 0 to 1, both included. |
  | `phases` | hash reference | kg/m³ and Pa s | the densities and viscosities of the two phases | All four keys. See [The phases hash](#the-phases-hash). |
  | `mass_flux` | number | kg/(m² s) | the total mass flow for each unit of pipe cross-section | More than 0. |
  | `diameter` | number | m | the inside diameter of the pipe | More than 0. |
  | `g` | number | m/s² | the acceleration of gravity | More than 0. |

- **Result:** A Perl number. The multiplier, no unit.
- **Errors:** An input is not finite or is outside the range above (`InvalidInput`). The result is too big for the number (`NoValue`). For `InvalidInput`, read `field` and `position`, then correct that input. For `NoValue`, use inputs that give a finite result. The exception is an object. See [Errors](#errors).
- **Example:**

  ```perl
  use Math::RiceMath::FluidTwophase qw(gronnerud_multiplier);
  my $phases = { rho_liquid => 1000, rho_gas => 1, mu_liquid => 0.001, mu_gas => 0.000018 };
  printf "%.6f\n", gronnerud_multiplier(0.1, $phases, 100, 0.05, 9.81);
  ```

  ```text
  24.539058
  ```

- **Method:** It uses the correlation of Gronnerud. The function does not check the range of the source data.

### `gronnerud_gradient`

- **In plain words:** Tells you the pressure loss for each metre of pipe for the gas-liquid flow, with the Gronnerud method. Use it for refrigerant when you know the liquid-only loss.

- **Call:** `Math::RiceMath::FluidTwophase::gronnerud_gradient(x, phases, dp_liquid_only, mass_flux, diameter, g)`. The `gronnerud_gradient_f32` partner rounds the inputs to single precision, calculates in single precision and widens the result to a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | none | the quality | From 0 to 1, both included. |
  | `phases` | hash reference | kg/m³ and Pa s | the densities and viscosities of the two phases | All four keys. See [The phases hash](#the-phases-hash). |
  | `dp_liquid_only` | number | Pa/m | the friction pressure gradient when all the flow is liquid | 0 or more. |
  | `mass_flux` | number | kg/(m² s) | the total mass flow for each unit of pipe cross-section | More than 0. |
  | `diameter` | number | m | the inside diameter of the pipe | More than 0. |
  | `g` | number | m/s² | the acceleration of gravity | More than 0. |

- **Result:** A Perl number. The two-phase friction pressure gradient, in the unit of `dp_liquid_only`.
- **Errors:** An input is not finite or is outside the range above (`InvalidInput`). The result is too big for the number (`NoValue`). For `InvalidInput`, read `field` and `position`, then correct that input. For `NoValue`, use inputs that give a finite result. The exception is an object. See [Errors](#errors).
- **Example:**

  ```perl
  use Math::RiceMath::FluidTwophase qw(gronnerud_gradient);
  my $phases = { rho_liquid => 1000, rho_gas => 1, mu_liquid => 0.001, mu_gas => 0.000018 };
  printf "%.6f\n", gronnerud_gradient(0.1, $phases, 100, 100, 0.05, 9.81);
  ```

  ```text
  2453.905850
  ```

- **Method:** It multiplies the liquid-only gradient by the Gronnerud multiplier.


### `void_weighted_density`

- **In plain words:** Tells you the average density of the gas-liquid mixture in a piece of pipe. Use it to find the weight of the contents.

- **Call:** `Math::RiceMath::FluidTwophase::void_weighted_density(alpha, phases)`. The `void_weighted_density_f32` partner rounds the inputs to single precision, calculates in single precision and widens the result to a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `alpha` | number | none | the void fraction | From 0 to 1, both included. |
  | `phases` | hash reference | kg/m³ and Pa s | the densities and viscosities of the two phases | All four keys. See [The phases hash](#the-phases-hash). |

- **Result:** A Perl number. The density, in the density unit of `phases`.
- **Errors:** An input is not finite or is outside the range above (`InvalidInput`). The result is too big for the number (`NoValue`). For `InvalidInput`, read `field` and `position`, then correct that input. For `NoValue`, use inputs that give a finite result. The exception is an object. See [Errors](#errors).
- **Example:**

  ```perl
  use Math::RiceMath::FluidTwophase qw(void_weighted_density);
  my $phases = { rho_liquid => 1000, rho_gas => 1, mu_liquid => 0.001, mu_gas => 0.000018 };
  printf "%.6f\n", void_weighted_density(0.5, $phases);
  ```

  ```text
  500.500000
  ```

- **Method:** It weights the two densities by the area share of each phase.

### `momentum_density`

- **In plain words:** Tells you the density that gives the right momentum (the push) of the flow. Use it for the pressure change that comes from a change of speed.

- **Call:** `Math::RiceMath::FluidTwophase::momentum_density(x, alpha, phases)`. The `momentum_density_f32` partner rounds the inputs to single precision, calculates in single precision and widens the result to a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | none | the quality | From 0 to 1, both included. |
  | `alpha` | number | none | the void fraction | More than 0 and less than 1. |
  | `phases` | hash reference | kg/m³ and Pa s | the densities and viscosities of the two phases | All four keys. See [The phases hash](#the-phases-hash). |

- **Result:** A Perl number. The density, in the density unit of `phases`.
- **Errors:** An input is not finite or is outside the range above (`InvalidInput`). The result is too big for the number (`NoValue`). For `InvalidInput`, read `field` and `position`, then correct that input. For `NoValue`, use inputs that give a finite result. The exception is an object. See [Errors](#errors).
- **Example:**

  ```perl
  use Math::RiceMath::FluidTwophase qw(momentum_density);
  my $phases = { rho_liquid => 1000, rho_gas => 1, mu_liquid => 0.001, mu_gas => 0.000018 };
  printf "%.6f\n", momentum_density(0.1, 0.5, $phases);
  ```

  ```text
  46.253469
  ```

- **Method:** It uses the momentum balance of the separated-flow model.

### `acceleration_pressure_change`

- **In plain words:** Tells you the pressure change that comes from the flow speeding up, for example when liquid boils along the pipe. Add it to the friction and gravity terms.

- **Call:** `Math::RiceMath::FluidTwophase::acceleration_pressure_change(mass_flux, x_in, alpha_in, phases_in, x_out, alpha_out, phases_out)`. The `acceleration_pressure_change_f32` partner rounds the inputs to single precision, calculates in single precision and widens the result to a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `mass_flux` | number | kg/(m² s) | the total mass flow for each unit of pipe cross-section | More than 0. |
  | `x_in` | number | none | the quality at the inlet | From 0 to 1, both included. |
  | `alpha_in` | number | none | the void fraction at the inlet | More than 0 and less than 1. |
  | `phases_in` | hash reference | kg/m³ and Pa s | the phase properties at the inlet | All four keys. See [The phases hash](#the-phases-hash). |
  | `x_out` | number | none | the quality at the outlet | From 0 to 1, both included. |
  | `alpha_out` | number | none | the void fraction at the outlet | More than 0 and less than 1. |
  | `phases_out` | hash reference | kg/m³ and Pa s | the phase properties at the outlet | All four keys. See [The phases hash](#the-phases-hash). |

- **Result:** A Perl number. The pressure change, in Pa.
- **Errors:** An input is not finite or is outside the range above (`InvalidInput`). The result is too big for the number (`NoValue`). For `InvalidInput`, read `field` and `position`, then correct that input. For `NoValue`, use inputs that give a finite result. The exception is an object. See [Errors](#errors).
- **Example:**

  ```perl
  use Math::RiceMath::FluidTwophase qw(acceleration_pressure_change);
  my $phases = { rho_liquid => 1000, rho_gas => 1, mu_liquid => 0.001, mu_gas => 0.000018 };
  printf "%.6f\n", acceleration_pressure_change(100, 0.1, 0.4, $phases, 0.3, 0.6, $phases);
  ```

  ```text
  1248.750000
  ```

- **Method:** It takes the change of the momentum flux between the outlet and the inlet.

### `homogeneous_acceleration_pressure_change`

- **In plain words:** Tells you the pressure change that comes from the flow speeding up, when gas and liquid move at the same speed. Use it for a simple estimate.

- **Call:** `Math::RiceMath::FluidTwophase::homogeneous_acceleration_pressure_change(mass_flux, x_in, phases_in, x_out, phases_out)`. The `homogeneous_acceleration_pressure_change_f32` partner rounds the inputs to single precision, calculates in single precision and widens the result to a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `mass_flux` | number | kg/(m² s) | the total mass flow for each unit of pipe cross-section | More than 0. |
  | `x_in` | number | none | the quality at the inlet | From 0 to 1, both included. |
  | `phases_in` | hash reference | kg/m³ and Pa s | the phase properties at the inlet | All four keys. See [The phases hash](#the-phases-hash). |
  | `x_out` | number | none | the quality at the outlet | From 0 to 1, both included. |
  | `phases_out` | hash reference | kg/m³ and Pa s | the phase properties at the outlet | All four keys. See [The phases hash](#the-phases-hash). |

- **Result:** A Perl number. The pressure change, in Pa.
- **Errors:** An input is not finite or is outside the range above (`InvalidInput`). The result is too big for the number (`NoValue`). For `InvalidInput`, read `field` and `position`, then correct that input. For `NoValue`, use inputs that give a finite result. The exception is an object. See [Errors](#errors).
- **Example:**

  ```perl
  use Math::RiceMath::FluidTwophase qw(homogeneous_acceleration_pressure_change);
  my $phases = { rho_liquid => 1000, rho_gas => 1, mu_liquid => 0.001, mu_gas => 0.000018 };
  printf "%.6f\n", homogeneous_acceleration_pressure_change(100, 0.1, $phases, 0.3, $phases);
  ```

  ```text
  1998.000000
  ```

- **Method:** It takes the change of the momentum flux with the homogeneous density.

### `hydrostatic_gradient`

- **In plain words:** Tells you the pressure change for each metre of pipe that comes from the weight of the fluid. Use it for a pipe that goes up or down.

- **Call:** `Math::RiceMath::FluidTwophase::hydrostatic_gradient(alpha, phases, g, sin_angle)`. The `hydrostatic_gradient_f32` partner rounds the inputs to single precision, calculates in single precision and widens the result to a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `alpha` | number | none | the void fraction | From 0 to 1, both included. |
  | `phases` | hash reference | kg/m³ and Pa s | the densities and viscosities of the two phases | All four keys. See [The phases hash](#the-phases-hash). |
  | `g` | number | m/s² | the acceleration of gravity | More than 0. |
  | `sin_angle` | number | none | the sine of the angle of the pipe above horizontal | From -1 (straight down) to 1 (straight up). |

- **Result:** A Perl number. The pressure gradient, in Pa/m.
- **Errors:** An input is not finite or is outside the range above (`InvalidInput`). The result is too big for the number (`NoValue`). For `InvalidInput`, read `field` and `position`, then correct that input. For `NoValue`, use inputs that give a finite result. The exception is an object. See [Errors](#errors).
- **Example:**

  ```perl
  use Math::RiceMath::FluidTwophase qw(hydrostatic_gradient);
  my $phases = { rho_liquid => 1000, rho_gas => 1, mu_liquid => 0.001, mu_gas => 0.000018 };
  printf "%.6f\n", hydrostatic_gradient(0.5, $phases, 9.81, 1);
  ```

  ```text
  4909.905000
  ```

- **Method:** It multiplies the mixture density by gravity and by the sine of the angle.

### `gas_velocity`

- **In plain words:** Tells you how fast the gas really moves in the pipe. Use it when you know the void fraction.

- **Call:** `Math::RiceMath::FluidTwophase::gas_velocity(x, alpha, phases, mass_flux)`. The `gas_velocity_f32` partner rounds the inputs to single precision, calculates in single precision and widens the result to a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | none | the quality | From 0 to 1, both included. |
  | `alpha` | number | none | the void fraction | More than 0 and less than 1. |
  | `phases` | hash reference | kg/m³ and Pa s | the densities and viscosities of the two phases | All four keys. See [The phases hash](#the-phases-hash). |
  | `mass_flux` | number | kg/(m² s) | the total mass flow for each unit of pipe cross-section | 0 or more. |

- **Result:** A Perl number. The gas speed, in m/s.
- **Errors:** An input is not finite or is outside the range above (`InvalidInput`). The result is too big for the number (`NoValue`). For `InvalidInput`, read `field` and `position`, then correct that input. For `NoValue`, use inputs that give a finite result. The exception is an object. See [Errors](#errors).
- **Example:**

  ```perl
  use Math::RiceMath::FluidTwophase qw(gas_velocity);
  my $phases = { rho_liquid => 1000, rho_gas => 1, mu_liquid => 0.001, mu_gas => 0.000018 };
  printf "%.6f\n", gas_velocity(0.1, 0.5, $phases, 100);
  ```

  ```text
  20.000000
  ```

- **Method:** It divides the gas mass flux by the gas density and by the area share of the gas.

### `liquid_velocity`

- **In plain words:** Tells you how fast the liquid really moves in the pipe. Use it when you know the void fraction.

- **Call:** `Math::RiceMath::FluidTwophase::liquid_velocity(x, alpha, phases, mass_flux)`. The `liquid_velocity_f32` partner rounds the inputs to single precision, calculates in single precision and widens the result to a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | none | the quality | From 0 to 1, both included. |
  | `alpha` | number | none | the void fraction | More than 0 and less than 1. |
  | `phases` | hash reference | kg/m³ and Pa s | the densities and viscosities of the two phases | All four keys. See [The phases hash](#the-phases-hash). |
  | `mass_flux` | number | kg/(m² s) | the total mass flow for each unit of pipe cross-section | 0 or more. |

- **Result:** A Perl number. The liquid speed, in m/s.
- **Errors:** An input is not finite or is outside the range above (`InvalidInput`). The result is too big for the number (`NoValue`). For `InvalidInput`, read `field` and `position`, then correct that input. For `NoValue`, use inputs that give a finite result. The exception is an object. See [Errors](#errors).
- **Example:**

  ```perl
  use Math::RiceMath::FluidTwophase qw(liquid_velocity);
  my $phases = { rho_liquid => 1000, rho_gas => 1, mu_liquid => 0.001, mu_gas => 0.000018 };
  printf "%.6f\n", liquid_velocity(0.1, 0.5, $phases, 100);
  ```

  ```text
  0.180000
  ```

- **Method:** It divides the liquid mass flux by the liquid density and by the area share of the liquid.

### `drift_flux_void_fraction`

- **In plain words:** Tells you how much of the pipe the gas fills, when you know how the gas spreads over the cross-section and how fast it rises through the liquid. Use it when you have values for these two effects.

- **Call:** `Math::RiceMath::FluidTwophase::drift_flux_void_fraction(x, phases, mass_flux, c0, drift_velocity)`. The `drift_flux_void_fraction_f32` partner rounds the inputs to single precision, calculates in single precision and widens the result to a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | none | the quality | From 0 to 1, both included. |
  | `phases` | hash reference | kg/m³ and Pa s | the densities and viscosities of the two phases | All four keys. See [The phases hash](#the-phases-hash). |
  | `mass_flux` | number | kg/(m² s) | the total mass flow for each unit of pipe cross-section | More than 0. |
  | `c0` | number | see meaning | the distribution parameter. It tells how the gas spreads over the cross-section. No unit. 1 or more. | none |
  | `drift_velocity` | number | m/s | the speed at which the gas rises through the liquid | 0 or more. |

- **Result:** A Perl number. The void fraction, no unit, from 0 to 1.
- **Errors:** An input is not finite or is outside the range above (`InvalidInput`). The result is too big for the number (`NoValue`). For `InvalidInput`, read `field` and `position`, then correct that input. For `NoValue`, use inputs that give a finite result. The exception is an object. See [Errors](#errors).
- **Example:**

  ```perl
  use Math::RiceMath::FluidTwophase qw(drift_flux_void_fraction);
  my $phases = { rho_liquid => 1000, rho_gas => 1, mu_liquid => 0.001, mu_gas => 0.000018 };
  printf "%.6f\n", drift_flux_void_fraction(0.1, $phases, 100, 1.2, 0.2);
  ```

  ```text
  0.812480
  ```

- **Method:** It uses the drift-flux relation of Zuber and Findlay.

### `rouhani_axelsson_void_fraction`

- **In plain words:** Tells you the void fraction with a drift-flux estimate that needs no fitted constant from you. Use it when you know the surface tension.

- **Call:** `Math::RiceMath::FluidTwophase::rouhani_axelsson_void_fraction(x, phases, sigma, mass_flux, g)`. The `rouhani_axelsson_void_fraction_f32` partner rounds the inputs to single precision, calculates in single precision and widens the result to a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | none | the quality | From 0 to 1, both included. |
  | `phases` | hash reference | kg/m³ and Pa s | the densities and viscosities of the two phases | All four keys. See [The phases hash](#the-phases-hash). |
  | `sigma` | number | N/m | the surface tension of the liquid | More than 0. |
  | `mass_flux` | number | kg/(m² s) | the total mass flow for each unit of pipe cross-section | More than 0. |
  | `g` | number | m/s² | the acceleration of gravity | More than 0 (9.81 on Earth). |

- **Result:** A Perl number. The void fraction, no unit, from 0 to 1.
- **Errors:** An input is not finite or is outside the range above (`InvalidInput`). The result is too big for the number (`NoValue`). For `InvalidInput`, read `field` and `position`, then correct that input. For `NoValue`, use inputs that give a finite result. The exception is an object. See [Errors](#errors).
- **Example:**

  ```perl
  use Math::RiceMath::FluidTwophase qw(rouhani_axelsson_void_fraction);
  my $phases = { rho_liquid => 1000, rho_gas => 1, mu_liquid => 0.001, mu_gas => 0.000018 };
  printf "%.6f\n", rouhani_axelsson_void_fraction(0.1, $phases, 0.07, 100, 9.81);
  ```

  ```text
  0.880934
  ```

- **Method:** It uses the drift-flux relation with the spread and the drift speed of Rouhani and Axelsson, in the form of Steiner.

### `gregory_scott_void_fraction`

- **In plain words:** Tells you the void fraction with a drift-flux estimate that needs only the quality and the phase properties. Use it for a quick estimate.

- **Call:** `Math::RiceMath::FluidTwophase::gregory_scott_void_fraction(x, phases)`. The `gregory_scott_void_fraction_f32` partner rounds the inputs to single precision, calculates in single precision and widens the result to a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | none | the quality | From 0 to 1, both included. |
  | `phases` | hash reference | kg/m³ and Pa s | the densities and viscosities of the two phases | All four keys. See [The phases hash](#the-phases-hash). |

- **Result:** A Perl number. The void fraction, no unit, from 0 to 1.
- **Errors:** An input is not finite or is outside the range above (`InvalidInput`). The result is too big for the number (`NoValue`). For `InvalidInput`, read `field` and `position`, then correct that input. For `NoValue`, use inputs that give a finite result. The exception is an object. See [Errors](#errors).
- **Example:**

  ```perl
  use Math::RiceMath::FluidTwophase qw(gregory_scott_void_fraction);
  my $phases = { rho_liquid => 1000, rho_gas => 1, mu_liquid => 0.001, mu_gas => 0.000018 };
  printf "%.6f\n", gregory_scott_void_fraction(0.1, $phases);
  ```

  ```text
  0.832841
  ```

- **Method:** It uses the drift-flux relation with a distribution parameter of 1.19 and no drift.

### `nicklin_wilkes_davidson_void_fraction`

- **In plain words:** Tells you the void fraction for a pipe in which the gas moves as big bubbles. You need the pipe diameter.

- **Call:** `Math::RiceMath::FluidTwophase::nicklin_wilkes_davidson_void_fraction(x, phases, mass_flux, diameter, g)`. The `nicklin_wilkes_davidson_void_fraction_f32` partner rounds the inputs to single precision, calculates in single precision and widens the result to a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | none | the quality | From 0 to 1, both included. |
  | `phases` | hash reference | kg/m³ and Pa s | the densities and viscosities of the two phases | All four keys. See [The phases hash](#the-phases-hash). |
  | `mass_flux` | number | kg/(m² s) | the total mass flow for each unit of pipe cross-section | More than 0. |
  | `diameter` | number | m | the inside diameter of the pipe | More than 0. |
  | `g` | number | m/s² | the acceleration of gravity | More than 0. |

- **Result:** A Perl number. The void fraction, no unit, from 0 to 1.
- **Errors:** An input is not finite or is outside the range above (`InvalidInput`). The result is too big for the number (`NoValue`). For `InvalidInput`, read `field` and `position`, then correct that input. For `NoValue`, use inputs that give a finite result. The exception is an object. See [Errors](#errors).
- **Example:**

  ```perl
  use Math::RiceMath::FluidTwophase qw(nicklin_wilkes_davidson_void_fraction);
  my $phases = { rho_liquid => 1000, rho_gas => 1, mu_liquid => 0.001, mu_gas => 0.000018 };
  printf "%.6f\n", nicklin_wilkes_davidson_void_fraction(0.1, $phases, 100, 0.05, 9.81);
  ```

  ```text
  0.809512
  ```

- **Method:** It uses the drift-flux relation with a distribution parameter of 1.2 and a drift speed that comes from the pipe diameter.

### `dix_void_fraction`

- **In plain words:** Tells you the void fraction with a drift-flux estimate in which the spread of the gas depends on the density ratio. Use it for a vertical pipe.

- **Call:** `Math::RiceMath::FluidTwophase::dix_void_fraction(x, phases, sigma, mass_flux, g)`. The `dix_void_fraction_f32` partner rounds the inputs to single precision, calculates in single precision and widens the result to a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | none | the quality | From 0 to 1, both included. |
  | `phases` | hash reference | kg/m³ and Pa s | the densities and viscosities of the two phases | All four keys. See [The phases hash](#the-phases-hash). |
  | `sigma` | number | N/m | the surface tension of the liquid | More than 0. |
  | `mass_flux` | number | kg/(m² s) | the total mass flow for each unit of pipe cross-section | More than 0. |
  | `g` | number | m/s² | the acceleration of gravity | More than 0. |

- **Result:** A Perl number. The void fraction, no unit, from 0 to 1.
- **Errors:** An input is not finite or is outside the range above (`InvalidInput`). The result is too big for the number (`NoValue`). For `InvalidInput`, read `field` and `position`, then correct that input. For `NoValue`, use inputs that give a finite result. The exception is an object. See [Errors](#errors).
- **Example:**

  ```perl
  use Math::RiceMath::FluidTwophase qw(dix_void_fraction);
  my $phases = { rho_liquid => 1000, rho_gas => 1, mu_liquid => 0.001, mu_gas => 0.000018 };
  printf "%.6f\n", dix_void_fraction(0.1, $phases, 0.07, 100, 9.81);
  ```

  ```text
  0.876215
  ```

- **Method:** It uses the drift-flux relation of Dix.

### `rouhani_axelsson_2_void_fraction`

- **In plain words:** Tells you the void fraction with a second form of the Rouhani-Axelsson estimate. This form also uses the pipe diameter. Use it when you know the diameter.

- **Call:** `Math::RiceMath::FluidTwophase::rouhani_axelsson_2_void_fraction(x, phases, sigma, mass_flux, diameter, g)`. The `rouhani_axelsson_2_void_fraction_f32` partner rounds the inputs to single precision, calculates in single precision and widens the result to a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | none | the quality | From 0 to 1, both included. |
  | `phases` | hash reference | kg/m³ and Pa s | the densities and viscosities of the two phases | All four keys. See [The phases hash](#the-phases-hash). |
  | `sigma` | number | N/m | the surface tension of the liquid | More than 0. |
  | `mass_flux` | number | kg/(m² s) | the total mass flow for each unit of pipe cross-section | More than 0. |
  | `diameter` | number | m | the inside diameter of the pipe | More than 0. |
  | `g` | number | m/s² | the acceleration of gravity | More than 0. |

- **Result:** A Perl number. The void fraction, no unit, from 0 to 1.
- **Errors:** An input is not finite or is outside the range above (`InvalidInput`). The result is too big for the number (`NoValue`). For `InvalidInput`, read `field` and `position`, then correct that input. For `NoValue`, use inputs that give a finite result. The exception is an object. See [Errors](#errors).
- **Example:**

  ```perl
  use Math::RiceMath::FluidTwophase qw(rouhani_axelsson_2_void_fraction);
  my $phases = { rho_liquid => 1000, rho_gas => 1, mu_liquid => 0.001, mu_gas => 0.000018 };
  printf "%.6f\n", rouhani_axelsson_2_void_fraction(0.1, $phases, 0.07, 100, 0.05, 9.81);
  ```

  ```text
  0.663644
  ```

- **Method:** It uses the drift-flux relation of Rouhani and Axelsson, form II.

### `zivi_void_fraction`

- **In plain words:** Tells you the void fraction with a simple guess for how much faster the gas moves. The guess uses only the densities. Use it for a quick estimate.

- **Call:** `Math::RiceMath::FluidTwophase::zivi_void_fraction(x, phases)`. The `zivi_void_fraction_f32` partner rounds the inputs to single precision, calculates in single precision and widens the result to a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | none | the quality | From 0 to 1, both included. |
  | `phases` | hash reference | kg/m³ and Pa s | the densities and viscosities of the two phases | All four keys. See [The phases hash](#the-phases-hash). |

- **Result:** A Perl number. The void fraction, no unit, from 0 to 1.
- **Errors:** An input is not finite or is outside the range above (`InvalidInput`). The result is too big for the number (`NoValue`). For `InvalidInput`, read `field` and `position`, then correct that input. For `NoValue`, use inputs that give a finite result. The exception is an object. See [Errors](#errors).
- **Example:**

  ```perl
  use Math::RiceMath::FluidTwophase qw(zivi_void_fraction);
  my $phases = { rho_liquid => 1000, rho_gas => 1, mu_liquid => 0.001, mu_gas => 0.000018 };
  printf "%.6f\n", zivi_void_fraction(0.1, $phases);
  ```

  ```text
  0.917431
  ```

- **Method:** It uses the slip ratio of Zivi, the cube root of the density ratio.

### `chisholm_void_fraction`

- **In plain words:** Tells you the void fraction with a guess for the speed difference that also depends on the quality. Use it when you want a result that goes to the right limits at quality 0 and 1.

- **Call:** `Math::RiceMath::FluidTwophase::chisholm_void_fraction(x, phases)`. The `chisholm_void_fraction_f32` partner rounds the inputs to single precision, calculates in single precision and widens the result to a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | none | the quality | From 0 to 1, both included. |
  | `phases` | hash reference | kg/m³ and Pa s | the densities and viscosities of the two phases | All four keys. See [The phases hash](#the-phases-hash). |

- **Result:** A Perl number. The void fraction, no unit, from 0 to 1.
- **Errors:** An input is not finite or is outside the range above (`InvalidInput`). The result is too big for the number (`NoValue`). For `InvalidInput`, read `field` and `position`, then correct that input. For `NoValue`, use inputs that give a finite result. The exception is an object. See [Errors](#errors).
- **Example:**

  ```perl
  use Math::RiceMath::FluidTwophase qw(chisholm_void_fraction);
  my $phases = { rho_liquid => 1000, rho_gas => 1, mu_liquid => 0.001, mu_gas => 0.000018 };
  printf "%.6f\n", chisholm_void_fraction(0.1, $phases);
  ```

  ```text
  0.917091
  ```

- **Method:** It uses the slip ratio of Chisholm, which depends on the quality and the density ratio.

### `smith_void_fraction`

- **In plain words:** Tells you the void fraction with a model in which part of the liquid moves with the gas. Use it for a comparison with other estimates.

- **Call:** `Math::RiceMath::FluidTwophase::smith_void_fraction(x, phases)`. The `smith_void_fraction_f32` partner rounds the inputs to single precision, calculates in single precision and widens the result to a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | none | the quality | From 0 to 1, both included. |
  | `phases` | hash reference | kg/m³ and Pa s | the densities and viscosities of the two phases | All four keys. See [The phases hash](#the-phases-hash). |

- **Result:** A Perl number. The void fraction, no unit, from 0 to 1.
- **Errors:** An input is not finite or is outside the range above (`InvalidInput`). The result is too big for the number (`NoValue`). For `InvalidInput`, read `field` and `position`, then correct that input. For `NoValue`, use inputs that give a finite result. The exception is an object. See [Errors](#errors).
- **Example:**

  ```perl
  use Math::RiceMath::FluidTwophase qw(smith_void_fraction);
  my $phases = { rho_liquid => 1000, rho_gas => 1, mu_liquid => 0.001, mu_gas => 0.000018 };
  printf "%.6f\n", smith_void_fraction(0.1, $phases);
  ```

  ```text
  0.923053
  ```

- **Method:** It uses the slip ratio of Smith, with the constant `SMITH_K` (0.4).

### `armand_void_fraction`

- **In plain words:** Tells you the void fraction as a fixed share of the well mixed value. Use it for a quick estimate that is lower than the well mixed one.

- **Call:** `Math::RiceMath::FluidTwophase::armand_void_fraction(x, phases)`. The `armand_void_fraction_f32` partner rounds the inputs to single precision, calculates in single precision and widens the result to a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | none | the quality | From 0 to 1, both included. |
  | `phases` | hash reference | kg/m³ and Pa s | the densities and viscosities of the two phases | All four keys. See [The phases hash](#the-phases-hash). |

- **Result:** A Perl number. The void fraction, no unit, from 0 to 1.
- **Errors:** An input is not finite or is outside the range above (`InvalidInput`). The result is too big for the number (`NoValue`). For `InvalidInput`, read `field` and `position`, then correct that input. For `NoValue`, use inputs that give a finite result. The exception is an object. See [Errors](#errors).
- **Example:**

  ```perl
  use Math::RiceMath::FluidTwophase qw(armand_void_fraction);
  my $phases = { rho_liquid => 1000, rho_gas => 1, mu_liquid => 0.001, mu_gas => 0.000018 };
  printf "%.6f\n", armand_void_fraction(0.1, $phases);
  ```

  ```text
  0.825570
  ```

- **Method:** It multiplies the homogeneous void fraction by 0.833.

### `lockhart_martinelli_void_fraction`

- **In plain words:** Tells you the void fraction from the Lockhart-Martinelli parameter, which compares the liquid and the gas. Use it when you already work with the Lockhart-Martinelli method.

- **Call:** `Math::RiceMath::FluidTwophase::lockhart_martinelli_void_fraction(x, phases)`. The `lockhart_martinelli_void_fraction_f32` partner rounds the inputs to single precision, calculates in single precision and widens the result to a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | none | the quality | From 0 to 1, both included. |
  | `phases` | hash reference | kg/m³ and Pa s | the densities and viscosities of the two phases | All four keys. See [The phases hash](#the-phases-hash). |

- **Result:** A Perl number. The void fraction, no unit, from 0 to 1.
- **Errors:** An input is not finite or is outside the range above (`InvalidInput`). The result is too big for the number, for example at quality 0 (`NoValue`). For `InvalidInput`, read `field` and `position`, then correct that input. For `NoValue`, use inputs that give a finite result. The exception is an object. See [Errors](#errors).
- **Example:**

  ```perl
  use Math::RiceMath::FluidTwophase qw(lockhart_martinelli_void_fraction);
  my $phases = { rho_liquid => 1000, rho_gas => 1, mu_liquid => 0.001, mu_gas => 0.000018 };
  printf "%.6f\n", lockhart_martinelli_void_fraction(0.1, $phases);
  ```

  ```text
  0.884521
  ```

- **Method:** It uses a power-law fit of the Lockhart-Martinelli parameter.

### `fauske_void_fraction`

- **In plain words:** Tells you the void fraction with a simple guess for the speed difference. The guess uses the square root of the density ratio. Use it for a quick estimate.

- **Call:** `Math::RiceMath::FluidTwophase::fauske_void_fraction(x, phases)`. The `fauske_void_fraction_f32` partner rounds the inputs to single precision, calculates in single precision and widens the result to a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | none | the quality | From 0 to 1, both included. |
  | `phases` | hash reference | kg/m³ and Pa s | the densities and viscosities of the two phases | All four keys. See [The phases hash](#the-phases-hash). |

- **Result:** A Perl number. The void fraction, no unit, from 0 to 1.
- **Errors:** An input is not finite or is outside the range above (`InvalidInput`). The result is too big for the number (`NoValue`). For `InvalidInput`, read `field` and `position`, then correct that input. For `NoValue`, use inputs that give a finite result. The exception is an object. See [Errors](#errors).
- **Example:**

  ```perl
  use Math::RiceMath::FluidTwophase qw(fauske_void_fraction);
  my $phases = { rho_liquid => 1000, rho_gas => 1, mu_liquid => 0.001, mu_gas => 0.000018 };
  printf "%.6f\n", fauske_void_fraction(0.1, $phases);
  ```

  ```text
  0.778449
  ```

- **Method:** It uses the slip ratio of Fauske, the square root of the density ratio.

### `huq_loth_void_fraction`

- **In plain words:** Tells you the void fraction with a formula that uses only the quality and the density ratio. Use it when you do not know the speeds.

- **Call:** `Math::RiceMath::FluidTwophase::huq_loth_void_fraction(x, phases)`. The `huq_loth_void_fraction_f32` partner rounds the inputs to single precision, calculates in single precision and widens the result to a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | none | the quality | From 0 to 1, both included. |
  | `phases` | hash reference | kg/m³ and Pa s | the densities and viscosities of the two phases | All four keys. See [The phases hash](#the-phases-hash). |

- **Result:** A Perl number. The void fraction, no unit, from 0 to 1.
- **Errors:** An input is not finite or is outside the range above (`InvalidInput`). The result is too big for the number (`NoValue`). For `InvalidInput`, read `field` and `position`, then correct that input. For `NoValue`, use inputs that give a finite result. The exception is an object. See [Errors](#errors).
- **Example:**

  ```perl
  use Math::RiceMath::FluidTwophase qw(huq_loth_void_fraction);
  my $phases = { rho_liquid => 1000, rho_gas => 1, mu_liquid => 0.001, mu_gas => 0.000018 };
  printf "%.6f\n", huq_loth_void_fraction(0.1, $phases);
  ```

  ```text
  0.918143
  ```

- **Method:** It uses the formula of Huq and Loth.

### `baroczy_void_fraction`

- **In plain words:** Tells you the void fraction from the quality, the densities and the viscosities. Use it when the viscosity of the liquid is important.

- **Call:** `Math::RiceMath::FluidTwophase::baroczy_void_fraction(x, phases)`. The `baroczy_void_fraction_f32` partner rounds the inputs to single precision, calculates in single precision and widens the result to a Perl number.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | number | none | the quality | From 0 to 1, both included. |
  | `phases` | hash reference | kg/m³ and Pa s | the densities and viscosities of the two phases | All four keys. See [The phases hash](#the-phases-hash). |

- **Result:** A Perl number. The void fraction, no unit, from 0 to 1.
- **Errors:** An input is not finite or is outside the range above (`InvalidInput`). The result is too big for the number, for example at quality 0 (`NoValue`). For `InvalidInput`, read `field` and `position`, then correct that input. For `NoValue`, use inputs that give a finite result. The exception is an object. See [Errors](#errors).
- **Example:**

  ```perl
  use Math::RiceMath::FluidTwophase qw(baroczy_void_fraction);
  my $phases = { rho_liquid => 1000, rho_gas => 1, mu_liquid => 0.001, mu_gas => 0.000018 };
  printf "%.6f\n", baroczy_void_fraction(0.1, $phases);
  ```

  ```text
  0.912283
  ```

- **Method:** It uses the power-law formula of Baroczy.

