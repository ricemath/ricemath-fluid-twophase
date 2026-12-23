# ricemath-fluid-twophase

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/pages/under-construction.md#vb)

## In plain words

This library estimates how much space gas takes up, how fast gas and liquid move, and how much pressure they lose as they flow together through a pipe.
You supply the fluid properties and facts about the flow.

Steam and water in a boiler tube are one example.
Air and water in a pipe are another.
These estimates help engineers choose pumps and pipe sizes.
The library returns a number or an error.
An error can name an incorrect input or report that no finite result is available.

**What you can do with it:**

- Estimate the share of the pipe area filled by gas, called the <abbr title="Void fraction is the share of the pipe cross-section filled by gas.">void fraction</abbr>, with [`homogeneous_void_fraction`](#homogeneous_void_fraction).
- Estimate each fluid's speed with [`gas_velocity`](#gas_velocity) and [`liquid_velocity`](#liquid_velocity).
- Estimate pressure loss per metre, called a <abbr title="A pressure gradient is the change in pressure per unit length along the pipe.">pressure gradient</abbr>, with [`lockhart_martinelli_gradient`](#lockhart_martinelli_gradient).
- Estimate the mass in a given mixture volume with [`homogeneous_density`](#homogeneous_density), using <abbr title="Density is mass per unit volume.">density</abbr> for a model in which both fluids move at one speed.
- Estimate the gas share of the mass flow, called <abbr title="Quality is the mass flow of gas divided by the total mass flow.">quality</abbr>, from heat-content inputs with [`equilibrium_quality`](#equilibrium_quality).
- Compare equal-speed and unequal-speed estimates with [`homogeneous_void_fraction`](#homogeneous_void_fraction) and [`zivi_void_fraction`](#zivi_void_fraction).

**Who uses it:**

- Mechanical engineers estimate pressure loss when they choose pumps and pipe sizes for gas-liquid systems.
- Chemical engineers estimate how much gas occupies a process pipe.
- Energy engineers estimate steam and water speeds in boiler tubes.
- Engineering students compare models against measurements from an air-water experiment.

**Main topics:**

- [Two-phase flow](https://en.wikipedia.org/wiki/Two-phase_flow): gas and liquid move through the same pipe.
- <abbr title="A homogeneous model treats gas and liquid as one mixture moving at one speed.">Homogeneous models</abbr>: both fluids move at one speed in a simplified mixture.
- <abbr title="Void fraction is the share of the pipe cross-section filled by gas.">Void fraction</abbr>: the gas occupies a share of the pipe area.
- <abbr title="A drift-flux model combines the average flow with extra gas motion relative to it.">Drift-flux models</abbr>: gas can move relative to the average flow.
- [Flow quantities](https://en.wikipedia.org/wiki/Superficial_velocity): a <abbr title="Superficial velocity is the speed one phase would have if it alone filled the whole pipe area.">superficial velocity</abbr> expresses one fluid's flow using the whole pipe area.
- [Frictional pressure loss](https://en.wikipedia.org/wiki/Pressure_drop): resistance to flow reduces pressure along a pipe.
- [Separated flow](https://en.wikipedia.org/wiki/Two-phase_flow): each fluid has its own speed, which affects weight and changes in motion.
- [Batch calculations](https://en.wikipedia.org/wiki/Array_programming): one call applies the same calculation to a list of inputs.

**Worked example: a little gas by mass can fill most of the pipe.**

Use illustrative water and air properties: liquid density 1000 kg/m³ and gas density 1 kg/m³.
Their <abbr title="Dynamic viscosity measures a fluid's resistance to shearing motion.">dynamic viscosities</abbr> are 0.001 Pa s and 0.000018 Pa s.
Create these inputs with [`Phases::new`](#phasesnew).
Let air carry 1 percent of the mass flow, so `x = 0.01`.
Assume that air and water move at the same speed, the <abbr title="The homogeneous model treats gas and liquid as one mixture moving at one speed.">homogeneous model</abbr>.
Call `homogeneous_void_fraction(0.01, phases)`.
The implementation gives `10 / (10 + 0.99) = 0.9099181073703367`, or about **0.91**.
The air fills about **91 percent** of the pipe area although it carries only 1 percent of the mass flow.
The densities and the equal-speed assumption determine this result.
A different speed assumption can give a different area share.

![Two equal-speed streams with 1 percent gas by mass and about 91 percent gas by area.](../images/mass-and-area.svg)

The drawing uses the example above; illustration, not to scale.
The text and calculation give the same information if pictures are unavailable.
Wikipedia links on this page are optional reading aids.
They are not sources for the library's formulas.

## Words to know

- **[Two-phase flow](https://en.wikipedia.org/wiki/Two-phase_flow):** a flow in which a gas and a liquid move together.
- **[Phase](https://en.wikipedia.org/wiki/Phase_(matter)):** one of the two parts, liquid or gas.
- **[Quality (`x`)](https://en.wikipedia.org/wiki/Vapor_quality):** the share of the mass flow that is gas. It goes from 0 (all liquid) to 1 (all gas).
- **Void fraction (`alpha`):** the share of the pipe cross-section that the gas fills.
- **[Slip ratio](https://en.wikipedia.org/wiki/Slip_ratio_(gas%E2%80%93liquid_flow)):** the gas speed divided by the liquid speed. A value of 1 means that both move at the same speed.
- **Homogeneous model:** a model that treats the mixture as one fluid with one speed.
- **Separated-flow model:** a [two-phase flow](https://en.wikipedia.org/wiki/Two-phase_flow) model in which each phase has its own speed.
- **[Mass flow rate](https://en.wikipedia.org/wiki/Mass_flow_rate):** the mass that passes a position each second. The unit is kg/s.
- **[Mass flux](https://en.wikipedia.org/wiki/Mass_flux):** the mass that flows each second through one square metre of the pipe cross-section. The unit is kg/(m² s).
- **[Superficial velocity](https://en.wikipedia.org/wiki/Superficial_velocity):** the speed that one phase would have if it filled the whole pipe alone.
- **Drift-flux model:** a model that combines average flow with extra gas motion relative to it. Gas can rise through liquid because it is lighter.
- **[Pressure gradient](https://en.wikipedia.org/wiki/Pressure_gradient):** the pressure change for each metre of pipe. Friction functions return the pressure loss per metre, in Pa/m.
- **Multiplier:** a number that scales a reference pressure loss to estimate the two-phase loss. Check whether the reference uses each phase's own mass flow or the whole mass flow.
- **Martinelli parameter:** a number that compares liquid and gas contributions in the [Lockhart-Martinelli method](https://en.wikipedia.org/wiki/Lockhart%E2%80%93Martinelli_parameter). `martinelli_parameter` uses pressure gradients; `lockhart_martinelli_xtt` uses quality and fluid properties.
- **[Density](https://en.wikipedia.org/wiki/Density):** the mass of one cubic metre of a fluid. The unit is kg/m³.
- **[Dynamic viscosity](https://en.wikipedia.org/wiki/Viscosity):** how much a fluid resists shearing motion. The unit is Pa s.
- **[Surface tension](https://en.wikipedia.org/wiki/Surface_tension):** force per unit length along the surface of a liquid. The unit is N/m.
- **[Specific enthalpy](https://en.wikipedia.org/wiki/Enthalpy):** a fluid's internal energy plus its pressure-volume contribution, per kilogram. It is often described as heat content. The unit is J/kg.
- **[Froude number](https://en.wikipedia.org/wiki/Froude_number):** a number that compares the flow's motion to the effect of gravity.
- **[Weber number](https://en.wikipedia.org/wiki/Weber_number):** a number that compares the flow's motion to the effect of surface tension.
- **[Darcy friction factor](https://en.wikipedia.org/wiki/Darcy_friction_factor_formulae):** a number that describes pipe friction. Supply it to the library; do not substitute the Fanning factor.
- **[Correlation](https://en.wikipedia.org/wiki/Empirical_relationship):** a formula used to estimate a quantity by matching observed behaviour. Different correlations need different inputs and assumptions.
- **[Hydrostatic pressure](https://en.wikipedia.org/wiki/Hydrostatics):** pressure caused by the weight of fluid. Pipe slope determines its contribution along a pipe.
- **[Momentum](https://en.wikipedia.org/wiki/Momentum):** mass times velocity. The library uses a momentum density to describe unequal phase speeds.
- **[Acceleration](https://en.wikipedia.org/wiki/Acceleration):** a change in velocity. The pressure-change functions compare inlet and outlet flow states.
- **[Batch](https://en.wikipedia.org/wiki/Array_programming):** a list of calculations performed by one call. Batch functions write results into a caller-supplied list.
- **[SI units](https://en.wikipedia.org/wiki/International_System_of_Units):** the metre, kilogram, second and related units used on this page.
- **Number type (`f32` or `f64`):** a [floating-point](https://en.wikipedia.org/wiki/Floating-point_arithmetic) representation with 32 or 64 bits. The latter usually retains more digits.
- **Error:** a function can return an `Error` instead of a result. `Error::InvalidInput` names an input that is wrong. `Error::NoValue` means that no finite result is available for the requested calculation.

All functions use one consistent set of units that you choose.
This page uses SI units.
The functions work with `f32` and `f64` numbers.
Most functions take a `phases` value.
It holds the density and viscosity of the liquid and of the gas.
Make it once with `Phases::new`.

## How the parts fit together

- **Prepare the fluid properties.** Call [`Phases::new`](#phasesnew) once with both densities and dynamic viscosities. The library takes these properties as inputs; it does not look them up.
- **Find the gas mass share.** Supply measured quality `x`, or calculate it with [`equilibrium_quality`](#equilibrium_quality) from the mixture and phase enthalpies. This calculation can return a value outside 0 to 1; functions that require quality in that interval reject such a value.
- **Choose one model for gas area share.** Use [`homogeneous_void_fraction`](#homogeneous_void_fraction) for equal speeds. Use [`slip_void_fraction`](#slip_void_fraction) for a known slip ratio. With no known ratio, compare [slip correlations](#void-fraction-from-a-slip-correlation), such as Zivi or Smith. These are alternatives, not steps to apply in series.
- **Get one property for the equal-speed mixture.** [`homogeneous_density`](#homogeneous_density) and [`mcadams_viscosity`](#mcadams_viscosity) take `x` and `phases` directly. They return mixture density and viscosity without a separate void-fraction call.
- **Include relative gas motion when needed.** [`drift_flux_void_fraction`](#drift_flux_void_fraction) takes mass flux, a flow distribution coefficient and a drift velocity. The coefficient describes how unevenly gas and speed are distributed across the pipe. Drift velocity is extra gas motion relative to the average flow. The [named drift-flux correlations](#void-fraction-from-the-drift-flux-model) estimate the area share from their listed inputs instead.
- **Use the area share in other calculations.** Pass `alpha`, `x`, `phases` and mass flux to [`gas_velocity`](#gas_velocity) and [`liquid_velocity`](#liquid_velocity) for actual speeds. Pass `alpha` and `phases` to [`void_weighted_density`](#void_weighted_density) for mixture mass per volume. [`hydrostatic_gradient`](#hydrostatic_gradient) also needs gravity and pipe slope. [`momentum_density`](#momentum_density) uses both `x` and `alpha` to account for unequal speeds.
- **Recover an input when a measurement is available.** [`slip_quality`](#slip_quality) recovers `x` from `alpha` and slip ratio. [`slip_ratio`](#slip_ratio) recovers the ratio from `x` and `alpha` inside their endpoint limits. [`drift_flux_quality`](#drift_flux_quality) is the inverse of the general drift-flux relation with the same model inputs. The [superficial velocity functions](#flow-quantities) need `x` and mass flux but no `alpha`; their speeds use the whole pipe area.
- **Build a friction estimate with the correct reference flow.** Supply Darcy friction factors from outside this library. Call [`friction_gradient`](#friction_gradient) for liquid at mass flux `G * (1 - x)` and gas at `G * x`. Pass those two gradients to [`lockhart_martinelli_gradient`](#lockhart_martinelli_gradient) with the chosen Chisholm coefficient. Alternatively, [`martinelli_parameter`](#martinelli_parameter) feeds the Chisholm multiplier functions, which scale the corresponding phase gradient.
- **Distinguish the two Martinelli inputs.** [`lockhart_martinelli_xtt`](#lockhart_martinelli_xtt) estimates the parameter from quality and fluid properties for turbulent liquid and gas. Turbulent means the motion contains irregular swirls. [`martinelli_parameter`](#martinelli_parameter) instead uses the two supplied phase gradients. Do not assume that the two calculations give the same number.
- **Compare other friction methods.** Compute liquid-only and gas-only gradients with the whole mass flux `G` for each fluid. These feed [`muller_steinhagen_heck_gradient`](#muller_steinhagen_heck_gradient) or [`chisholm_b_gradient`](#chisholm_b_gradient). [`friedel_multiplier`](#friedel_multiplier) scales the liquid-only gradient and needs its own listed inputs. [`gronnerud_gradient`](#gronnerud_gradient) takes the liquid-only gradient directly. Froude and Weber helpers describe the relative effects of gravity and surface tension; they are not required preliminary calls to Friedel.
- **Compare inlet and outlet motion.** [`acceleration_pressure_change`](#acceleration_pressure_change) takes quality, void fraction and phase properties at both ends, plus mass flux. Use [`homogeneous_acceleration_pressure_change`](#homogeneous_acceleration_pressure_change) as an equal-speed alternative. Friction, fluid weight and acceleration describe different pressure contributions; keep their units and direction conventions consistent.
- **Repeat the simple mixture calculations.** The [batch functions](#homogeneous_void_fraction_batch) apply the homogeneous or specified-slip calculations to lists of qualities. Supply output storage and use [`batch_kernel`](#batch_kernel) to inspect the available calculation backend.

![Call map: fluid properties and quality feed a chosen gas-area model; its area share feeds speeds, density and fluid weight. Friction has a separate reference-flow route.](../images/function-routes.svg)

The arrows show useful call sequences, not a required sequence for every calculation; illustration, not to scale.
The bullets above give all inputs and alternatives without the picture.

## Phases and the homogeneous model

These functions describe the two phases and the simplest model. In this model, gas and liquid move at the same speed.

### `Phases::new`

**In plain words:** Packs the density and the viscosity of the liquid and of the gas into one checked value. You make it once and pass it to most other functions. Those functions then do not check these four numbers again.

**Inputs:**
- `rho_liquid`: the density of the liquid, in kg/m³. More than 0.
- `rho_gas`: the density of the gas, in kg/m³. More than 0 and less than `rho_liquid`.
- `mu_liquid`: the dynamic viscosity of the liquid, in Pa s. More than 0.
- `mu_gas`: the dynamic viscosity of the gas, in Pa s. More than 0 and not more than `mu_liquid`.

**Result:** A `Phases` value. The methods `rho_liquid()`, `rho_gas()`, `mu_liquid()` and `mu_gas()` give the four numbers back.

**It fails when:** A number is not finite or is 0 or less (`Error::InvalidInput`). The gas density is not less than the liquid density. The gas viscosity is more than the liquid viscosity.

**Method:** It checks each number and stores it without change.

### `slip_void_fraction`

**In plain words:** Tells you how much of the pipe cross-section the gas fills, when you know the quality and how much faster the gas moves than the liquid. Use it when you have a measured or chosen slip ratio.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.
- `slip`: the slip ratio, no unit. More than 0.

**Result:** The void fraction, no unit, from 0 to 1.

**It fails when:** An input is not finite or is outside the range above (`Error::InvalidInput`, with the name of the first bad input). The result is too big for the number type (`Error::NoValue`).

**Method:** It balances the mass flow of each phase with the area that each phase fills.

### `homogeneous_void_fraction`

**In plain words:** Tells you how much of the pipe cross-section the gas fills, when gas and liquid move at the same speed. Use it for a first estimate, or for a well mixed flow.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.

**Result:** The void fraction, no unit, from 0 to 1.

**It fails when:** An input is not finite or is outside the range above (`Error::InvalidInput`). The result is too big for the number type (`Error::NoValue`).

**Method:** It is the slip formula with a slip ratio of 1.

### `homogeneous_density`

**In plain words:** Tells you the density of the gas-liquid mixture, when gas and liquid move at the same speed. Use it when you need the weight of the mixture in the pipe.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.

**Result:** The mixture density, in the density unit of `phases` (for example kg/m³).

**It fails when:** An input is not finite or is outside the range above (`Error::InvalidInput`). The result is too big for the number type (`Error::NoValue`).

**Method:** It adds the volume of the gas and the volume of the liquid for one kilogram of mixture.

### `mcadams_viscosity`

**In plain words:** Tells you the viscosity of the gas-liquid mixture, when you treat it as one fluid. Use it when you need one viscosity for the whole flow.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.

**Result:** The mixture viscosity, in the viscosity unit of `phases` (for example Pa s).

**It fails when:** An input is not finite or is outside the range above (`Error::InvalidInput`). The result is too big for the number type (`Error::NoValue`).

**Method:** It uses the average of McAdams, which weights the viscosities by the mass shares.

### `lockhart_martinelli_xtt`

**In plain words:** Tells you how much the liquid dominates the flow, as one number. A small number means mostly gas. A large number means mostly liquid. Use it with the Lockhart-Martinelli methods, when both phases flow fast and in a rough, swirling way (turbulent).

**Inputs:**
- `x`: the quality, no unit. More than 0 and not more than 1.
- `phases`: the densities and viscosities of the two phases.

**Result:** The Lockhart-Martinelli parameter `Xtt`, no unit.

**It fails when:** An input is not finite or is outside the range above (`Error::InvalidInput`). The quality is 0, or the result is too big for the number type (`Error::NoValue`).

**Method:** It uses the power-law form of Lockhart and Martinelli for turbulent liquid and turbulent gas.

## Void fraction from a slip correlation

Each function here estimates the void fraction from the quality and the phase properties alone. They differ in the experiments that they match. All of them take `x` (the quality, no unit, from 0 to 1) and `phases`.

### `zivi_void_fraction`

**In plain words:** Tells you the void fraction with a simple guess for how much faster the gas moves. The guess uses only the densities. Use it for a quick estimate.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.

**Result:** The void fraction, no unit, from 0 to 1.

**It fails when:** An input is not finite or is outside the range above (`Error::InvalidInput`). The result is too big for the number type (`Error::NoValue`).

**Method:** It uses the slip ratio of Zivi, the cube root of the density ratio.

### `chisholm_void_fraction`

**In plain words:** Tells you the void fraction with a guess for the speed difference that also depends on the quality. Use it when you want a result that goes to the right limits at quality 0 and 1.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.

**Result:** The void fraction, no unit, from 0 to 1.

**It fails when:** An input is not finite or is outside the range above (`Error::InvalidInput`). The result is too big for the number type (`Error::NoValue`).

**Method:** It uses the slip ratio of Chisholm, which depends on the quality and the density ratio.

### `smith_void_fraction`

**In plain words:** Tells you the void fraction with a model in which part of the liquid moves with the gas. Use it for a comparison with other estimates.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.

**Result:** The void fraction, no unit, from 0 to 1.

**It fails when:** An input is not finite or is outside the range above (`Error::InvalidInput`). The result is too big for the number type (`Error::NoValue`).

**Method:** It uses the slip ratio of Smith, with the constant `SMITH_K` (0.4).

### `armand_void_fraction`

**In plain words:** Tells you the void fraction as a fixed share of the well mixed value. Use it for a quick estimate that is lower than the well mixed one.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.

**Result:** The void fraction, no unit, from 0 to 1.

**It fails when:** An input is not finite or is outside the range above (`Error::InvalidInput`). The result is too big for the number type (`Error::NoValue`).

**Method:** It multiplies the homogeneous void fraction by 0.833.

### `lockhart_martinelli_void_fraction`

**In plain words:** Tells you the void fraction from the Lockhart-Martinelli parameter, which compares the liquid and the gas. Use it when you already work with the Lockhart-Martinelli method.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.

**Result:** The void fraction, no unit, from 0 to 1.

**It fails when:** An input is not finite or is outside the range above (`Error::InvalidInput`). The result is too big for the number type, for example at quality 0 (`Error::NoValue`).

**Method:** It uses a power-law fit of the Lockhart-Martinelli parameter.

### `fauske_void_fraction`

**In plain words:** Tells you the void fraction with a simple guess for the speed difference. The guess uses the square root of the density ratio. Use it for a quick estimate.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.

**Result:** The void fraction, no unit, from 0 to 1.

**It fails when:** An input is not finite or is outside the range above (`Error::InvalidInput`). The result is too big for the number type (`Error::NoValue`).

**Method:** It uses the slip ratio of Fauske, the square root of the density ratio.

### `huq_loth_void_fraction`

**In plain words:** Tells you the void fraction with a formula that uses only the quality and the density ratio. Use it when you do not know the speeds.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.

**Result:** The void fraction, no unit, from 0 to 1.

**It fails when:** An input is not finite or is outside the range above (`Error::InvalidInput`). The result is too big for the number type (`Error::NoValue`).

**Method:** It uses the formula of Huq and Loth.

### `baroczy_void_fraction`

**In plain words:** Tells you the void fraction from the quality, the densities and the viscosities. Use it when the viscosity of the liquid is important.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.

**Result:** The void fraction, no unit, from 0 to 1.

**It fails when:** An input is not finite or is outside the range above (`Error::InvalidInput`). The result is too big for the number type, for example at quality 0 (`Error::NoValue`).

**Method:** It uses the power-law formula of Baroczy.

## Void fraction from the drift-flux model

The drift-flux model says that the gas moves with the average flow, and that it also drifts upward because it is light. These functions use that idea.

### `drift_flux_void_fraction`

**In plain words:** Tells you how much of the pipe the gas fills, when you know how the gas spreads over the cross-section and how fast it rises through the liquid. Use it when you have values for these two effects.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.
- `c0`: the distribution parameter. It tells how the gas spreads over the cross-section. No unit. 1 or more.
- `drift_velocity`: the speed at which the gas rises through the liquid, in m/s. 0 or more.

**Result:** The void fraction, no unit, from 0 to 1.

**It fails when:** An input is not finite or is outside the range above (`Error::InvalidInput`). The result is too big for the number type (`Error::NoValue`).

**Method:** It uses the drift-flux relation of Zuber and Findlay.

### `rouhani_axelsson_void_fraction`

**In plain words:** Tells you the void fraction with a drift-flux estimate that needs no fitted constant from you. Use it when you know the surface tension.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.
- `sigma`: the surface tension of the liquid, in N/m. More than 0.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.
- `g`: the acceleration of gravity, in m/s². More than 0 (9.81 on Earth).

**Result:** The void fraction, no unit, from 0 to 1.

**It fails when:** An input is not finite or is outside the range above (`Error::InvalidInput`). The result is too big for the number type (`Error::NoValue`).

**Method:** It uses the drift-flux relation with the spread and the drift speed of Rouhani and Axelsson, in the form of Steiner.

### `gregory_scott_void_fraction`

**In plain words:** Tells you the void fraction with a drift-flux estimate that needs only the quality and the phase properties. Use it for a quick estimate.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.

**Result:** The void fraction, no unit, from 0 to 1.

**It fails when:** An input is not finite or is outside the range above (`Error::InvalidInput`). The result is too big for the number type (`Error::NoValue`).

**Method:** It uses the drift-flux relation with a distribution parameter of 1.19 and no drift.

### `nicklin_wilkes_davidson_void_fraction`

**In plain words:** Tells you the void fraction for a pipe in which the gas moves as big bubbles. You need the pipe diameter.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.
- `diameter`: the inside diameter of the pipe, in m. More than 0.
- `g`: the acceleration of gravity, in m/s². More than 0.

**Result:** The void fraction, no unit, from 0 to 1.

**It fails when:** An input is not finite or is outside the range above (`Error::InvalidInput`). The result is too big for the number type (`Error::NoValue`).

**Method:** It uses the drift-flux relation with a distribution parameter of 1.2 and a drift speed that comes from the pipe diameter.

### `dix_void_fraction`

**In plain words:** Tells you the void fraction with a drift-flux estimate in which the spread of the gas depends on the density ratio. Use it for a vertical pipe.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.
- `sigma`: the surface tension of the liquid, in N/m. More than 0.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.
- `g`: the acceleration of gravity, in m/s². More than 0.

**Result:** The void fraction, no unit, from 0 to 1.

**It fails when:** An input is not finite or is outside the range above (`Error::InvalidInput`). The result is too big for the number type (`Error::NoValue`).

**Method:** It uses the drift-flux relation of Dix.

### `rouhani_axelsson_2_void_fraction`

**In plain words:** Tells you the void fraction with a second form of the Rouhani-Axelsson estimate. This form also uses the pipe diameter. Use it when you know the diameter.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.
- `sigma`: the surface tension of the liquid, in N/m. More than 0.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.
- `diameter`: the inside diameter of the pipe, in m. More than 0.
- `g`: the acceleration of gravity, in m/s². More than 0.

**Result:** The void fraction, no unit, from 0 to 1.

**It fails when:** An input is not finite or is outside the range above (`Error::InvalidInput`). The result is too big for the number type (`Error::NoValue`).

**Method:** It uses the drift-flux relation of Rouhani and Axelsson, form II.

### `drift_flux_quality`

**In plain words:** Tells you the quality that gives a void fraction that you know, in the drift-flux model. It is the reverse of `drift_flux_void_fraction`. Use it when you measured the void fraction.

**Inputs:**
- `alpha`: the void fraction, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.
- `c0`: the distribution parameter, no unit. 1 or more.
- `drift_velocity`: the speed at which the gas rises through the liquid, in m/s. 0 or more.

**Result:** The quality, no unit, from 0 to 1.

**It fails when:** An input is not finite or is outside the range above (`Error::InvalidInput`). No quality gives that void fraction, or the quality would be more than 1 (`Error::NoValue`).

**Method:** It solves the drift-flux relation for the quality.

## Flow quantities

These functions turn a mass flow into speeds. They also move between the quality, the void fraction and the slip ratio.

### `total_superficial_velocity`

**In plain words:** Tells you the speed that the whole flow would have in the pipe. It is the gas part and the liquid part added. Use it for a flow map or a drift-flux model.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). 0 or more.

**Result:** The total superficial velocity, in m/s.

**It fails when:** An input is not finite or is outside the range above (`Error::InvalidInput`). The result is too big for the number type (`Error::NoValue`).

**Method:** It adds the two superficial velocities.

### `superficial_gas_velocity`

**In plain words:** Tells you how fast the gas would move if it filled the whole pipe cross-section alone. Use it to place a flow on a flow map.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). 0 or more.

**Result:** The superficial gas velocity, in m/s.

**It fails when:** An input is not finite or is outside the range above (`Error::InvalidInput`). The result is too big for the number type (`Error::NoValue`).

**Method:** It divides the gas mass flux by the gas density.

### `superficial_liquid_velocity`

**In plain words:** Tells you how fast the liquid would move if it filled the whole pipe cross-section alone. Use it to place a flow on a flow map.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). 0 or more.

**Result:** The superficial liquid velocity, in m/s.

**It fails when:** An input is not finite or is outside the range above (`Error::InvalidInput`). The result is too big for the number type (`Error::NoValue`).

**Method:** It divides the liquid mass flux by the liquid density.

### `equilibrium_quality`

**In plain words:** Tells you the quality from the heat content of the fluid. Use it for a boiling flow, when you know the enthalpy of the mixture and of each phase.

**Inputs:**
- `enthalpy`: the enthalpy of the mixture, in J/kg. Any finite number.
- `h_liquid`: the enthalpy of the liquid, in J/kg. Any finite number.
- `h_gas`: the enthalpy of the gas, in J/kg. It must be more than `h_liquid`.

**Result:** The quality, no unit. It is not limited to the range 0 to 1.

**It fails when:** An input is not finite (`Error::InvalidInput`). `h_gas` is not more than `h_liquid`, or the result is too big for the number type (`Error::NoValue`).

**Method:** It places the enthalpy between the liquid value and the gas value.

### `slip_quality`

**In plain words:** Tells you the quality from the void fraction and the slip ratio. It is the reverse of `slip_void_fraction`. Use it when you measured the void fraction.

**Inputs:**
- `alpha`: the void fraction, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.
- `slip`: the slip ratio, no unit. More than 0.

**Result:** The quality, no unit, from 0 to 1.

**It fails when:** An input is not finite or is outside the range above (`Error::InvalidInput`). The result is too big for the number type (`Error::NoValue`).

**Method:** It solves the slip formula for the quality.

### `slip_ratio`

**In plain words:** Tells you how much faster the gas moves than the liquid, when you know the quality and the void fraction. Use it to check a void fraction that you measured.

**Inputs:**
- `x`: the quality, no unit. More than 0 and less than 1.
- `alpha`: the void fraction, no unit. More than 0 and less than 1.
- `phases`: the densities and viscosities of the two phases.

**Result:** The slip ratio, no unit.

**It fails when:** An input is not finite or is outside the range above (`Error::InvalidInput`). The result is too big for the number type (`Error::NoValue`).

**Method:** It compares the mass flows and the areas of the two phases.

## Pressure loss from friction

These functions give the pressure that the flow loses to friction along the pipe. A multiplier says how many times the loss is bigger than the loss of one phase alone. The words "liquid only" mean that the whole flow is liquid. The words "gas only" mean that the whole flow is gas.

### `friction_gradient`

**In plain words:** Tells you the pressure loss for each metre of pipe for one fluid. Use it to get the liquid-only and gas-only values that the two-phase methods need.

**Inputs:**
- `darcy_f`: the Darcy friction factor, no unit. More than 0.
- `mass_flux`: the mass flow for each unit of pipe cross-section, in kg/(m² s). 0 or more.
- `diameter`: the inside diameter of the pipe, in m. More than 0.
- `density`: the density of the fluid, in kg/m³. More than 0.

**Result:** The friction pressure gradient, in Pa/m.

**It fails when:** An input is not finite or is outside the range above (`Error::InvalidInput`). The result is too big for the number type (`Error::NoValue`).

**Method:** It uses the Darcy-Weisbach equation.

### `martinelli_parameter`

**In plain words:** Tells you how much the liquid dominates the pressure loss. Use it when you have the pressure loss of each phase alone.

**Inputs:**
- `dp_liquid`: the friction pressure gradient of the liquid alone, in Pa/m. 0 or more.
- `dp_gas`: the friction pressure gradient of the gas alone, in the same unit. More than 0.

**Result:** The Martinelli parameter, no unit.

**It fails when:** An input is not finite or is outside the range above (`Error::InvalidInput`). The result is too big for the number type (`Error::NoValue`).

**Method:** It divides the square root of the liquid gradient by the square root of the gas gradient.

### `chisholm_liquid_multiplier`

**In plain words:** Tells you how many times the two-phase pressure loss is bigger than the loss of the liquid alone. Use it with the Martinelli parameter.

**Inputs:**
- `martinelli`: the Martinelli parameter, no unit. More than 0.
- `c`: the Chisholm constant, no unit. 0 or more. Use one of the constants `CHISHOLM_C_TT` (20), `CHISHOLM_C_VT` (12), `CHISHOLM_C_TV` (10) or `CHISHOLM_C_VV` (5).

**Result:** The liquid multiplier, no unit.

**It fails when:** An input is not finite or is outside the range above (`Error::InvalidInput`). The result is too big for the number type (`Error::NoValue`).

**Method:** It uses the formula of Chisholm for the Lockhart-Martinelli method.

### `chisholm_gas_multiplier`

**In plain words:** Tells you how many times the two-phase pressure loss is bigger than the loss of the gas alone. Use it with the Martinelli parameter.

**Inputs:**
- `martinelli`: the Martinelli parameter, no unit. 0 or more.
- `c`: the Chisholm constant, no unit. 0 or more. Use one of the constants `CHISHOLM_C_TT`, `CHISHOLM_C_VT`, `CHISHOLM_C_TV` or `CHISHOLM_C_VV`.

**Result:** The gas multiplier, no unit.

**It fails when:** An input is not finite or is outside the range above (`Error::InvalidInput`). The result is too big for the number type (`Error::NoValue`).

**Method:** It uses the formula of Chisholm for the Lockhart-Martinelli method.

### `lockhart_martinelli_gradient`

**In plain words:** Tells you the pressure loss for each metre of pipe for the gas-liquid flow, when you know the loss of each phase alone. Use it for a first design estimate.

**Inputs:**
- `dp_liquid`: the friction pressure gradient of the liquid alone, in Pa/m. 0 or more.
- `dp_gas`: the friction pressure gradient of the gas alone, in the same unit. 0 or more.
- `c`: the Chisholm constant, no unit. 0 or more.

**Result:** The two-phase friction pressure gradient, in the unit of the inputs.

**It fails when:** An input is not finite or is outside the range above (`Error::InvalidInput`). The result is too big for the number type (`Error::NoValue`).

**Method:** It uses the Lockhart-Martinelli method with the constant of Chisholm.

### `chisholm_b_coefficient`

**In plain words:** Tells you the B coefficient that the Chisholm B method needs. It depends on the ratio of the two phase-alone losses and on the mass flux. Use it only when you want to see this number.

**Inputs:**
- `gamma`: the square root of the gas-only gradient divided by the square root of the liquid-only gradient, no unit. More than 0.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.

**Result:** The coefficient B, no unit.

**It fails when:** An input is not finite or is outside the range above (`Error::InvalidInput`). The result is too big for the number type (`Error::NoValue`).

**Method:** It picks a formula from ranges of `gamma` and of the mass flux.

### `chisholm_b_multiplier`

**In plain words:** Tells you how many times the two-phase pressure loss is bigger than the loss of the liquid alone, with the Chisholm B method. Use it for a design estimate.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `dp_liquid_only`: the friction pressure gradient when all the flow is liquid, in Pa/m. More than 0.
- `dp_gas_only`: the friction pressure gradient when all the flow is gas, in the same unit. More than 0.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.

**Result:** The multiplier, no unit.

**It fails when:** An input is not finite or is outside the range above (`Error::InvalidInput`). The result is too big for the number type (`Error::NoValue`).

**Method:** It uses the B method of Chisholm with an exponent of 0.25.

### `chisholm_b_gradient`

**In plain words:** Tells you the pressure loss for each metre of pipe for the gas-liquid flow, with the Chisholm B method. Use it for a design estimate.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `dp_liquid_only`: the friction pressure gradient when all the flow is liquid, in Pa/m. More than 0.
- `dp_gas_only`: the friction pressure gradient when all the flow is gas, in the same unit. More than 0.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.

**Result:** The two-phase friction pressure gradient, in the unit of the inputs.

**It fails when:** An input is not finite or is outside the range above (`Error::InvalidInput`). The result is too big for the number type (`Error::NoValue`).

**Method:** It multiplies the liquid-only gradient by the Chisholm B multiplier.

### `friedel_multiplier`

**In plain words:** Tells you how many times the two-phase pressure loss is bigger than the loss of the whole flow as liquid. Use it when you know the friction factors of the two single-phase flows.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.
- `sigma`: the surface tension of the liquid, in N/m. More than 0.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.
- `diameter`: the inside diameter of the pipe, in m. More than 0.
- `f_liquid_only`: the friction factor when all the flow is liquid, no unit. More than 0.
- `f_gas_only`: the friction factor when all the flow is gas, no unit. More than 0. Use the same type of factor (Darcy or Fanning) as for the liquid.
- `g`: the acceleration of gravity, in m/s². More than 0.

**Result:** The multiplier, no unit.

**It fails when:** An input is not finite or is outside the range above (`Error::InvalidInput`). The result is too big for the number type (`Error::NoValue`).

**Method:** It uses the correlation of Friedel.

### `two_phase_froude_number`

**In plain words:** Tells you how strong the push of the flow is compared to gravity, for the mixture. Use it when a correlation asks for a Froude number.

**Inputs:**
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). 0 or more.
- `density`: the density of the mixture, in kg/m³. More than 0.
- `diameter`: the inside diameter of the pipe, in m. More than 0.
- `g`: the acceleration of gravity, in m/s². More than 0.

**Result:** The Froude number, no unit.

**It fails when:** An input is not finite or is outside the range above (`Error::InvalidInput`). The result is too big for the number type (`Error::NoValue`).

**Method:** It divides the square of the mass flux by gravity, diameter and the square of the density.

### `two_phase_weber_number`

**In plain words:** Tells you how strong the push of the flow is compared to surface tension, for the mixture. Use it when a correlation asks for a Weber number.

**Inputs:**
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). 0 or more.
- `density`: the density of the mixture, in kg/m³. More than 0.
- `diameter`: the inside diameter of the pipe, in m. More than 0.
- `sigma`: the surface tension of the liquid, in N/m. More than 0.

**Result:** The Weber number, no unit.

**It fails when:** An input is not finite or is outside the range above (`Error::InvalidInput`). The result is too big for the number type (`Error::NoValue`).

**Method:** It divides the square of the mass flux times the diameter by surface tension and density.

### `muller_steinhagen_heck_gradient`

**In plain words:** Tells you the pressure loss for each metre of pipe for the gas-liquid flow, from the loss of each phase alone and the quality. Use it for a quick estimate over the whole range of the quality.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `dp_liquid_only`: the friction pressure gradient when all the flow is liquid, in Pa/m. 0 or more.
- `dp_gas_only`: the friction pressure gradient when all the flow is gas, in the same unit. 0 or more.

**Result:** The two-phase friction pressure gradient, in the unit of the inputs.

**It fails when:** An input is not finite or is outside the range above (`Error::InvalidInput`). The result is too big for the number type (`Error::NoValue`).

**Method:** It uses the interpolation of Muller-Steinhagen and Heck.

### `gronnerud_multiplier`

**In plain words:** Tells you how many times the two-phase pressure loss is bigger than the loss of the whole flow as liquid. Use it for refrigerant in a pipe.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.
- `diameter`: the inside diameter of the pipe, in m. More than 0.
- `g`: the acceleration of gravity, in m/s². More than 0.

**Result:** The multiplier, no unit.

**It fails when:** An input is not finite or is outside the range above (`Error::InvalidInput`). The result is too big for the number type (`Error::NoValue`).

**Method:** It uses the correlation of Gronnerud. The function does not check the range of the source data.

### `gronnerud_gradient`

**In plain words:** Tells you the pressure loss for each metre of pipe for the gas-liquid flow, with the Gronnerud method. Use it for refrigerant when you know the liquid-only loss.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.
- `dp_liquid_only`: the friction pressure gradient when all the flow is liquid, in Pa/m. 0 or more.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.
- `diameter`: the inside diameter of the pipe, in m. More than 0.
- `g`: the acceleration of gravity, in m/s². More than 0.

**Result:** The two-phase friction pressure gradient, in the unit of `dp_liquid_only`.

**It fails when:** An input is not finite or is outside the range above (`Error::InvalidInput`). The result is too big for the number type (`Error::NoValue`).

**Method:** It multiplies the liquid-only gradient by the Gronnerud multiplier.

## Separated-flow quantities

In the separated-flow model, gas and liquid can move at different speeds. These functions use the void fraction to give true densities, true speeds and pressure changes.

### `void_weighted_density`

**In plain words:** Tells you the average density of the gas-liquid mixture in a piece of pipe. Use it to find the weight of the contents.

**Inputs:**
- `alpha`: the void fraction, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.

**Result:** The density, in the density unit of `phases`.

**It fails when:** An input is not finite or is outside the range above (`Error::InvalidInput`). The result is too big for the number type (`Error::NoValue`).

**Method:** It weights the two densities by the area share of each phase.

### `momentum_density`

**In plain words:** Tells you the density that gives the right momentum (the push) of the flow. Use it for the pressure change that comes from a change of speed.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `alpha`: the void fraction, no unit. More than 0 and less than 1.
- `phases`: the densities and viscosities of the two phases.

**Result:** The density, in the density unit of `phases`.

**It fails when:** An input is not finite or is outside the range above (`Error::InvalidInput`). The result is too big for the number type (`Error::NoValue`).

**Method:** It uses the momentum balance of the separated-flow model.

### `acceleration_pressure_change`

**In plain words:** Tells you the pressure change that comes from the flow speeding up, for example when liquid boils along the pipe. Add it to the friction and gravity terms.

**Inputs:**
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.
- `x_in`: the quality at the inlet, no unit. From 0 to 1, both included.
- `alpha_in`: the void fraction at the inlet, no unit. More than 0 and less than 1.
- `phases_in`: the phase properties at the inlet.
- `x_out`: the quality at the outlet, no unit. From 0 to 1, both included.
- `alpha_out`: the void fraction at the outlet, no unit. More than 0 and less than 1.
- `phases_out`: the phase properties at the outlet.

**Result:** The pressure change, in Pa.

**It fails when:** An input is not finite or is outside the range above (`Error::InvalidInput`). The result is too big for the number type (`Error::NoValue`).

**Method:** It takes the change of the momentum flux between the outlet and the inlet.

### `homogeneous_acceleration_pressure_change`

**In plain words:** Tells you the pressure change that comes from the flow speeding up, when gas and liquid move at the same speed. Use it for a simple estimate.

**Inputs:**
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.
- `x_in`: the quality at the inlet, no unit. From 0 to 1, both included.
- `phases_in`: the phase properties at the inlet.
- `x_out`: the quality at the outlet, no unit. From 0 to 1, both included.
- `phases_out`: the phase properties at the outlet.

**Result:** The pressure change, in Pa.

**It fails when:** An input is not finite or is outside the range above (`Error::InvalidInput`). The result is too big for the number type (`Error::NoValue`).

**Method:** It takes the change of the momentum flux with the homogeneous density.

### `hydrostatic_gradient`

**In plain words:** Tells you the pressure change for each metre of pipe that comes from the weight of the fluid. Use it for a pipe that goes up or down.

**Inputs:**
- `alpha`: the void fraction, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.
- `g`: the acceleration of gravity, in m/s². More than 0.
- `sin_angle`: the sine of the angle of the pipe above horizontal, no unit. From -1 (straight down) to 1 (straight up).

**Result:** The pressure gradient, in Pa/m.

**It fails when:** An input is not finite or is outside the range above (`Error::InvalidInput`). The result is too big for the number type (`Error::NoValue`).

**Method:** It multiplies the mixture density by gravity and by the sine of the angle.

### `gas_velocity`

**In plain words:** Tells you how fast the gas really moves in the pipe. Use it when you know the void fraction.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `alpha`: the void fraction, no unit. More than 0 and less than 1.
- `phases`: the densities and viscosities of the two phases.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). 0 or more.

**Result:** The gas speed, in m/s.

**It fails when:** An input is not finite or is outside the range above (`Error::InvalidInput`). The result is too big for the number type (`Error::NoValue`).

**Method:** It divides the gas mass flux by the gas density and by the area share of the gas.

### `liquid_velocity`

**In plain words:** Tells you how fast the liquid really moves in the pipe. Use it when you know the void fraction.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `alpha`: the void fraction, no unit. More than 0 and less than 1.
- `phases`: the densities and viscosities of the two phases.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). 0 or more.

**Result:** The liquid speed, in m/s.

**It fails when:** An input is not finite or is outside the range above (`Error::InvalidInput`). The result is too big for the number type (`Error::NoValue`).

**Method:** It divides the liquid mass flux by the liquid density and by the area share of the liquid.

### `homogeneous_void_fraction_batch`

**In plain words:** Does `homogeneous_void_fraction` for a whole slice of qualities in one call. Each result has the same bits as the single call.

**Inputs:** a slice `x` of qualities, `phases`, and an output slice of the same length. A wrong length gives `BatchError`, and nothing is written.

### `homogeneous_density_batch`

**In plain words:** Does `homogeneous_density` for a whole slice of qualities in one call. Each result has the same bits as the single call.

**Inputs:** a slice `x` of qualities, `phases`, and an output slice of the same length. A wrong length gives `BatchError`, and nothing is written.

### `mcadams_viscosity_batch`

**In plain words:** Does `mcadams_viscosity` for a whole slice of qualities in one call. Each result has the same bits as the single call.

**Inputs:** a slice `x` of qualities, `phases`, and an output slice of the same length. A wrong length gives `BatchError`, and nothing is written.

### `slip_void_fraction_batch`

**In plain words:** Does `slip_void_fraction` for a whole slice of qualities and slip ratios in one call. Each result has the same bits as the single call.

**Inputs:** slices `x` and `slip` of the same length, `phases`, and an output slice of that length. A wrong length gives `BatchError`, and nothing is written.

### `batch_kernel`

**In plain words:** Tells you which kernel the batch functions use: `scalar` without the `simd` feature or when SIMD is unavailable, `neon` on AArch64 with available SIMD, or `avx2` on other supported processors with available SIMD.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
