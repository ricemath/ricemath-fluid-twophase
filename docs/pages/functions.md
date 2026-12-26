# ricemath-fluid-twophase

**Languages:** [Rust](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/pages/under-construction.md#vb)

The Ada package tree in `ada/` has plain calls that are native Ada. Its uncertainty forms are in the package `Ricemath_Fluid_Twophase.Measured`, which needs the C library `ricemath-fluid-twophase-capi`. Link it with `-largs -L target/release -lricemath_fluid_twophase_capi -lm -ldl -lpthread`. See [the Ada page](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/ada.md).

## In plain words

This library estimates how much space gas takes up, how fast gas and liquid move, and how much pressure they lose as they flow together through a pipe.
You supply the <abbr title="Fluid properties describe the material, such as its density and viscosity.">fluid properties</abbr> and facts about the flow.

Steam and water in a boiler tube are one example.
Air and water in a pipe are another.
These estimates help engineers choose pumps and pipe sizes.
The library returns a number or an <abbr title="An error reports an invalid input or that no finite result is available.">error</abbr>.
An error can name an incorrect input or report that no <abbr title="A finite result is a number other than infinity or the invalid value NaN.">finite</abbr> result is available.

**What you can do with it:**

- Estimate the share of the pipe area filled by gas, called the <abbr title="Void fraction is the share of the pipe cross-section filled by gas.">void fraction</abbr>, with [`homogeneous_void_fraction`](#homogeneous_void_fraction).
- Estimate each fluid's speed with [`gas_velocity`](#gas_velocity) and [`liquid_velocity`](#liquid_velocity).
- Estimate pressure loss per metre, called a <abbr title="A pressure gradient is the change in pressure per unit length along the pipe.">pressure gradient</abbr>, with [`lockhart_martinelli_gradient`](#lockhart_martinelli_gradient).
- Estimate the mass in a given mixture volume with [`homogeneous_density`](#homogeneous_density), using <abbr title="Density is mass per unit volume.">density</abbr> for a model in which both fluids move at one speed.
- Estimate the gas share of the <abbr title="Mass flow rate is the mass passing a position each second.">mass flow</abbr>, called <abbr title="Quality is the mass flow of gas divided by the total mass flow.">quality</abbr>, from heat-content inputs with [`equilibrium_quality`](#equilibrium_quality).
- Compare equal-speed and unequal-speed estimates with [`homogeneous_void_fraction`](#homogeneous_void_fraction) and [`zivi_void_fraction`](#zivi_void_fraction).

**Who uses it:**

- Mechanical engineers estimate pressure loss when they choose pumps and pipe sizes for gas-liquid systems.
- Chemical engineers estimate how much gas occupies a process pipe.
- Energy engineers estimate steam and water speeds in boiler tubes.
- Engineering students compare models against measurements from an air-water experiment.

**Main topics:**

- [<abbr title="Two-phase flow means that gas and liquid move together.">Two-phase flow</abbr>](https://en.wikipedia.org/wiki/Two-phase_flow): gas and liquid move through the same pipe.
- [<abbr title="A homogeneous model treats gas and liquid as one mixture moving at one speed.">Homogeneous models</abbr>](https://en.wikipedia.org/wiki/Two-phase_flow): both fluids move at one speed in a simplified mixture.
- [<abbr title="Void fraction is the share of the pipe cross-section filled by gas.">Void fraction</abbr>](https://en.wikipedia.org/wiki/Two-phase_flow): the gas occupies a share of the pipe area.
- [<abbr title="A drift-flux model combines the average flow with extra gas motion relative to it.">Drift-flux models</abbr>](https://en.wikipedia.org/wiki/Two-phase_flow): gas can move relative to the average flow.
- [Flow quantities](https://en.wikipedia.org/wiki/Superficial_velocity): a <abbr title="Superficial velocity is the speed one phase would have if it alone filled the whole pipe area.">superficial velocity</abbr> expresses one fluid's flow using the whole pipe area.
- [Frictional pressure loss](https://en.wikipedia.org/wiki/Pressure_drop): resistance to flow reduces pressure along a pipe.
- [<abbr title="A separated-flow model allows gas and liquid to have different speeds.">Separated flow</abbr>](https://en.wikipedia.org/wiki/Two-phase_flow): each fluid has its own speed, which affects weight and changes in motion.
- [<abbr title="A batch is a list of calculations performed by one call.">Batch calculations</abbr>](https://en.wikipedia.org/wiki/Array_programming): one call applies the same calculation to a list of inputs.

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
Where a named method has no dedicated article, its reading link explains the broader flow model or mathematical operation.

## Words to know

- **[Two-phase flow](https://en.wikipedia.org/wiki/Two-phase_flow):** a flow in which a gas and a liquid move together.
- **[Phase](https://en.wikipedia.org/wiki/Phase_(matter)):** one of the two parts, liquid or gas.
- **[Cross-section](https://en.wikipedia.org/wiki/Cross_section_(geometry)):** a flat cut across the pipe, perpendicular to its length; its area is the pipe area used in flow calculations.
- **[Quality (`x`)](https://en.wikipedia.org/wiki/Vapor_quality):** the share of the mass flow that is gas. It goes from 0 (all liquid) to 1 (all gas).
- **[Void fraction (`alpha`)](https://en.wikipedia.org/wiki/Two-phase_flow):** the share of the pipe cross-section that the gas fills.
- **[Slip ratio](https://en.wikipedia.org/wiki/Slip_ratio_(gas%E2%80%93liquid_flow)):** the gas speed divided by the liquid speed. A value of 1 means that both move at the same speed.
- **[Homogeneous model](https://en.wikipedia.org/wiki/Two-phase_flow):** a model that treats the mixture as one fluid with one speed.
- **[Separated-flow model](https://en.wikipedia.org/wiki/Two-phase_flow):** a [two-phase flow](https://en.wikipedia.org/wiki/Two-phase_flow) model in which each phase has its own speed.
- **[Mass flow rate](https://en.wikipedia.org/wiki/Mass_flow_rate):** the mass that passes a position each second. The unit is kg/s.
- **[Mass flux](https://en.wikipedia.org/wiki/Mass_flux):** the mass that flows each second through one square metre of the pipe cross-section. The unit is kg/(m² s).
- **[Superficial velocity](https://en.wikipedia.org/wiki/Superficial_velocity):** the speed that one phase would have if it filled the whole pipe alone.
- **[Drift-flux model](https://en.wikipedia.org/wiki/Two-phase_flow):** a model that combines average flow with extra gas motion relative to it. Gas can rise through liquid because it is lighter.
- **[Distribution coefficient (`c0`)](https://en.wikipedia.org/wiki/Two-phase_flow):** a weight that represents how unevenly gas and flow speed are distributed across the pipe in the drift-flux model.
- **[Drift velocity](https://en.wikipedia.org/wiki/Two-phase_flow):** extra gas speed relative to the weighted average flow in a drift-flux model, in m/s.
- **[Reference gradient](https://en.wikipedia.org/wiki/Pressure_gradient):** the single-phase friction loss per length used for comparison. A phase-alone reference uses that phase's own mass flux; a whole-flow liquid-only or gas-only reference uses the total mass flux.
- **[Pressure gradient](https://en.wikipedia.org/wiki/Pressure_gradient):** the pressure change for each metre of pipe. Friction functions return the pressure loss per metre, in Pa/m.
- **[Multiplier](https://en.wikipedia.org/wiki/Multiplication):** a number that scales a reference pressure loss to estimate the two-phase loss. Check whether the reference uses each phase's own mass flow or the whole mass flow.
- **[Martinelli parameter](https://en.wikipedia.org/wiki/Lockhart%E2%80%93Martinelli_parameter):** a number that compares liquid and gas contributions in the [Lockhart-Martinelli method](https://en.wikipedia.org/wiki/Lockhart%E2%80%93Martinelli_parameter). `martinelli_parameter` uses pressure gradients; `lockhart_martinelli_xtt` uses quality and fluid properties.
- **[Density](https://en.wikipedia.org/wiki/Density):** the mass of one cubic metre of a fluid. The unit is kg/m³.
- **[Dynamic viscosity](https://en.wikipedia.org/wiki/Viscosity):** how much a fluid resists shearing motion. The unit is Pa s.
- **[Surface tension](https://en.wikipedia.org/wiki/Surface_tension):** force per unit length along the surface of a liquid. The unit is N/m.
- **[Specific enthalpy](https://en.wikipedia.org/wiki/Enthalpy):** a fluid's internal energy plus its pressure-volume contribution, per kilogram. It is often described as heat content. The unit is J/kg.
- **[Froude number](https://en.wikipedia.org/wiki/Froude_number):** a number that compares the flow's motion to the effect of gravity.
- **[Weber number](https://en.wikipedia.org/wiki/Weber_number):** a number that compares the flow's motion to the effect of surface tension.
- **[Darcy friction factor](https://en.wikipedia.org/wiki/Darcy_friction_factor_formulae):** a number that describes pipe friction. Supply it to the library; do not substitute the [Fanning factor](https://en.wikipedia.org/wiki/Fanning_friction_factor), which is one quarter of the Darcy factor.
- **[Correlation](https://en.wikipedia.org/wiki/Empirical_relationship):** a formula used to estimate a quantity by matching observed behaviour. Different correlations need different inputs and assumptions.
- **[Hydrostatic pressure](https://en.wikipedia.org/wiki/Hydrostatics):** pressure caused by the weight of fluid. Pipe slope determines its contribution along a pipe.
- **[Momentum](https://en.wikipedia.org/wiki/Momentum):** mass times velocity. The library uses a momentum density to describe unequal phase speeds.
- **[Acceleration](https://en.wikipedia.org/wiki/Acceleration):** a change in velocity. The pressure-change functions compare inlet and outlet flow states.
- **[Batch](https://en.wikipedia.org/wiki/Array_programming):** a list of calculations performed by one call. Batch functions write results into a caller-supplied list.
- **[SI units](https://en.wikipedia.org/wiki/International_System_of_Units):** the metre, kilogram, second and related units used on this page.
- **Number type (`f32` or `f64`):** a [floating-point](https://en.wikipedia.org/wiki/Floating-point_arithmetic) representation with 32 or 64 bits. The latter usually retains more digits.
- **Error:** a function can return an `Error` instead of a result. `Error::InvalidInput` names an input that is wrong. `Error::NoValue` means that no finite result is available for the requested calculation.


- **[Turbulent flow](https://en.wikipedia.org/wiki/Turbulence):** flow with irregular swirling motion.
- **[Laminar flow](https://en.wikipedia.org/wiki/Laminar_flow):** flow in smooth layers.
- **[Heat transfer coefficient](https://en.wikipedia.org/wiki/Heat_transfer_coefficient):** heat flow per area divided by the temperature difference that drives it. The unit is W/(m² K).
- **[Heat flux](https://en.wikipedia.org/wiki/Heat_flux):** heat flow per area, in W/m².
- **[Nucleate boiling](https://en.wikipedia.org/wiki/Nucleate_boiling):** boiling in which bubbles form at a heated surface.
- **[Condensation](https://en.wikipedia.org/wiki/Condensation):** gas turning into liquid; film condensation produces a liquid layer on a cooled surface.
- **[Convection](https://en.wikipedia.org/wiki/Convection_(heat_transfer)):** heat transport caused by moving fluid.
- **[Reduced pressure](https://en.wikipedia.org/wiki/Reduced_properties):** pressure divided by the fluid's [critical pressure](https://en.wikipedia.org/wiki/Critical_point_(thermodynamics)), without units.
- **[Molar mass](https://en.wikipedia.org/wiki/Molar_mass):** mass per mole of a substance; the Cooper function takes g/mol.
- **[Reynolds number](https://en.wikipedia.org/wiki/Reynolds_number):** a unit-free comparison of fluid motion with viscous resistance.
- **[Thermal conductivity](https://en.wikipedia.org/wiki/Thermal_conductivity):** a material property describing heat flow through a temperature gradient, in W/(m K).
- **[Latent heat](https://en.wikipedia.org/wiki/Latent_heat):** energy per mass absorbed or released during a phase change, in J/kg here.
- **[Subcooling](https://en.wikipedia.org/wiki/Subcooling):** temperature below the phase-change temperature; wall subcooling here is the condensation temperature minus wall temperature.
- **[Surface roughness](https://en.wikipedia.org/wiki/Surface_roughness):** the size of small height variations on a surface; the Cooper function takes micrometres.
- **[Critical flow](https://en.wikipedia.org/wiki/Choked_flow):** flow limited by conditions at a restriction.
- **[Stagnation state](https://en.wikipedia.org/wiki/Stagnation_point):** a reference state with the flow brought to rest.
- **[Bisection](https://en.wikipedia.org/wiki/Bisection_method):** repeated interval halving to find a root, where an expression equals zero.
- **[Coefficient](https://en.wikipedia.org/wiki/Coefficient):** a number that multiplies part of a formula.
- **[Reciprocal](https://en.wikipedia.org/wiki/Multiplicative_inverse):** one divided by a number.
- **[Power](https://en.wikipedia.org/wiki/Exponentiation):** a number raised to an exponent; a square uses exponent 2 and a cube uses exponent 3.
- **[Square root](https://en.wikipedia.org/wiki/Square_root):** a nonnegative number whose square gives the original nonnegative number.
- **[Cube root](https://en.wikipedia.org/wiki/Cube_root):** a number whose cube gives the original number.
- **[Logarithm](https://en.wikipedia.org/wiki/Logarithm):** the exponent needed to obtain a number from a chosen base; `ln` uses base e (about 2.71828) and `log10` uses base 10.
- **[Exponential](https://en.wikipedia.org/wiki/Exponential_function):** the function `exp(y)`, which raises e to the power `y`.
- **[Finite number](https://en.wikipedia.org/wiki/Floating-point_arithmetic):** a number represented without infinity or the special invalid value called NaN.
- **[Slice](https://en.wikipedia.org/wiki/Array_slicing):** a view of a sequence of values; batch inputs and outputs use slices of matching lengths.
- **Kernel:** the arithmetic routine that processes batch entries. The default scalar routine handles one entry at a time; optional [SIMD](https://en.wikipedia.org/wiki/Single_instruction,_multiple_data) routines handle several entries together.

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

**More detail:** The result holds four fluid properties after checking their order and signs. It checks mass per volume, called [density](https://en.wikipedia.org/wiki/Density), and resistance to shearing, called [dynamic viscosity](https://en.wikipedia.org/wiki/Viscosity). It does not estimate properties from temperature or pressure.

**How it fits:** Create this value before calling [`homogeneous_void_fraction`](#homogeneous_void_fraction) or [`zivi_void_fraction`](#zivi_void_fraction).

**Inputs:**
- `rho_liquid`: the density of the liquid, in kg/m³. More than 0.
- `rho_gas`: the density of the gas, in kg/m³. More than 0 and less than `rho_liquid`.
- `mu_liquid`: the dynamic viscosity of the liquid, in Pa s. More than 0.
- `mu_gas`: the dynamic viscosity of the gas, in Pa s. More than 0 and not more than `mu_liquid`.

**Result:** A `Phases` value. The methods `rho_liquid()`, `rho_gas()`, `mu_liquid()` and `mu_gas()` give the four numbers back.

**It fails when:** A number is not finite or is 0 or less (`Error::InvalidInput`). The gas density is not less than the liquid density. The gas viscosity is more than the liquid viscosity.

**Method:** It checks each number and stores it without change.
**Sources:** a definition, written in [the method section](../methods/phases.md#phasesnew).

### `Phases::rho_liquid`

**In plain words:** Gives back the liquid density stored in a checked fluid-property value.

**More detail:** The result is the unchanged liquid [density](https://en.wikipedia.org/wiki/Density) supplied during construction. The method reads a stored property without estimating a new one. It retains the original number type and units.

**How it fits:** Create the value with [`Phases::new`](#phasesnew). Use the returned property in your own calculations or pass the complete value to [`homogeneous_density`](#homogeneous_density).

**Inputs:** A checked `Phases` value.

**Result:** The stored liquid density, in its original unit (kg/m³ with SI inputs).

**It fails when:** It does not return an error; construction has already checked the property.

**Method:** It reads the corresponding field without changing it.
**Sources:** a definition, written in [the method section](../methods/phases.md#phases-accessors).

### `Phases::rho_gas`

**In plain words:** Gives back the gas density stored in a checked fluid-property value.

**More detail:** The result is the unchanged gas [density](https://en.wikipedia.org/wiki/Density) supplied during construction. The method reads a stored property without estimating a new one. It retains the original number type and units.

**How it fits:** Create the value with [`Phases::new`](#phasesnew). Use the returned property in your own calculations or pass the complete value to [`homogeneous_density`](#homogeneous_density).

**Inputs:** A checked `Phases` value.

**Result:** The stored gas density, in its original unit (kg/m³ with SI inputs).

**It fails when:** It does not return an error; construction has already checked the property.

**Method:** It reads the corresponding field without changing it.
**Sources:** a definition, written in [the method section](../methods/phases.md#phases-accessors).

### `Phases::mu_liquid`

**In plain words:** Gives back the liquid dynamic viscosity stored in a checked fluid-property value.

**More detail:** The result is the unchanged liquid [dynamic viscosity](https://en.wikipedia.org/wiki/Viscosity) supplied during construction. The method reads a stored property without estimating a new one. It retains the original number type and units.

**How it fits:** Create the value with [`Phases::new`](#phasesnew). Use the returned property in your own calculations or pass the complete value to [`homogeneous_density`](#homogeneous_density).

**Inputs:** A checked `Phases` value.

**Result:** The stored liquid dynamic viscosity, in its original unit (Pa s with SI inputs).

**It fails when:** It does not return an error; construction has already checked the property.

**Method:** It reads the corresponding field without changing it.
**Sources:** a definition, written in [the method section](../methods/phases.md#phases-accessors).

### `Phases::mu_gas`

**In plain words:** Gives back the gas dynamic viscosity stored in a checked fluid-property value.

**More detail:** The result is the unchanged gas [dynamic viscosity](https://en.wikipedia.org/wiki/Viscosity) supplied during construction. The method reads a stored property without estimating a new one. It retains the original number type and units.

**How it fits:** Create the value with [`Phases::new`](#phasesnew). Use the returned property in your own calculations or pass the complete value to [`homogeneous_density`](#homogeneous_density).

**Inputs:** A checked `Phases` value.

**Result:** The stored gas dynamic viscosity, in its original unit (Pa s with SI inputs).

**It fails when:** It does not return an error; construction has already checked the property.

**Method:** It reads the corresponding field without changing it.
**Sources:** a definition, written in [the method section](../methods/phases.md#phases-accessors).

### `slip_void_fraction`

**In plain words:** Tells you how much of the pipe cross-section the gas fills, when you know the quality and how much faster the gas moves than the liquid. Use it when you have a measured or chosen slip ratio.

**More detail:** The result converts gas mass share into gas area share. It balances the mass carried by each fluid using their densities and their speed ratio, the [slip ratio](https://en.wikipedia.org/wiki/Slip_ratio_(gas%E2%80%93liquid_flow)). A larger gas speed needs less gas area to carry the same gas mass flow.

**How it fits:** Use [`slip_quality`](#slip_quality) to recover quality from the area share and the same slip ratio. Use [`homogeneous_void_fraction`](#homogeneous_void_fraction) when the speeds are equal.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.
- `slip`: the slip ratio, no unit. More than 0.

**Result:** The void fraction, no unit, from 0 to 1.

**It fails when:** An input is not finite or is outside the range above (`Error::InvalidInput`, with the name of the first bad input). The result is too big for the number type (`Error::NoValue`).

**Method:** It balances the mass flow of each phase with the area that each phase fills.
**Sources:** derived in this repository from stated equations; see [the method section](../methods/basic.md#slip_void_fraction).

### `homogeneous_void_fraction`

**In plain words:** Tells you how much of the pipe cross-section the gas fills, when gas and liquid move at the same speed. Use it for a first estimate, or for a well mixed flow.

**More detail:** The result is the gas area share under the equal-speed assumption of [two-phase flow](https://en.wikipedia.org/wiki/Two-phase_flow). It divides the gas volume flow by the sum of the gas and liquid volume flows. The density difference explains why a small gas mass share can occupy a large area.

**How it fits:** This is [`slip_void_fraction`](#slip_void_fraction) with slip ratio 1. Pass the result to [`void_weighted_density`](#void_weighted_density) to obtain the equal-speed mixture density.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.

**Result:** The void fraction, no unit, from 0 to 1.

**It fails when:** An input is not finite or is outside the range above (`Error::InvalidInput`). The result is too big for the number type (`Error::NoValue`).

**Method:** It is the slip formula with a slip ratio of 1.
**Sources:** derived in this repository from stated equations; see [the method section](../methods/basic.md#homogeneous_void_fraction).

### `homogeneous_density`

**In plain words:** Tells you the density of the gas-liquid mixture, when gas and liquid move at the same speed. Use it when you need the weight of the mixture in the pipe.

**More detail:** The result is mass per mixture volume in the equal-speed model of [two-phase flow](https://en.wikipedia.org/wiki/Two-phase_flow). It adds each phase's volume per unit mixture mass and takes the reciprocal. It weights volumes by mass share rather than averaging the two densities by mass share.

**How it fits:** Use [`void_weighted_density`](#void_weighted_density) when gas area share is an independent input. Use this result in [`homogeneous_acceleration_pressure_change`](#homogeneous_acceleration_pressure_change).

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.

**Result:** The mixture density, in the density unit of `phases` (for example kg/m³).

**It fails when:** An input is not finite or is outside the range above (`Error::InvalidInput`). The result is too big for the number type (`Error::NoValue`).

**Method:** It adds the volume of the gas and the volume of the liquid for one kilogram of mixture.
**Sources:** derived in this repository from stated equations; see [the method section](../methods/basic.md#homogeneous_density).

### `mcadams_viscosity`

**In plain words:** Tells you the viscosity of the gas-liquid mixture, when you treat it as one fluid. Use it when you need one viscosity for the whole flow.

**More detail:** The result is one estimated resistance to shearing for the mixture, or [viscosity](https://en.wikipedia.org/wiki/Viscosity). The McAdams method adds the reciprocals of the phase viscosities weighted by their mass shares, then takes the reciprocal. It returns the liquid viscosity at zero quality and the gas viscosity at unit quality. The code does not check a published validity range.

**How it fits:** Pair this with [`homogeneous_density`](#homogeneous_density) when another calculation needs both mixture properties. Use [`mcadams_viscosity_batch`](#mcadams_viscosity_batch) for a list of qualities.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.

**Result:** The mixture viscosity, in the viscosity unit of `phases` (for example Pa s).

**It fails when:** An input is not finite or is outside the range above (`Error::InvalidInput`). The result is too big for the number type (`Error::NoValue`).

**Method:** It uses the average of McAdams, which weights the viscosities by the mass shares.
**Sources:** McAdams (1942), locator missing, not read by anyone here (the source is still open); see [the method section](../methods/basic.md#mcadams_viscosity).

### `lockhart_martinelli_xtt`

**In plain words:** Tells you how much the liquid dominates the flow, as one number. A small number means mostly gas. A large number means mostly liquid. Use it with the Lockhart-Martinelli methods, when both phases flow fast and in a rough, swirling way (turbulent).

**More detail:** The result estimates the balance of liquid and gas friction in the [Lockhart–Martinelli method](https://en.wikipedia.org/wiki/Lockhart%E2%80%93Martinelli_parameter). It combines the liquid-to-gas mass ratio with density and viscosity ratios raised to fixed powers. Both phases are assumed to have irregular swirling motion, called [turbulent flow](https://en.wikipedia.org/wiki/Turbulence). Zero quality has no finite parameter, and the code checks no published validity range.

**How it fits:** Use [`martinelli_parameter`](#martinelli_parameter) when the actual phase friction gradients are known. [`lockhart_martinelli_void_fraction`](#lockhart_martinelli_void_fraction) uses the quality-based parameter to estimate gas area share.

**Inputs:**
- `x`: the quality, no unit. More than 0 and not more than 1.
- `phases`: the densities and viscosities of the two phases.

**Result:** The Lockhart-Martinelli parameter `Xtt`, no unit.

**It fails when:** An input is not finite or is outside the range above (`Error::InvalidInput`). The quality is 0, or the result is too big for the number type (`Error::NoValue`).

**Method:** It uses the power-law form of Lockhart and Martinelli for turbulent liquid and turbulent gas.
**Sources:** derived in this repository from stated equations; see [the method section](../methods/basic.md#lockhart_martinelli_xtt).

## Void fraction from a slip correlation

Each function here estimates the void fraction from the quality and the phase properties alone. They differ in the experiments that they match. All of them take `x` (the quality, no unit, from 0 to 1) and `phases`.

### `zivi_void_fraction`

**In plain words:** Tells you the void fraction with a simple guess for how much faster the gas moves. The guess uses only the densities. Use it for a quick estimate.

**More detail:** The result is a gas area share from Zivi's model of [slip](https://en.wikipedia.org/wiki/Slip_ratio_(gas%E2%80%93liquid_flow)). It uses the cube root of liquid density divided by gas density as the speed ratio. It then converts mass share to area share with that ratio. The code checks no published validity range.

**How it fits:** Compare with [`fauske_void_fraction`](#fauske_void_fraction), which uses a square root instead. [`gas_velocity`](#gas_velocity) can turn the area estimate into a gas speed.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.

**Result:** The void fraction, no unit, from 0 to 1.

**It fails when:** An input is not finite or is outside the range above (`Error::InvalidInput`). The result is too big for the number type (`Error::NoValue`).

**Method:** It uses the slip ratio of Zivi, the cube root of the density ratio.
**Sources:** Zivi (1964), locator missing, not read by anyone here (the source is still open); see [the method section](../methods/void_slip.md#zivi_void_fraction).

### `chisholm_void_fraction`

**In plain words:** Tells you the void fraction with a guess for the speed difference that also depends on the quality. Use it when you want a result that goes to the right limits at quality 0 and 1.

**More detail:** The result estimates gas area share with a quality-dependent [slip ratio](https://en.wikipedia.org/wiki/Slip_ratio_(gas%E2%80%93liquid_flow)). Chisholm's model takes the square root of one plus quality times the density ratio minus one. It uses this speed ratio in the mass-to-area balance. The code checks no published validity range.

**How it fits:** Compare with [`zivi_void_fraction`](#zivi_void_fraction) for a density-only speed ratio. Both use the balance exposed by [`slip_void_fraction`](#slip_void_fraction).

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.

**Result:** The void fraction, no unit, from 0 to 1.

**It fails when:** An input is not finite or is outside the range above (`Error::InvalidInput`). The result is too big for the number type (`Error::NoValue`).

**Method:** It uses the slip ratio of Chisholm, which depends on the quality and the density ratio.
**Sources:** Chisholm (1973), locator missing, not read by anyone here (the source is still open); see [the method section](../methods/void_slip.md#chisholm_void_fraction).

### `smith_void_fraction`

**In plain words:** Tells you the void fraction with a model in which part of the liquid moves with the gas. Use it for a comparison with other estimates.

**More detail:** The result estimates gas area share when a fixed share of liquid travels with gas in [two-phase flow](https://en.wikipedia.org/wiki/Two-phase_flow). Smith's method combines that share with a square-root expression using quality and the density ratio. The implementation rearranges the expression so it remains defined at zero quality. The code checks no published validity range.

**How it fits:** Compare with [`chisholm_void_fraction`](#chisholm_void_fraction) to see the effect of the different speed model. Supply a measured speed ratio to [`slip_void_fraction`](#slip_void_fraction) instead when one is available.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.

**Result:** The void fraction, no unit, from 0 to 1.

**It fails when:** An input is not finite or is outside the range above (`Error::InvalidInput`). The result is too big for the number type (`Error::NoValue`).

**Method:** It uses the slip ratio of Smith, with the constant `SMITH_K` (0.4).
**Sources:** Smith (1969), locator missing, not read by anyone here (the source is still open); see [the method section](../methods/void_slip.md#smith_void_fraction).

### `armand_void_fraction`

**In plain words:** Tells you the void fraction as a fixed share of the well mixed value. Use it for a quick estimate that is lower than the well mixed one.

**More detail:** The result is Armand's fixed correction to the equal-speed estimate of [two-phase flow](https://en.wikipedia.org/wiki/Two-phase_flow). It scales that estimate by the coefficient in Method below. At unit quality the result remains 0.833 rather than reaching 1. The code checks no published validity range.

**How it fits:** Start with [`homogeneous_void_fraction`](#homogeneous_void_fraction) to see the unscaled value. Compare with [`zivi_void_fraction`](#zivi_void_fraction) for a model whose finite endpoint results are 0 and 1.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.

**Result:** The void fraction, no unit, from 0 to 1.

**It fails when:** An input is not finite or is outside the range above (`Error::InvalidInput`). The result is too big for the number type (`Error::NoValue`).

**Method:** It multiplies the homogeneous void fraction by 0.833.
**Sources:** Armand (1946), locator missing, not read by anyone here (the source is still open); see [the method section](../methods/void_slip.md#armand_void_fraction).

### `lockhart_martinelli_void_fraction`

**In plain words:** Tells you the void fraction from the Lockhart-Martinelli parameter, which compares the liquid and the gas. Use it when you already work with the Lockhart-Martinelli method.

**More detail:** The result is a gas area estimate from the [Lockhart–Martinelli parameter](https://en.wikipedia.org/wiki/Lockhart%E2%80%93Martinelli_parameter). The method raises the quality-based parameter to a fixed power and places the scaled value in a reciprocal expression. At zero quality the parameter becomes infinite but this reciprocal gives zero area share. The code checks no published validity range.

**How it fits:** Use [`lockhart_martinelli_xtt`](#lockhart_martinelli_xtt) to inspect the parameter away from zero quality. Compare with [`baroczy_void_fraction`](#baroczy_void_fraction), which uses different powers of the property ratios.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.

**Result:** The void fraction, no unit, from 0 to 1.

**It fails when:** An input is not finite or is outside the range above (`Error::InvalidInput`). The result is too big for the number type, for example at quality 0 (`Error::NoValue`).

**Method:** It uses a power-law fit of the Lockhart-Martinelli parameter.
**Sources:** Butterworth (1975), locator missing, not read by anyone here (the source is still open); see [the method section](../methods/void_slip.md#lockhart_martinelli_void_fraction).

### `fauske_void_fraction`

**In plain words:** Tells you the void fraction with a simple guess for the speed difference. The guess uses the square root of the density ratio. Use it for a quick estimate.

**More detail:** The result is a gas area estimate from Fauske's model of [slip](https://en.wikipedia.org/wiki/Slip_ratio_(gas%E2%80%93liquid_flow)). It uses the square root of liquid density divided by gas density as the speed ratio. It then applies the mass-to-area balance. The code checks no published validity range.

**How it fits:** Compare with [`zivi_void_fraction`](#zivi_void_fraction) for the cube-root speed ratio. Use [`slip_void_fraction`](#slip_void_fraction) for a speed ratio you supply.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.

**Result:** The void fraction, no unit, from 0 to 1.

**It fails when:** An input is not finite or is outside the range above (`Error::InvalidInput`). The result is too big for the number type (`Error::NoValue`).

**Method:** It uses the slip ratio of Fauske, the square root of the density ratio.
**Sources:** Fauske (n.d.), locator missing, not read by anyone here (the source is still open); see [the method section](../methods/void_slip.md#fauske_void_fraction).

### `huq_loth_void_fraction`

**In plain words:** Tells you the void fraction with a formula that uses only the quality and the density ratio. Use it when you do not know the speeds.

**More detail:** The result estimates gas area share without a measured [slip ratio](https://en.wikipedia.org/wiki/Slip_ratio_(gas%E2%80%93liquid_flow)). The Huq–Loth formula combines quality and the density ratio through a square-root term. The code uses an algebraic rearrangement that avoids subtracting nearly equal terms near zero quality. It checks no published validity range.

**How it fits:** Compare with [`fauske_void_fraction`](#fauske_void_fraction) for a simpler density-based model. Pass the area share to [`liquid_velocity`](#liquid_velocity) when the mass flux is known.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.

**Result:** The void fraction, no unit, from 0 to 1.

**It fails when:** An input is not finite or is outside the range above (`Error::InvalidInput`). The result is too big for the number type (`Error::NoValue`).

**Method:** It uses the formula of Huq and Loth.
**Sources:** Huq (n.d.), locator missing, not read by anyone here (the source is still open); see [the method section](../methods/void_slip.md#huq_loth_void_fraction).

### `baroczy_void_fraction`

**In plain words:** Tells you the void fraction from the quality, the densities and the viscosities. Use it when the viscosity of the liquid is important.

**More detail:** The result is a gas area estimate from Baroczy's [empirical relationship](https://en.wikipedia.org/wiki/Empirical_relationship). It multiplies fixed powers of the liquid-to-gas mass ratio, the gas-to-liquid density ratio and the liquid-to-gas viscosity ratio. The reciprocal of one plus this product gives the area share. At zero quality it returns zero, and the code checks no published validity range.

**How it fits:** Compare with [`lockhart_martinelli_void_fraction`](#lockhart_martinelli_void_fraction), which also uses density and viscosity. [`zivi_void_fraction`](#zivi_void_fraction) needs only densities in its speed estimate.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.

**Result:** The void fraction, no unit, from 0 to 1.

**It fails when:** An input is not finite or is outside the range above (`Error::InvalidInput`). The result is too big for the number type, for example at quality 0 (`Error::NoValue`).

**Method:** It uses the power-law formula of Baroczy.
**Sources:** Baroczy (n.d.), locator missing, not read by anyone here (the source is still open); see [the method section](../methods/void_slip.md#baroczy_void_fraction).

## Void fraction from the drift-flux model

The drift-flux model says that the gas moves with the average flow, and that it also drifts upward because it is light. These functions use that idea.

### `drift_flux_void_fraction`

**In plain words:** Tells you how much of the pipe the gas fills, when you know how the gas spreads over the cross-section and how fast it rises through the liquid. Use it when you have values for these two effects.

**More detail:** The result is gas area share from a model of relative gas motion in [two-phase flow](https://en.wikipedia.org/wiki/Two-phase_flow). It divides gas volume flow per pipe area by a weighted total volume flow plus an extra gas speed. The weight describes uneven flow across the pipe, and the extra speed is called drift velocity. Arbitrary allowed weights and drift speeds need not give unit area share at unit quality.

**How it fits:** Use [`drift_flux_quality`](#drift_flux_quality) to invert this calculation. [`rouhani_axelsson_void_fraction`](#rouhani_axelsson_void_fraction) estimates the weight and drift speed for you.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.
- `c0`: the distribution parameter. It tells how the gas spreads over the cross-section. No unit. 1 or more.
- `drift_velocity`: the speed at which the gas rises through the liquid, in m/s. 0 or more.

**Result:** The void fraction, no unit, from 0 to 1.

**It fails when:** An input is not finite or is outside the range above (`Error::InvalidInput`). The result is too big for the number type (`Error::NoValue`).

**Method:** It uses the drift-flux relation of Zuber and Findlay.
**Sources:** Zuber (1965), locator missing, not read by anyone here (the source is still open); see [the method section](../methods/void_drift.md#drift_flux_void_fraction).

### `rouhani_axelsson_void_fraction`

**In plain words:** Tells you the void fraction with a drift-flux estimate that needs no fitted constant from you. Use it when you know the surface tension.

**More detail:** The result estimates gas area share with the Rouhani–Axelsson method in Steiner's form for [two-phase flow](https://en.wikipedia.org/wiki/Two-phase_flow). It estimates the flow distribution weight from liquid mass share. It estimates the extra gas speed from gravity, surface tension and the density difference. The code checks no published validity range.

**How it fits:** It supplies estimated parameters to the same balance as [`drift_flux_void_fraction`](#drift_flux_void_fraction). Compare with [`rouhani_axelsson_2_void_fraction`](#rouhani_axelsson_2_void_fraction) when pipe diameter is available.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.
- `sigma`: the surface tension of the liquid, in N/m. More than 0.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.
- `g`: the acceleration of gravity, in m/s². More than 0 (9.81 on Earth).

**Result:** The void fraction, no unit, from 0 to 1.

**It fails when:** An input is not finite or is outside the range above (`Error::InvalidInput`). The result is too big for the number type (`Error::NoValue`).

**Method:** It uses the drift-flux relation with the spread and the drift speed of Rouhani and Axelsson, in the form of Steiner.
**Sources:** Rouhani (1970), locator missing, not read by anyone here; Steiner (1993), locator missing, not read by anyone here (the source is still open); see [the method section](../methods/void_drift.md#rouhani_axelsson_void_fraction).

### `gregory_scott_void_fraction`

**In plain words:** Tells you the void fraction with a drift-flux estimate that needs only the quality and the phase properties. Use it for a quick estimate.

**More detail:** The result is a simple gas area estimate from the Gregory–Scott model of [two-phase flow](https://en.wikipedia.org/wiki/Two-phase_flow). It divides the equal-speed gas area share by the fixed distribution weight 1.19. It includes no extra drift speed, so unit quality gives an area share below 1. The code checks no published validity range.

**How it fits:** This matches [`drift_flux_void_fraction`](#drift_flux_void_fraction) with distribution weight 1.19 and zero drift. Compare with [`homogeneous_void_fraction`](#homogeneous_void_fraction) to see the unweighted result.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.

**Result:** The void fraction, no unit, from 0 to 1.

**It fails when:** An input is not finite or is outside the range above (`Error::InvalidInput`). The result is too big for the number type (`Error::NoValue`).

**Method:** It uses the drift-flux relation with a distribution parameter of 1.19 and no drift.
**Sources:** Gregory (n.d.), locator missing, not read by anyone here (the source is still open); see [the method section](../methods/void_drift.md#gregory_scott_void_fraction).

### `nicklin_wilkes_davidson_void_fraction`

**In plain words:** Tells you the void fraction for a pipe in which the gas moves as big bubbles. You need the pipe diameter.

**More detail:** The result estimates gas area share with the Nicklin–Wilkes–Davidson model of [two-phase flow](https://en.wikipedia.org/wiki/Two-phase_flow). It uses a fixed distribution weight and an extra gas speed proportional to the square root of gravity times diameter. Larger drift speed reduces the gas area needed for the same gas flow. The code checks no published validity range.

**How it fits:** Compare with [`gregory_scott_void_fraction`](#gregory_scott_void_fraction), which omits drift. [`drift_flux_void_fraction`](#drift_flux_void_fraction) lets you supply both parameters directly.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.
- `diameter`: the inside diameter of the pipe, in m. More than 0.
- `g`: the acceleration of gravity, in m/s². More than 0.

**Result:** The void fraction, no unit, from 0 to 1.

**It fails when:** An input is not finite or is outside the range above (`Error::InvalidInput`). The result is too big for the number type (`Error::NoValue`).

**Method:** It uses the drift-flux relation with a distribution parameter of 1.2 and a drift speed that comes from the pipe diameter.
**Sources:** Nicklin and others (n.d.), locator missing, not read by anyone here (the source is still open); see [the method section](../methods/void_drift.md#nicklin_wilkes_davidson_void_fraction).

### `dix_void_fraction`

**In plain words:** Tells you the void fraction with a drift-flux estimate in which the spread of the gas depends on the density ratio. Use it for a vertical pipe.

**More detail:** The result estimates gas area share with Dix's model of [two-phase flow](https://en.wikipedia.org/wiki/Two-phase_flow). It forms the equal-speed gas area share and uses powers of it and the density ratio to estimate flow distribution. It adds a drift speed based on gravity and surface tension. The code checks no published validity range.

**How it fits:** Compare with [`rouhani_axelsson_void_fraction`](#rouhani_axelsson_void_fraction) for different distribution and drift estimates. Both use the balance described by [`drift_flux_void_fraction`](#drift_flux_void_fraction).

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.
- `sigma`: the surface tension of the liquid, in N/m. More than 0.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.
- `g`: the acceleration of gravity, in m/s². More than 0.

**Result:** The void fraction, no unit, from 0 to 1.

**It fails when:** An input is not finite or is outside the range above (`Error::InvalidInput`). The result is too big for the number type (`Error::NoValue`).

**Method:** It uses the drift-flux relation of Dix.
**Sources:** Dix (n.d.), locator missing, not read by anyone here (the source is still open); see [the method section](../methods/void_drift.md#dix_void_fraction).

### `rouhani_axelsson_2_void_fraction`

**In plain words:** Tells you the void fraction with a second form of the Rouhani-Axelsson estimate. This form also uses the pipe diameter. Use it when you know the diameter.

**More detail:** The result is the second Rouhani–Axelsson estimate for gas area share in [two-phase flow](https://en.wikipedia.org/wiki/Two-phase_flow). Its distribution weight depends on liquid mass share, gravity, diameter, liquid density and mass flux. Its drift speed also includes surface tension and the density difference. The code checks no published validity range.

**How it fits:** Compare with [`rouhani_axelsson_void_fraction`](#rouhani_axelsson_void_fraction), whose distribution weight does not depend on diameter. Use [`drift_flux_void_fraction`](#drift_flux_void_fraction) if you already know the distribution and drift parameters.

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
**Sources:** Rouhani (1970), locator missing, not read by anyone here (the source is still open); see [the method section](../methods/void_drift.md#rouhani_axelsson_2_void_fraction).

### `drift_flux_quality`

**In plain words:** Tells you the quality that gives a void fraction that you know, in the drift-flux model. It is the reverse of `drift_flux_void_fraction`. Use it when you measured the void fraction.

**More detail:** The result is the gas mass share that would reproduce a supplied gas area share in the drift model of [two-phase flow](https://en.wikipedia.org/wiki/Two-phase_flow). It rearranges the drift balance to isolate quality. Some area shares cannot occur with the supplied distribution and drift parameters, so the calculation can report no value.

**How it fits:** Use the same parameters with [`drift_flux_void_fraction`](#drift_flux_void_fraction) to check the recovered area share. [`slip_quality`](#slip_quality) instead assumes a supplied speed ratio.

**Inputs:**
- `alpha`: the void fraction, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.
- `c0`: the distribution parameter, no unit. 1 or more.
- `drift_velocity`: the speed at which the gas rises through the liquid, in m/s. 0 or more.

**Result:** The quality, no unit, from 0 to 1.

**It fails when:** An input is not finite or is outside the range above (`Error::InvalidInput`). No quality gives that void fraction, or the quality would be more than 1 (`Error::NoValue`).

**Method:** It solves the drift-flux relation for the quality.
**Sources:** derived in this repository from stated equations; see [the method section](../methods/flow.md#drift_flux_quality).

## Flow quantities

These functions turn a mass flow into speeds. They also move between the quality, the void fraction and the slip ratio.

### `total_superficial_velocity`

**In plain words:** Tells you the speed that the whole flow would have in the pipe. It is the gas part and the liquid part added. Use it for a flow map or a drift-flux model.

**More detail:** The result is the total volume flow divided by the whole pipe area, a [superficial velocity](https://en.wikipedia.org/wiki/Superficial_velocity). It adds the gas mass flux divided by gas density to the liquid mass flux divided by liquid density. It does not require a gas area share.

**How it fits:** It equals the sum of [`superficial_gas_velocity`](#superficial_gas_velocity) and [`superficial_liquid_velocity`](#superficial_liquid_velocity). Actual gas speed instead needs [`gas_velocity`](#gas_velocity).

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). 0 or more.

**Result:** The total superficial velocity, in m/s.

**It fails when:** An input is not finite or is outside the range above (`Error::InvalidInput`). The result is too big for the number type (`Error::NoValue`).

**Method:** It adds the two superficial velocities.
**Sources:** a definition, written in [the method section](../methods/flow.md#total_superficial_velocity).

### `superficial_gas_velocity`

**In plain words:** Tells you how fast the gas would move if it filled the whole pipe cross-section alone. Use it to place a flow on a flow map.

**More detail:** The result expresses gas flow using the whole pipe area, a [superficial velocity](https://en.wikipedia.org/wiki/Superficial_velocity). It divides total mass flux times gas mass share by gas density. Gas usually occupies less than the whole pipe, so this differs from its actual speed.

**How it fits:** Divide by gas area share to obtain [`gas_velocity`](#gas_velocity). Add [`superficial_liquid_velocity`](#superficial_liquid_velocity) for the total volume flow per pipe area.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). 0 or more.

**Result:** The superficial gas velocity, in m/s.

**It fails when:** An input is not finite or is outside the range above (`Error::InvalidInput`). The result is too big for the number type (`Error::NoValue`).

**Method:** It divides the gas mass flux by the gas density.
**Sources:** a definition, written in [the method section](../methods/flow.md#superficial_gas_velocity).

### `superficial_liquid_velocity`

**In plain words:** Tells you how fast the liquid would move if it filled the whole pipe cross-section alone. Use it to place a flow on a flow map.

**More detail:** The result expresses liquid flow using the whole pipe area, a [superficial velocity](https://en.wikipedia.org/wiki/Superficial_velocity). It divides total mass flux times liquid mass share by liquid density. It does not account for the smaller area actually occupied by liquid.

**How it fits:** Use [`liquid_velocity`](#liquid_velocity) when gas area share is known. Add [`superficial_gas_velocity`](#superficial_gas_velocity) for the total volume flow per pipe area.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). 0 or more.

**Result:** The superficial liquid velocity, in m/s.

**It fails when:** An input is not finite or is outside the range above (`Error::InvalidInput`). The result is too big for the number type (`Error::NoValue`).

**Method:** It divides the liquid mass flux by the liquid density.
**Sources:** a definition, written in [the method section](../methods/flow.md#superficial_liquid_velocity).

### `equilibrium_quality`

**In plain words:** Tells you the quality from the heat content of the fluid. Use it for a boiling flow, when you know the enthalpy of the mixture and of each phase.

**More detail:** The result places mixture heat content per mass, or [specific enthalpy](https://en.wikipedia.org/wiki/Enthalpy), between the supplied liquid and gas values. It divides the difference from the liquid value by the gas-minus-liquid difference. It does not restrict the result to 0 through 1.

**How it fits:** Check the result before passing it to [`homogeneous_void_fraction`](#homogeneous_void_fraction), which requires quality in its stated interval. [`slip_quality`](#slip_quality) recovers mass share from flow geometry instead of heat content.

**Inputs:**
- `enthalpy`: the enthalpy of the mixture, in J/kg. Any finite number.
- `h_liquid`: the enthalpy of the liquid, in J/kg. Any finite number.
- `h_gas`: the enthalpy of the gas, in J/kg. It must be more than `h_liquid`.

**Result:** The quality, no unit. It is not limited to the range 0 to 1.

**It fails when:** An input is not finite (`Error::InvalidInput`). `h_gas` is not more than `h_liquid`, or the result is too big for the number type (`Error::NoValue`).

**Method:** It places the enthalpy between the liquid value and the gas value.
**Sources:** a definition, written in [the method section](../methods/flow.md#equilibrium_quality).

### `slip_quality`

**In plain words:** Tells you the quality from the void fraction and the slip ratio. It is the reverse of `slip_void_fraction`. Use it when you measured the void fraction.

**More detail:** The result converts gas area share into gas mass share using a known [slip ratio](https://en.wikipedia.org/wiki/Slip_ratio_(gas%E2%80%93liquid_flow)). It weights gas area by gas density and the speed ratio. It divides this gas contribution by the combined gas and liquid contributions.

**How it fits:** This reverses [`slip_void_fraction`](#slip_void_fraction). If quality and gas area share are known instead, use [`slip_ratio`](#slip_ratio) to recover the speed ratio.

**Inputs:**
- `alpha`: the void fraction, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.
- `slip`: the slip ratio, no unit. More than 0.

**Result:** The quality, no unit, from 0 to 1.

**It fails when:** An input is not finite or is outside the range above (`Error::InvalidInput`). The result is too big for the number type (`Error::NoValue`).

**Method:** It solves the slip formula for the quality.
**Sources:** derived in this repository from stated equations; see [the method section](../methods/flow.md#slip_quality).

### `slip_ratio`

**In plain words:** Tells you how much faster the gas moves than the liquid, when you know the quality and the void fraction. Use it to check a void fraction that you measured.

**More detail:** The result is gas speed divided by liquid speed, the [slip ratio](https://en.wikipedia.org/wiki/Slip_ratio_(gas%E2%80%93liquid_flow)). It combines the gas-to-liquid mass-share ratio with the liquid-to-gas area ratio and density ratio. It requires both phases to have nonzero mass shares and area shares.

**How it fits:** Use [`slip_void_fraction`](#slip_void_fraction) with the recovered ratio to reproduce the area share. Compare [`gas_velocity`](#gas_velocity) and [`liquid_velocity`](#liquid_velocity) when mass flux is available.

**Inputs:**
- `x`: the quality, no unit. More than 0 and less than 1.
- `alpha`: the void fraction, no unit. More than 0 and less than 1.
- `phases`: the densities and viscosities of the two phases.

**Result:** The slip ratio, no unit.

**It fails when:** An input is not finite or is outside the range above (`Error::InvalidInput`). The result is too big for the number type (`Error::NoValue`).

**Method:** It compares the mass flows and the areas of the two phases.
**Sources:** derived in this repository from stated equations; see [the method section](../methods/flow.md#slip_ratio).

## Pressure loss from friction

These functions give the pressure that the flow loses to friction along the pipe. A multiplier says how many times the loss is bigger than the loss of one phase alone. The words "liquid only" mean that the whole flow is liquid. The words "gas only" mean that the whole flow is gas.

### `friction_gradient`

**In plain words:** Tells you the pressure loss for each metre of pipe for one fluid. Use it to get the liquid-only and gas-only values that the two-phase methods need.

**More detail:** The result is pressure loss per pipe length from the [Darcy–Weisbach equation](https://en.wikipedia.org/wiki/Darcy%E2%80%93Weisbach_equation). It scales with the Darcy friction factor and the square of mass flux. Diameter and density appear in the denominator.

**How it fits:** For [`lockhart_martinelli_gradient`](#lockhart_martinelli_gradient), calculate each gradient at that phase's own mass flux. For [`muller_steinhagen_heck_gradient`](#muller_steinhagen_heck_gradient), calculate each at the total mass flux.

**Inputs:**
- `darcy_f`: the Darcy friction factor, no unit. More than 0.
- `mass_flux`: the mass flow for each unit of pipe cross-section, in kg/(m² s). 0 or more.
- `diameter`: the inside diameter of the pipe, in m. More than 0.
- `density`: the density of the fluid, in kg/m³. More than 0.

**Result:** The friction pressure gradient, in Pa/m.

**It fails when:** An input is not finite or is outside the range above (`Error::InvalidInput`). The result is too big for the number type (`Error::NoValue`).

**Method:** It uses the Darcy-Weisbach equation.
**Sources:** derived in this repository from stated equations; see [the method section](../methods/gradient.md#friction_gradient).

### `martinelli_parameter`

**In plain words:** Tells you how much the liquid dominates the pressure loss. Use it when you have the pressure loss of each phase alone.

**More detail:** The result compares phase friction through the [Lockhart–Martinelli parameter](https://en.wikipedia.org/wiki/Lockhart%E2%80%93Martinelli_parameter). It divides the square root of the liquid gradient by the square root of the gas gradient. Taking roots before dividing avoids forming a potentially extreme gradient ratio.

**How it fits:** Supply it to [`chisholm_liquid_multiplier`](#chisholm_liquid_multiplier) or [`chisholm_gas_multiplier`](#chisholm_gas_multiplier). [`lockhart_martinelli_xtt`](#lockhart_martinelli_xtt) estimates a related parameter from fluid properties and quality.

**Inputs:**
- `dp_liquid`: the friction pressure gradient of the liquid alone, in Pa/m. 0 or more.
- `dp_gas`: the friction pressure gradient of the gas alone, in the same unit. More than 0.

**Result:** The Martinelli parameter, no unit.

**It fails when:** An input is not finite or is outside the range above (`Error::InvalidInput`). The result is too big for the number type (`Error::NoValue`).

**Method:** It divides the square root of the liquid gradient by the square root of the gas gradient.
**Sources:** a definition, written in [the method section](../methods/chisholm.md#martinelli_parameter).

### `chisholm_liquid_multiplier`

**In plain words:** Tells you how many times the two-phase pressure loss is bigger than the loss of the liquid alone. Use it with the Martinelli parameter.

**More detail:** The result scales the liquid phase-alone friction gradient in the [Lockhart–Martinelli method](https://en.wikipedia.org/wiki/Lockhart%E2%80%93Martinelli_parameter). Chisholm's formula adds one, the constant divided by the parameter and the reciprocal parameter squared. The parameter must be positive because it appears in the denominator. The code checks no published validity range.

**How it fits:** Obtain the parameter with [`martinelli_parameter`](#martinelli_parameter). Use [`lockhart_martinelli_gradient`](#lockhart_martinelli_gradient) to combine the gradients directly, including zero-gradient limits.

**Inputs:**
- `martinelli`: the Martinelli parameter, no unit. More than 0.
- `c`: the Chisholm constant, no unit. 0 or more. Use one of the constants `CHISHOLM_C_TT` (20), `CHISHOLM_C_VT` (12), `CHISHOLM_C_TV` (10) or `CHISHOLM_C_VV` (5).

**Result:** The liquid multiplier, no unit.

**It fails when:** An input is not finite or is outside the range above (`Error::InvalidInput`). The result is too big for the number type (`Error::NoValue`).

**Method:** It uses the formula of Chisholm for the Lockhart-Martinelli method.
**Sources:** Chisholm (1967), locator missing, not read by anyone here (the source is still open); see [the method section](../methods/chisholm.md#chisholm_liquid_multiplier).

### `chisholm_gas_multiplier`

**In plain words:** Tells you how many times the two-phase pressure loss is bigger than the loss of the gas alone. Use it with the Martinelli parameter.

**More detail:** The result scales the gas phase-alone friction gradient in the [Lockhart–Martinelli method](https://en.wikipedia.org/wiki/Lockhart%E2%80%93Martinelli_parameter). Chisholm's formula adds one, the constant times the parameter and the parameter squared. Unlike the liquid-based multiplier, it accepts a zero parameter. The code checks no published validity range.

**How it fits:** Compare with [`chisholm_liquid_multiplier`](#chisholm_liquid_multiplier), which uses the liquid reference. [`lockhart_martinelli_gradient`](#lockhart_martinelli_gradient) returns the pressure gradient directly.

**Inputs:**
- `martinelli`: the Martinelli parameter, no unit. 0 or more.
- `c`: the Chisholm constant, no unit. 0 or more. Use one of the constants `CHISHOLM_C_TT`, `CHISHOLM_C_VT`, `CHISHOLM_C_TV` or `CHISHOLM_C_VV`.

**Result:** The gas multiplier, no unit.

**It fails when:** An input is not finite or is outside the range above (`Error::InvalidInput`). The result is too big for the number type (`Error::NoValue`).

**Method:** It uses the formula of Chisholm for the Lockhart-Martinelli method.
**Sources:** Chisholm (1967), locator missing, not read by anyone here (the source is still open); see [the method section](../methods/chisholm.md#chisholm_gas_multiplier).

### `lockhart_martinelli_gradient`

**In plain words:** Tells you the pressure loss for each metre of pipe for the gas-liquid flow, when you know the loss of each phase alone. Use it for a first design estimate.

**More detail:** The result combines the two phase-alone gradients with the [Lockhart–Martinelli method](https://en.wikipedia.org/wiki/Lockhart%E2%80%93Martinelli_parameter). It adds both gradients and a coupling term equal to Chisholm's constant times their separate square roots. This form avoids dividing by a zero phase gradient and avoids forming the product of the gradients before taking a root. The code checks no published validity range.

**How it fits:** Use [`friction_gradient`](#friction_gradient) at each phase's own mass flux to prepare the inputs. [`muller_steinhagen_heck_gradient`](#muller_steinhagen_heck_gradient) is an alternative that needs whole-flow reference gradients.

**Inputs:**
- `dp_liquid`: the friction pressure gradient of the liquid alone, in Pa/m. 0 or more.
- `dp_gas`: the friction pressure gradient of the gas alone, in the same unit. 0 or more.
- `c`: the Chisholm constant, no unit. 0 or more.

**Result:** The two-phase friction pressure gradient, in the unit of the inputs.

**It fails when:** An input is not finite or is outside the range above (`Error::InvalidInput`). The result is too big for the number type (`Error::NoValue`).

**Method:** It uses the Lockhart-Martinelli method with the constant of Chisholm.
**Sources:** Chisholm (1967), locator missing, not read by anyone here (the source is still open); see [the method section](../methods/chisholm.md#lockhart_martinelli_gradient).

### `chisholm_b_coefficient`

**In plain words:** Tells you the B coefficient that the Chisholm B method needs. It depends on the ratio of the two phase-alone losses and on the mass flux. Use it only when you want to see this number.

**More detail:** The result is the coefficient used by Chisholm's B [empirical relationship](https://en.wikipedia.org/wiki/Empirical_relationship). It chooses a formula according to mass flux and the ratio of square roots of whole-flow reference gradients. The branches use constants, inverse mass flux or inverse square-root mass flux. The code checks no published validity range.

**How it fits:** Normally [`chisholm_b_multiplier`](#chisholm_b_multiplier) computes this internally. [`chisholm_b_gradient`](#chisholm_b_gradient) also applies the resulting multiplier.

**Inputs:**
- `gamma`: the square root of the gas-only gradient divided by the square root of the liquid-only gradient, no unit. More than 0.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.

**Result:** The coefficient B, no unit.

**It fails when:** An input is not finite or is outside the range above (`Error::InvalidInput`). The result is too big for the number type (`Error::NoValue`).

**Method:** It picks a formula from ranges of `gamma` and of the mass flux.
**Sources:** Chisholm (1973), locator missing, not read by anyone here (the source is still open); see [the method section](../methods/chisholm.md#chisholm_b_coefficient).

### `chisholm_b_multiplier`

**In plain words:** Tells you how many times the two-phase pressure loss is bigger than the loss of the liquid alone, with the Chisholm B method. Use it for a design estimate.

**More detail:** The result scales the whole-flow liquid-only gradient in Chisholm's B [empirical relationship](https://en.wikipedia.org/wiki/Empirical_relationship). It combines the whole-flow gas-to-liquid gradient ratio with quality powers and the B coefficient. The stated exponent 0.25 leads to the quality powers 0.875 and 1.75 used by the implementation. The code checks no published validity range.

**How it fits:** Use [`chisholm_b_coefficient`](#chisholm_b_coefficient) to inspect the intermediate coefficient. [`chisholm_b_gradient`](#chisholm_b_gradient) multiplies this result by the liquid-only gradient.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `dp_liquid_only`: the friction pressure gradient when all the flow is liquid, in Pa/m. More than 0.
- `dp_gas_only`: the friction pressure gradient when all the flow is gas, in the same unit. More than 0.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.

**Result:** The multiplier, no unit.

**It fails when:** An input is not finite or is outside the range above (`Error::InvalidInput`). The result is too big for the number type (`Error::NoValue`).

**Method:** It uses the B method of Chisholm with an exponent of 0.25.
**Sources:** Chisholm (1973), locator missing, not read by anyone here (the source is still open); see [the method section](../methods/chisholm.md#chisholm_b_multiplier).

### `chisholm_b_gradient`

**In plain words:** Tells you the pressure loss for each metre of pipe for the gas-liquid flow, with the Chisholm B method. Use it for a design estimate.

**More detail:** The result is pressure loss per length from Chisholm's B [empirical relationship](https://en.wikipedia.org/wiki/Empirical_relationship). It computes the B multiplier and applies it to the whole-flow liquid-only gradient. It returns the liquid-only and gas-only reference gradients at the corresponding quality endpoints. The code checks no published validity range.

**How it fits:** Use [`friction_gradient`](#friction_gradient) at total mass flux for both reference gradients. [`chisholm_b_multiplier`](#chisholm_b_multiplier) exposes the scale factor separately.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `dp_liquid_only`: the friction pressure gradient when all the flow is liquid, in Pa/m. More than 0.
- `dp_gas_only`: the friction pressure gradient when all the flow is gas, in the same unit. More than 0.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.

**Result:** The two-phase friction pressure gradient, in the unit of the inputs.

**It fails when:** An input is not finite or is outside the range above (`Error::InvalidInput`). The result is too big for the number type (`Error::NoValue`).

**Method:** It multiplies the liquid-only gradient by the Chisholm B multiplier.
**Sources:** Chisholm (1973), locator missing, not read by anyone here (the source is still open); see [the method section](../methods/chisholm.md#chisholm_b_gradient).

### `friedel_multiplier`

**In plain words:** Tells you how many times the two-phase pressure loss is bigger than the loss of the whole flow as liquid. Use it when you know the friction factors of the two single-phase flows.

**More detail:** The result scales the whole-flow liquid-only gradient with Friedel's [empirical relationship](https://en.wikipedia.org/wiki/Empirical_relationship). It combines a reference-friction term with a correction for quality, density and viscosity differences. The correction also uses the squared-speed gravity comparison and the surface-force comparison described below. The code checks no published validity range.

**How it fits:** Use [`two_phase_froude_number`](#two_phase_froude_number) and [`two_phase_weber_number`](#two_phase_weber_number) to inspect those comparisons with [`homogeneous_density`](#homogeneous_density). Compare with [`gronnerud_multiplier`](#gronnerud_multiplier) for another whole-flow liquid reference.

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
**Sources:** Friedel (1979), locator missing, not read by anyone here (the source is still open); see [the method section](../methods/friedel.md#friedel_multiplier).

### `two_phase_froude_number`

**In plain words:** Tells you how strong the push of the flow is compared to gravity, for the mixture. Use it when a correlation asks for a Froude number.

**More detail:** The result compares motion with gravity using the square of the usual velocity-based [Froude number](https://en.wikipedia.org/wiki/Froude_number). It divides squared mass flux by squared density, gravity and diameter. Use the same density assumption as the correlation that needs this number.

**How it fits:** The density used inside [`friedel_multiplier`](#friedel_multiplier) comes from [`homogeneous_density`](#homogeneous_density). [`two_phase_weber_number`](#two_phase_weber_number) compares motion with surface tension instead.

**Inputs:**
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). 0 or more.
- `density`: the density of the mixture, in kg/m³. More than 0.
- `diameter`: the inside diameter of the pipe, in m. More than 0.
- `g`: the acceleration of gravity, in m/s². More than 0.

**Result:** The Froude number, no unit.

**It fails when:** An input is not finite or is outside the range above (`Error::InvalidInput`). The result is too big for the number type (`Error::NoValue`).

**Method:** It divides the square of the mass flux by gravity, diameter and the square of the density.
**Sources:** a definition, written in [the method section](../methods/friedel.md#two_phase_froude_number).

### `two_phase_weber_number`

**In plain words:** Tells you how strong the push of the flow is compared to surface tension, for the mixture. Use it when a correlation asks for a Weber number.

**More detail:** The result compares motion with surface tension through the [Weber number](https://en.wikipedia.org/wiki/Weber_number). It multiplies squared mass flux by diameter and divides by density and surface tension. Use the density required by the chosen correlation.

**How it fits:** Use [`homogeneous_density`](#homogeneous_density) to reproduce the density assumption inside [`friedel_multiplier`](#friedel_multiplier). [`two_phase_froude_number`](#two_phase_froude_number) supplies its companion gravity comparison.

**Inputs:**
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). 0 or more.
- `density`: the density of the mixture, in kg/m³. More than 0.
- `diameter`: the inside diameter of the pipe, in m. More than 0.
- `sigma`: the surface tension of the liquid, in N/m. More than 0.

**Result:** The Weber number, no unit.

**It fails when:** An input is not finite or is outside the range above (`Error::InvalidInput`). The result is too big for the number type (`Error::NoValue`).

**Method:** It divides the square of the mass flux times the diameter by surface tension and density.
**Sources:** a definition, written in [the method section](../methods/friedel.md#two_phase_weber_number).

### `muller_steinhagen_heck_gradient`

**In plain words:** Tells you the pressure loss for each metre of pipe for the gas-liquid flow, from the loss of each phase alone and the quality. Use it for a quick estimate over the whole range of the quality.

**More detail:** The result estimates friction loss per length with the Muller–Steinhagen–Heck [empirical relationship](https://en.wikipedia.org/wiki/Empirical_relationship). It blends a linear expression in quality with a cube-root liquid-share weight and a cubic gas-share term. It reaches the supplied whole-flow reference gradients at the pure-phase endpoints. The code checks no published validity range.

**How it fits:** Use [`friction_gradient`](#friction_gradient) at the total mass flux for each reference gradient. Compare with [`chisholm_b_gradient`](#chisholm_b_gradient), which uses the same reference-flow convention.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `dp_liquid_only`: the friction pressure gradient when all the flow is liquid, in Pa/m. 0 or more.
- `dp_gas_only`: the friction pressure gradient when all the flow is gas, in the same unit. 0 or more.

**Result:** The two-phase friction pressure gradient, in the unit of the inputs.

**It fails when:** An input is not finite or is outside the range above (`Error::InvalidInput`). The result is too big for the number type (`Error::NoValue`).

**Method:** It uses the interpolation of Muller-Steinhagen and Heck.
**Sources:** Muller-Steinhagen (1986), locator missing, not read by anyone here (the source is still open); see [the method section](../methods/gradient.md#muller_steinhagen_heck_gradient).

### `gronnerud_multiplier`

**In plain words:** Tells you how many times the two-phase pressure loss is bigger than the loss of the whole flow as liquid. Use it for refrigerant in a pipe.

**More detail:** The result scales whole-flow liquid-only friction with Gronnerud's [empirical relationship](https://en.wikipedia.org/wiki/Empirical_relationship). It forms a liquid-only gravity comparison from total mass flux and uses separate expressions below and above a value of 1. It combines this factor with quality powers and density and viscosity ratios. The code checks no published validity range.

**How it fits:** Use [`gronnerud_gradient`](#gronnerud_gradient) to apply the scale factor. Compare with [`friedel_multiplier`](#friedel_multiplier), which also takes surface tension and friction factors.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.
- `diameter`: the inside diameter of the pipe, in m. More than 0.
- `g`: the acceleration of gravity, in m/s². More than 0.

**Result:** The multiplier, no unit.

**It fails when:** An input is not finite or is outside the range above (`Error::InvalidInput`). The result is too big for the number type (`Error::NoValue`).

**Method:** It uses the correlation of Gronnerud. The function does not check the range of the source data.
**Sources:** Gronnerud (n.d.), locator missing, not read by anyone here (the source is still open); see [the method section](../methods/gradient.md#gronnerud_multiplier).

### `gronnerud_gradient`

**In plain words:** Tells you the pressure loss for each metre of pipe for the gas-liquid flow, with the Gronnerud method. Use it for refrigerant when you know the liquid-only loss.

**More detail:** The result is friction loss per length from Gronnerud's [empirical relationship](https://en.wikipedia.org/wiki/Empirical_relationship). It multiplies the supplied whole-flow liquid-only gradient by the Gronnerud multiplier. The code checks no published validity range.

**How it fits:** Prepare the liquid reference with [`friction_gradient`](#friction_gradient) at total mass flux. [`gronnerud_multiplier`](#gronnerud_multiplier) exposes the scale factor alone.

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
**Sources:** Gronnerud (n.d.), locator missing, not read by anyone here (the source is still open); see [the method section](../methods/gradient.md#gronnerud_gradient).

## Separated-flow quantities

In the separated-flow model, gas and liquid can move at different speeds. These functions use the void fraction to give true densities, true speeds and pressure changes.

### `void_weighted_density`

**In plain words:** Tells you the average density of the gas-liquid mixture in a piece of pipe. Use it to find the weight of the contents.

**More detail:** The result is mass per mixture volume for a supplied gas area share, a [density](https://en.wikipedia.org/wiki/Density). It weights gas density by gas area share and liquid density by the remaining share. It does not require equal phase speeds.

**How it fits:** Use it through [`hydrostatic_gradient`](#hydrostatic_gradient) for the fluid weight contribution. [`momentum_density`](#momentum_density) uses different weights to describe motion.

**Inputs:**
- `alpha`: the void fraction, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.

**Result:** The density, in the density unit of `phases`.

**It fails when:** An input is not finite or is outside the range above (`Error::InvalidInput`). The result is too big for the number type (`Error::NoValue`).

**Method:** It weights the two densities by the area share of each phase.
**Sources:** a definition, written in [the method section](../methods/separated.md#void_weighted_density).

### `momentum_density`

**In plain words:** Tells you the density that gives the right momentum (the push) of the flow. Use it for the pressure change that comes from a change of speed.

**More detail:** The result is an effective density for transport of [momentum](https://en.wikipedia.org/wiki/Momentum), meaning mass times velocity. It adds each squared mass share divided by that phase's area share and density, then takes the reciprocal. It requires nonzero area for both phases.

**How it fits:** Use [`acceleration_pressure_change`](#acceleration_pressure_change) to compare this quantity between two states. [`void_weighted_density`](#void_weighted_density) describes mixture mass per volume instead.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `alpha`: the void fraction, no unit. More than 0 and less than 1.
- `phases`: the densities and viscosities of the two phases.

**Result:** The density, in the density unit of `phases`.

**It fails when:** An input is not finite or is outside the range above (`Error::InvalidInput`). The result is too big for the number type (`Error::NoValue`).

**Method:** It uses the momentum balance of the separated-flow model.
**Sources:** derived in this repository from stated equations; see [the method section](../methods/separated.md#momentum_density).

### `acceleration_pressure_change`

**In plain words:** Tells you the pressure change that comes from the flow speeding up, for example when liquid boils along the pipe. Add it to the friction and gravity terms.

**More detail:** The result is the pressure contribution from a change in [momentum](https://en.wikipedia.org/wiki/Momentum) flow between inlet and outlet. It subtracts mass flux squared divided by inlet momentum density from the corresponding outlet term. A negative result represents pressure recovery from this contribution. It gives a pressure difference rather than pressure loss per unit length.

**How it fits:** It calls [`momentum_density`](#momentum_density) for each state. Use [`homogeneous_acceleration_pressure_change`](#homogeneous_acceleration_pressure_change) for the equal-speed assumption, including pure-phase endpoints.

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
**Sources:** derived in this repository from stated equations; see [the method section](../methods/separated.md#acceleration_pressure_change).

### `homogeneous_acceleration_pressure_change`

**In plain words:** Tells you the pressure change that comes from the flow speeding up, when gas and liquid move at the same speed. Use it for a simple estimate.

**More detail:** The result is the pressure contribution from changing speed in the equal-speed model of [two-phase flow](https://en.wikipedia.org/wiki/Two-phase_flow). It compares mass flux squared divided by homogeneous density at outlet and inlet. A negative result represents pressure recovery from this contribution. Unlike the separated form, it accepts pure-phase quality endpoints.

**How it fits:** It uses [`homogeneous_density`](#homogeneous_density) at each state. Use [`acceleration_pressure_change`](#acceleration_pressure_change) when independent gas area shares are available.

**Inputs:**
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.
- `x_in`: the quality at the inlet, no unit. From 0 to 1, both included.
- `phases_in`: the phase properties at the inlet.
- `x_out`: the quality at the outlet, no unit. From 0 to 1, both included.
- `phases_out`: the phase properties at the outlet.

**Result:** The pressure change, in Pa.

**It fails when:** An input is not finite or is outside the range above (`Error::InvalidInput`). The result is too big for the number type (`Error::NoValue`).

**Method:** It takes the change of the momentum flux with the homogeneous density.
**Sources:** derived in this repository from stated equations; see [the method section](../methods/separated.md#homogeneous_acceleration_pressure_change).

### `hydrostatic_gradient`

**In plain words:** Tells you the pressure change for each metre of pipe that comes from the weight of the fluid. Use it for a pipe that goes up or down.

**More detail:** The result is the pressure contribution per length caused by fluid weight, or [hydrostatic pressure](https://en.wikipedia.org/wiki/Hydrostatics). It multiplies the area-weighted mixture density by gravity and the sine of pipe angle. A horizontal pipe gives zero, and a descending pipe gives a negative contribution.

**How it fits:** It uses [`void_weighted_density`](#void_weighted_density). Combine it with a friction estimate such as [`lockhart_martinelli_gradient`](#lockhart_martinelli_gradient) using a consistent sign convention.

**Inputs:**
- `alpha`: the void fraction, no unit. From 0 to 1, both included.
- `phases`: the densities and viscosities of the two phases.
- `g`: the acceleration of gravity, in m/s². More than 0.
- `sin_angle`: the sine of the angle of the pipe above horizontal, no unit. From -1 (straight down) to 1 (straight up).

**Result:** The pressure gradient, in Pa/m.

**It fails when:** An input is not finite or is outside the range above (`Error::InvalidInput`). The result is too big for the number type (`Error::NoValue`).

**Method:** It multiplies the mixture density by gravity and by the sine of the angle.
**Sources:** derived in this repository from stated equations; see [the method section](../methods/separated.md#hydrostatic_gradient).

### `gas_velocity`

**In plain words:** Tells you how fast the gas really moves in the pipe. Use it when you know the void fraction.

**More detail:** The result is actual gas speed in its occupied area in [two-phase flow](https://en.wikipedia.org/wiki/Two-phase_flow). It divides gas mass flux by gas density and gas area share. It rejects zero and unit area share even when a corresponding mass share is zero.

**How it fits:** Obtain an area estimate with [`zivi_void_fraction`](#zivi_void_fraction) or another void model. [`superficial_gas_velocity`](#superficial_gas_velocity) expresses the same flow over the whole pipe area.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `alpha`: the void fraction, no unit. More than 0 and less than 1.
- `phases`: the densities and viscosities of the two phases.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). 0 or more.

**Result:** The gas speed, in m/s.

**It fails when:** An input is not finite or is outside the range above (`Error::InvalidInput`). The result is too big for the number type (`Error::NoValue`).

**Method:** It divides the gas mass flux by the gas density and by the area share of the gas.
**Sources:** derived in this repository from stated equations; see [the method section](../methods/separated.md#gas_velocity).

### `liquid_velocity`

**In plain words:** Tells you how fast the liquid really moves in the pipe. Use it when you know the void fraction.

**More detail:** The result is actual liquid speed in its occupied area in [two-phase flow](https://en.wikipedia.org/wiki/Two-phase_flow). It divides liquid mass flux by liquid density and the area share left for liquid. It rejects zero and unit gas area share.

**How it fits:** Use the same area estimate as [`gas_velocity`](#gas_velocity) to compare phase speeds. [`superficial_liquid_velocity`](#superficial_liquid_velocity) uses the whole pipe area instead.

**Inputs:**
- `x`: the quality, no unit. From 0 to 1, both included.
- `alpha`: the void fraction, no unit. More than 0 and less than 1.
- `phases`: the densities and viscosities of the two phases.
- `mass_flux`: the total mass flow for each unit of pipe cross-section, in kg/(m² s). 0 or more.

**Result:** The liquid speed, in m/s.

**It fails when:** An input is not finite or is outside the range above (`Error::InvalidInput`). The result is too big for the number type (`Error::NoValue`).

**Method:** It divides the liquid mass flux by the liquid density and by the area share of the liquid.
**Sources:** derived in this repository from stated equations; see [the method section](../methods/separated.md#liquid_velocity).

### `homogeneous_void_fraction_batch`

**In plain words:** Does `homogeneous_void_fraction` for a whole slice of qualities in one call. Each result has the same bits as the single call.

**More detail:** The output contains gas area shares from [batch calculations](https://en.wikipedia.org/wiki/Array_programming) of the single-value method. It applies the same arithmetic order to each entry and records an individual result or error. Empty matching input and output lists are valid. It checks all lengths before writing any output.

**How it fits:** Use [`homogeneous_void_fraction`](#homogeneous_void_fraction) for one value or its input and result units. [`batch_kernel`](#batch_kernel) names the selected arithmetic engine.

**Inputs:** a slice `x` of qualities, `phases`, and an output slice of the same length. A wrong length gives `BatchError`, and nothing is written.

**Result:** `Ok(())` after filling the output list with one result or error per entry (gas area fraction, no unit).

**It fails when:** Input and output lengths differ (`BatchError::LengthMismatch`), before any output is written. A bad quality or slip ratio produces `Error::InvalidInput` in that entry; other entries are still calculated.

**Method:** It applies the single-value arithmetic to each entry in bounded groups, preserving its operation order.
**Sources:** same method as `homogeneous_void_fraction`.

### `homogeneous_density_batch`

**In plain words:** Does `homogeneous_density` for a whole slice of qualities in one call. Each result has the same bits as the single call.

**More detail:** The output contains mixture densities from [batch calculations](https://en.wikipedia.org/wiki/Array_programming) of the single-value method. It applies the same arithmetic order to each entry and records an individual result or error. Empty matching input and output lists are valid. It checks all lengths before writing any output.

**How it fits:** Use [`homogeneous_density`](#homogeneous_density) for one value or its input and result units. [`batch_kernel`](#batch_kernel) names the selected arithmetic engine.

**Inputs:** a slice `x` of qualities, `phases`, and an output slice of the same length. A wrong length gives `BatchError`, and nothing is written.

**Result:** `Ok(())` after filling the output list with one result or error per entry (density unit of `phases`).

**It fails when:** Input and output lengths differ (`BatchError::LengthMismatch`), before any output is written. A bad quality or slip ratio produces `Error::InvalidInput` in that entry; other entries are still calculated.

**Method:** It applies the single-value arithmetic to each entry in bounded groups, preserving its operation order.
**Sources:** same method as `homogeneous_density`.

### `mcadams_viscosity_batch`

**In plain words:** Does `mcadams_viscosity` for a whole slice of qualities in one call. Each result has the same bits as the single call.

**More detail:** The output contains mixture viscosities from [batch calculations](https://en.wikipedia.org/wiki/Array_programming) of the single-value method. It applies the same arithmetic order to each entry and records an individual result or error. Empty matching input and output lists are valid. It checks all lengths before writing any output.

**How it fits:** Use [`mcadams_viscosity`](#mcadams_viscosity) for one value or its input and result units. [`batch_kernel`](#batch_kernel) names the selected arithmetic engine.

**Inputs:** a slice `x` of qualities, `phases`, and an output slice of the same length. A wrong length gives `BatchError`, and nothing is written.

**Result:** `Ok(())` after filling the output list with one result or error per entry (viscosity unit of `phases`).

**It fails when:** Input and output lengths differ (`BatchError::LengthMismatch`), before any output is written. A bad quality or slip ratio produces `Error::InvalidInput` in that entry; other entries are still calculated.

**Method:** It applies the single-value arithmetic to each entry in bounded groups, preserving its operation order.
**Sources:** same method as `mcadams_viscosity`.

### `slip_void_fraction_batch`

**In plain words:** Does `slip_void_fraction` for a whole slice of qualities and slip ratios in one call. Each result has the same bits as the single call.

**More detail:** The output contains gas area shares from [batch calculations](https://en.wikipedia.org/wiki/Array_programming) of the single-value method. It applies the same arithmetic order to each entry and records an individual result or error. Empty matching input and output lists are valid. It checks all lengths before writing any output.

**How it fits:** Use [`slip_void_fraction`](#slip_void_fraction) for one value or its input and result units. [`batch_kernel`](#batch_kernel) names the selected arithmetic engine.

**Inputs:** slices `x` and `slip` of the same length, `phases`, and an output slice of that length. A wrong length gives `BatchError`, and nothing is written.

**Result:** `Ok(())` after filling the output list with one result or error per entry (gas area fraction, no unit).

**It fails when:** Input and output lengths differ (`BatchError::LengthMismatch`), before any output is written. A bad quality or slip ratio produces `Error::InvalidInput` in that entry; other entries are still calculated.

**Method:** It applies the single-value arithmetic to each entry in bounded groups, preserving its operation order.
**Sources:** same method as `slip_void_fraction`.

### `batch_kernel`

**In plain words:** Tells you which kernel the batch functions use: `scalar` without the `simd` feature or when SIMD is unavailable, `neon` on AArch64 with available SIMD, or `avx2` on other supported processors with available SIMD.

**More detail:** The result names the arithmetic engine used by [batch calculations](https://en.wikipedia.org/wiki/Array_programming). The default build returns `scalar`, which handles one value at a time. With the optional `simd` feature, the crate returns `avx2` on x86-64 processors that support AVX2, or `neon` on ARM64 processors. Other targets, and processors without the required SIMD support, return `scalar`.

**How it fits:** It describes the engine used by [`homogeneous_void_fraction_batch`](#homogeneous_void_fraction_batch) and [`homogeneous_density_batch`](#homogeneous_density_batch).

**Inputs:** None.

**Result:** The engine name: `scalar`, `avx2` or `neon`, as described above.

**It fails when:** It does not return an error.

**Method:** It checks the build feature and processor support, then returns the selected engine name.
**Sources:** a definition, written in [the method section](../methods/batch.md#batch_kernel).

## Boiling and condensation

These functions live in `boiling_condensation`; use that module name before the function name in Rust.
A [heat transfer coefficient](https://en.wikipedia.org/wiki/Heat_transfer_coefficient) relates heat flow per area to a temperature difference.
[Reduced pressure](https://en.wikipedia.org/wiki/Reduced_properties) is pressure divided by the fluid's critical pressure.
The code checks input domains but does not check published correlation validity ranges.

### `thom_void_fraction`

**In plain words:** Estimates the gas area share from the gas mass share and a supplied coefficient.

**More detail:** The Thom expression converts quality to area share with a coefficient that weights the gas contribution. It multiplies quality by that coefficient. It divides this product by one plus quality times the difference between the coefficient and one. It models [two-phase flow](https://en.wikipedia.org/wiki/Two-phase_flow) without looking up a pressure-dependent coefficient table. Use the implemented expression to choose the coefficient convention rather than treating it as an interchangeable measured speed ratio.

**How it fits:** Compare with [`slip_void_fraction`](#slip_void_fraction), which explicitly uses the gas-to-liquid speed ratio and both densities. [`thom_boiling_superheat`](#thom_boiling_superheat) estimates a temperature difference rather than area share.

**Inputs:** `x`: quality from 0 to 1; `gamma`: a positive coefficient; both finite and without units.

**Result:** Gas area share, no unit, from 0 to 1 for ordinary finite arithmetic.

**It fails when:** An input is not finite or outside its domain (`Error::InvalidInput`, checking `x` then `gamma`). A nonfinite result gives `Error::NoValue`.

**Method:** `gamma * x / (1 + x * (gamma - 1))`.
**Sources:** derived in this repository from stated equations; see [the method section](../methods/boiling_condensation.md#thom_void_fraction).

### `thom_boiling_superheat`

**In plain words:** Estimates how much hotter a water-boiling wall is than the boiling temperature.

**More detail:** The result is a wall temperature difference for water in [nucleate boiling](https://en.wikipedia.org/wiki/Nucleate_boiling), where bubbles form at the heated wall. Thom's method scales with the square root of heat flow per area. It reduces this estimate by an exponential factor as pressure increases. The code does not check a published pressure range.

**How it fits:** [`cooper_pool_boiling_htc`](#cooper_pool_boiling_htc) estimates a heat transfer coefficient instead. [`equilibrium_quality`](#equilibrium_quality) uses enthalpies to estimate gas mass share.

**Inputs:** Finite `heat_flux >= 0` in W/m² and `pressure >= 0` in Pa.

**Result:** Wall superheat in K.

**It fails when:** An input is not finite or is negative (`Error::InvalidInput`, checking heat flux then pressure). A nonfinite result gives `Error::NoValue`.

**Method:** `0.02265 * sqrt(heat_flux) * exp(-pressure / 8.7e6)`.
**Sources:** Thom (1965), locator missing, not read by anyone here (the source is still open); see [the method section](../methods/boiling_condensation.md#thom_boiling_superheat).

### `cooper_pool_boiling_htc`

**In plain words:** Estimates how readily a boiling pool transfers heat from a heated surface.

**More detail:** The result relates heat flow per area to wall temperature difference in [nucleate boiling](https://en.wikipedia.org/wiki/Nucleate_boiling). Cooper's method combines powers of reduced pressure, heat flux and mass per mole, called [molar mass](https://en.wikipedia.org/wiki/Molar_mass). Surface roughness changes the pressure exponent through a base-ten logarithm. The code checks no published validity range.

**How it fits:** Compare with [`thom_boiling_superheat`](#thom_boiling_superheat) for a water-specific temperature-difference estimate. [`chen_suppression_factor`](#chen_suppression_factor) describes a correction used when boiling occurs in moving flow.

**Inputs:** Finite `p_r` strictly between 0 and 1; positive `roughness_um` in micrometres, `molar_mass` in g/mol and `heat_flux` in W/m².

**Result:** Heat transfer coefficient in W/(m² K).

**It fails when:** An input is not finite or outside its domain (`Error::InvalidInput`, in argument order). A nonfinite result gives `Error::NoValue`.

**Method:** `55 * p_r^(0.12 - 0.2 log10(roughness_um)) * (-log10(p_r))^(-0.55) * molar_mass^(-0.5) * heat_flux^0.67`.
**Sources:** Cooper (1984), locator missing, not read by anyone here (the source is still open); see [the method section](../methods/boiling_condensation.md#cooper_pool_boiling_htc).

### `chen_enhancement_factor`

**In plain words:** Estimates the factor used to increase the moving-liquid part of a boiling heat transfer estimate.

**More detail:** The result is Chen's correction for the part of heat transport caused by moving fluid, or [convection](https://en.wikipedia.org/wiki/Convection_(heat_transfer)). It stays at one when the reciprocal Martinelli parameter is small enough. Otherwise it applies a fixed power to a shifted reciprocal parameter. The code checks no published validity range.

**How it fits:** Obtain its input from [`lockhart_martinelli_xtt`](#lockhart_martinelli_xtt). Use it alongside [`chen_suppression_factor`](#chen_suppression_factor) when assembling a Chen calculation outside this function.

**Inputs:** Finite positive `x_tt`, the Martinelli parameter, no unit.

**Result:** Enhancement factor, no unit, at least 1 for ordinary finite arithmetic.

**It fails when:** `x_tt` is not finite or positive (`Error::InvalidInput`). A nonfinite result gives `Error::NoValue`.

**Method:** Return 1 if `1 / x_tt <= 0.1`; otherwise return `2.35 * (1 / x_tt + 0.213)^0.736`.
**Sources:** Chen (1966), locator missing, not read by anyone here (the source is still open); see [the method section](../methods/boiling_condensation.md#chen_enhancement_factor).

### `chen_suppression_factor`

**In plain words:** Estimates how much moving flow reduces the bubble-forming part of a boiling heat transfer estimate.

**More detail:** The result is Chen's reduction factor for [nucleate boiling](https://en.wikipedia.org/wiki/Nucleate_boiling). It decreases as the supplied flow measure increases. This measure compares motion with viscous resistance and is called a [Reynolds number](https://en.wikipedia.org/wiki/Reynolds_number). The caller supplies the already scaled value, and the code checks no published validity range.

**How it fits:** Use [`chen_enhancement_factor`](#chen_enhancement_factor) to obtain the companion factor. Apply its required scaling to the Reynolds input before this call.

**Inputs:** Finite `re_tp >= 0`, no unit, already scaled by the enhancement factor raised to 1.25.

**Result:** Suppression factor, no unit; zero input gives 1, and increasing input reduces the result toward zero.

**It fails when:** `re_tp` is not finite or is negative (`Error::InvalidInput`). A nonfinite result gives `Error::NoValue`.

**Method:** `1 / (1 + 2.53e-6 * re_tp^1.17)`.
**Sources:** Chen (1966), locator missing, not read by anyone here (the source is still open); see [the method section](../methods/boiling_condensation.md#chen_suppression_factor).

### `nusselt_vertical_condensation_htc`

**In plain words:** Estimates heat transfer through a liquid film formed when vapour condenses on a vertical plate.

**More detail:** The result is a mean heat transfer coefficient for [film condensation](https://en.wikipedia.org/wiki/Condensation). Nusselt's method balances gravity-driven film flow with heat passing through the film. It takes a fourth root of grouped fluid properties, plate height and wall temperature difference. The model assumes smooth layered flow, called [laminar flow](https://en.wikipedia.org/wiki/Laminar_flow), with no drag from the vapour; the code does not check this flow condition.

**How it fits:** [`shah_condensation_htc`](#shah_condensation_htc) estimates condensation inside a tube instead. These coefficients describe heat transfer, whereas [`hydrostatic_gradient`](#hydrostatic_gradient) describes a pressure contribution from fluid weight.

**Inputs:** All finite and positive: `rho_liquid` and `rho_gas` in kg/m³, with `rho_gas < rho_liquid`; `mu_liquid` in Pa s; liquid thermal conductivity `k_liquid` in W/(m K); latent heat `h_fg` in J/kg; `g` in m/s²; plate height `length` in m; wall subcooling `delta_t` in K. Thermal conductivity measures heat flow through a temperature gradient; latent heat is energy per mass released by condensation; subcooling is how far the wall is below the condensation temperature.

**Result:** Mean heat transfer coefficient in W/(m² K).

**It fails when:** An input is not finite or outside its domain (`Error::InvalidInput`, in argument order). A nonfinite result gives `Error::NoValue`.

**Method:** `0.943 * (rho_liquid * (rho_liquid - rho_gas) * g * h_fg * k_liquid^3 / (mu_liquid * length * delta_t))^(1/4)`, with the products grouped as in the implementation.
**Sources:** Nusselt (1916), locator missing, not read by anyone here (the source is still open); see [the method section](../methods/boiling_condensation.md#nusselt_vertical_condensation_htc).

### `shah_condensation_htc`

**In plain words:** Estimates heat transfer during condensation inside a tube from a liquid-only reference coefficient.

**More detail:** The result scales the whole-flow liquid reference for Shah's [condensation](https://en.wikipedia.org/wiki/Condensation) model. It combines powers of gas mass share and liquid mass share with reduced pressure. The expression returns the reference coefficient at zero quality and zero at unit quality. The code checks no published validity range.

**How it fits:** Compare with [`nusselt_vertical_condensation_htc`](#nusselt_vertical_condensation_htc) for a vertical plate. [`equilibrium_quality`](#equilibrium_quality) can supply a quality estimate if it lies in the required interval.

**Inputs:** Finite `h_liquid >= 0` in W/(m² K), for the whole flow as liquid; `x` from 0 to 1; `p_r` strictly between 0 and 1; the last two have no unit.

**Result:** Heat transfer coefficient in W/(m² K).

**It fails when:** An input is not finite or outside its domain (`Error::InvalidInput`, checking `h_liquid`, `x`, then `p_r`). A nonfinite result gives `Error::NoValue`.

**Method:** `h_liquid * ((1 - x)^0.8 + 3.8 * x^0.76 * (1 - x)^0.04 / p_r^0.38)`.
**Sources:** Shah (1979), locator missing, not read by anyone here (the source is still open); see [the method section](../methods/boiling_condensation.md#shah_condensation_htc).

## Critical flow and fittings

These functions live in `critical_fittings`; use that module name before the function name in Rust.
[Critical flow](https://en.wikipedia.org/wiki/Choked_flow) is flow limited by conditions at a restriction.
A fitting is a pipe part such as an elbow or valve that contributes a local pressure loss.
The code checks input domains but does not check published correlation validity ranges.

### `critical_pressure_ratio_leung`

**In plain words:** Estimates critical pressure divided by upstream reference pressure from a supplied flow parameter.

**More detail:** The result is the pressure ratio for Leung's omega method of [critical flow](https://en.wikipedia.org/wiki/Choked_flow). It takes omega as an input rather than deriving it from fluid properties. The code repeatedly halves an interval containing the solution, called [bisection](https://en.wikipedia.org/wiki/Bisection_method). It stops after at most 200 steps or when rounding prevents the midpoint from moving; this is not a bound on physical prediction error.

**How it fits:** [`critical_mass_flux_leung`](#critical_mass_flux_leung) uses this ratio to estimate critical mass flux. [`critical_slip_ratio_fauske`](#critical_slip_ratio_fauske) provides a separate critical-flow speed-ratio estimate.

**Inputs:** Finite positive omega parameter `w`, no unit.

**Result:** Critical pressure ratio, no unit, intended between 0 and 1.

**It fails when:** `w` is not finite or positive (`Error::InvalidInput`). The function checks whether its final value is finite (`Error::NoValue`); it does not report convergence or validate the physical applicability of `w`.

**Method:** Find a root in `(0, 1)` of `r^2 + (w^2 - 2 * w) * (1 - r)^2 + 2 * w^2 * ln(r) + 2 * w^2 * (1 - r) = 0` by interval halving.
**Sources:** Leung (1986), locator missing, not read by anyone here (the source is still open); see [the method section](../methods/critical_fittings.md#critical_pressure_ratio_leung).

### `critical_mass_flux_leung`

**In plain words:** Estimates the limiting mass flow per pipe area from upstream properties and the supplied omega parameter.

**More detail:** The result is Leung's mass flux estimate for [critical flow](https://en.wikipedia.org/wiki/Choked_flow). It multiplies the critical pressure ratio by the square root of upstream pressure times upstream density divided by omega. The upstream values describe the reference state with flow brought to rest, called the stagnation state. The code checks no published validity range.

**How it fits:** It obtains the ratio from [`critical_pressure_ratio_leung`](#critical_pressure_ratio_leung). [`total_superficial_velocity`](#total_superficial_velocity) converts a supplied mass flux to volume flow per area under its stated inputs.

**Inputs:** Finite positive `w` without units, stagnation pressure `p0` in Pa and stagnation density `rho0` in kg/m³.

**Result:** Critical mass flux in kg/(m² s).

**It fails when:** An input is not finite or positive (`Error::InvalidInput`, in argument order). A nonfinite result gives `Error::NoValue`.

**Method:** `r * sqrt(p0 * rho0 / w)`, using the Leung critical pressure ratio `r`.
**Sources:** Leung (1986), locator missing, not read by anyone here (the source is still open); see [the method section](../methods/critical_fittings.md#critical_mass_flux_leung).

### `critical_slip_ratio_fauske`

**In plain words:** Estimates gas speed divided by liquid speed for the Fauske critical-flow model.

**More detail:** The result is Fauske's [slip ratio](https://en.wikipedia.org/wiki/Slip_ratio_(gas%E2%80%93liquid_flow)) estimate. It takes the square root of liquid density divided by gas density. Equal densities give a ratio of 1. The code checks no published validity range.

**How it fits:** Compare with [`critical_slip_ratio_moody`](#critical_slip_ratio_moody), which uses a cube root. [`fauske_void_fraction`](#fauske_void_fraction) uses the same density-based speed-ratio idea to estimate area share.

**Inputs:** Finite positive `rho_liquid` and `rho_gas` in one density unit (kg/m³ with SI inputs), with `rho_liquid >= rho_gas`.

**Result:** Slip ratio, no unit, at least 1 for finite arithmetic.

**It fails when:** A density is not finite or positive, or gas density exceeds liquid density (`Error::InvalidInput`, checking liquid first). A nonfinite result gives `Error::NoValue`.

**Method:** `sqrt(rho_liquid / rho_gas)`.
**Sources:** Fauske (1962), locator missing, not read by anyone here (the source is still open); see [the method section](../methods/critical_fittings.md#critical_slip_ratio_fauske).

### `critical_slip_ratio_moody`

**In plain words:** Estimates gas speed divided by liquid speed for the Moody critical-flow model.

**More detail:** The result is Moody's [slip ratio](https://en.wikipedia.org/wiki/Slip_ratio_(gas%E2%80%93liquid_flow)) estimate. It raises the liquid-to-gas density ratio to the power one third. For unequal densities it gives a lower speed ratio than the square-root model. The code checks no published validity range.

**How it fits:** Compare with [`critical_slip_ratio_fauske`](#critical_slip_ratio_fauske). [`zivi_void_fraction`](#zivi_void_fraction) uses a cube-root speed ratio to estimate area share.

**Inputs:** Finite positive `rho_liquid` and `rho_gas` in one density unit (kg/m³ with SI inputs), with `rho_liquid >= rho_gas`.

**Result:** Slip ratio, no unit, at least 1 for finite arithmetic.

**It fails when:** A density is not finite or positive, or gas density exceeds liquid density (`Error::InvalidInput`, checking liquid first). A nonfinite result gives `Error::NoValue`.

**Method:** `(rho_liquid / rho_gas)^(1/3)`.
**Sources:** Moody (1965), locator missing, not read by anyone here (the source is still open); see [the method section](../methods/critical_fittings.md#critical_slip_ratio_moody).

### `fitting_multiplier_homogeneous`

**In plain words:** Estimates a local fitting-loss multiplier when both phases move at one speed.

**More detail:** The result scales a liquid-reference fitting loss under the equal-speed model of [two-phase flow](https://en.wikipedia.org/wiki/Two-phase_flow). It multiplies quality by the difference between the density ratio and one, then adds one. Its quality endpoints give 1 and the liquid-to-gas density ratio. The code checks no published validity range.

**How it fits:** [`fitting_multiplier_chisholm`](#fitting_multiplier_chisholm) provides an alternative with a supplied coefficient. These local-loss factors have a different role from the pipe-length friction estimate in [`lockhart_martinelli_gradient`](#lockhart_martinelli_gradient).

**Inputs:** Finite `x` from 0 to 1; finite positive `rho_liquid` and `rho_gas` in one density unit (kg/m³ with SI inputs), with `rho_liquid >= rho_gas`.

**Result:** Fitting-loss multiplier, no unit.

**It fails when:** An input is not finite or outside its domain (`Error::InvalidInput`, in argument order). A nonfinite result gives `Error::NoValue`.

**Method:** `1 + x * (rho_liquid / rho_gas - 1)`.
**Sources:** derived in this repository from stated equations; see [the method section](../methods/critical_fittings.md#fitting_multiplier_homogeneous).

### `fitting_multiplier_chisholm`

**In plain words:** Estimates a local fitting-loss multiplier from quality, densities and a coefficient you supply.

**More detail:** The result is the Chisholm B-form fitting [empirical relationship](https://en.wikipedia.org/wiki/Empirical_relationship). It combines a mixed gas-liquid quality term and squared quality, then scales by the density ratio minus one. The caller supplies the coefficient; the function contains no coefficient table. The code checks no published validity range.

**How it fits:** Setting `b = 1` gives the same mathematical expression as [`fitting_multiplier_homogeneous`](#fitting_multiplier_homogeneous). [`chisholm_b_coefficient`](#chisholm_b_coefficient) belongs to the pipe-friction method and is not a fitting-coefficient lookup.

**Inputs:** Finite `x` from 0 to 1; finite positive `rho_liquid` and `rho_gas` in one density unit (kg/m³ with SI inputs), with `rho_liquid >= rho_gas`; finite `b >= 0`, no unit.

**Result:** Fitting-loss multiplier, no unit.

**It fails when:** An input is not finite or outside its domain (`Error::InvalidInput`, in argument order). A nonfinite result gives `Error::NoValue`.

**Method:** `1 + (rho_liquid / rho_gas - 1) * (b * x * (1 - x) + x^2)`.
**Sources:** no source named (the source is still open); see [the method section](../methods/critical_fittings.md#fitting_multiplier_chisholm).

## Numbers with an uncertainty

Each function below also has a form with the ending `_u` and a form with the ending `_propagate`. The plain call above does not change. The `_u` form takes one measured number (value and standard deviation) for each real input, in the order of the plain function, and gives the same value as the plain call with its standard deviation. The phases are made with `Phases::new_u`. The `_propagate` form takes arrays of values and standard deviations and an optional correlation matrix, and also gives the gradient. The input limits are the limits of the plain call. When the nominal value plus or minus 2 standard deviations leaves the limit of an input, the result has the warning `near_limit` that names the input. The list below names, for each function, the limits that give a warning and the places where the formula changes: a corner (the result is given with the warning and the larger standard deviation) or a jump (that output is unavailable and the reason names the input). Where a function has none, the line says so. Functions that are not in the scope table take plain numbers only: the batch functions (they take slices) and the helpers. See [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md).

- `critical_pressure_ratio_leung_u`: the slope of the root uses the implicit derivative of the equation. Limit: `w > 0`.
- `critical_mass_flux_leung_u`: limits `w`, `p0`, `rho0` all above 0.
- `critical_slip_ratio_fauske_u`, `critical_slip_ratio_moody_u`: limits: `rho_gas` not above `rho_liquid`.
- `fitting_multiplier_homogeneous_u`, `fitting_multiplier_chisholm_u`: limits: `x` from 0 to 1, `b >= 0`.
- `drift_flux_quality_u`, `total_superficial_velocity_u`, `superficial_gas_velocity_u`, `superficial_liquid_velocity_u`: limits: `x` or `alpha` from 0 to 1, the phases, `mass_flux >= 0`.
- `equilibrium_quality_u`: limit: `h_gas` above `h_liquid`.
- `homogeneous_void_fraction_u`, `homogeneous_density_u`, `mcadams_viscosity_u`, `lockhart_martinelli_xtt_u`, `slip_void_fraction_u`: limits: `x` from 0 to 1, `slip > 0` for the last, and the phases. The four numbers of the phases are inputs with their own standard deviation. `lockhart_martinelli_xtt_u` has an infinite slope at `x = 0`. Results agree with the Go and Excel forms.
- `slip_quality_u`, `slip_ratio_u`: limits: `x` and `alpha` from 0 to 1 (`slip_ratio` needs both strictly inside).
- `friedel_multiplier_u`: limits: `x` from 0 to 1 and the phases. At `x = 0`, `x = 1`, or `mu_gas = mu_liquid` the slope is infinite: with a standard deviation above 0 for that input the output is unavailable and the reason names the input; inside the range near that edge the result is normal with `near_limit`.
- `two_phase_froude_number_u`, `two_phase_weber_number_u`: limits: `mass_flux >= 0`; `density`, `diameter`, `g` or `sigma` above 0. The slopes are finite everywhere in the range.
- `friction_gradient_u`: limits: `darcy_f`, `diameter`, `density` above 0, `mass_flux >= 0`.
- `muller_steinhagen_heck_gradient_u`: limits: `x` from 0 to 1, `dp_liquid_only >= 0`, `dp_gas_only >= 0`. At `x = 1` the slope in `x` is infinite: with a standard deviation above 0 on `x` the output is unavailable and the reason names `x`; inside the range near that edge the result is normal with `near_limit`.
- `gronnerud_multiplier_u`, `gronnerud_gradient_u`: limits: `x` from 0 to 1, `mass_flux`, `diameter`, `g` above 0 and the phases. Corner at Froude number 1 (the value is continuous, the slope changes): within 2 standard deviations of the Froude number from 1 the result has `near_limit` and the standard deviation of the side with the larger one plus the step. No output is unavailable.
- `void_weighted_density_u`, `momentum_density_u`, `hydrostatic_gradient_u`, `gas_velocity_u`, `liquid_velocity_u`: limits: `x` and `alpha` from 0 to 1 (`momentum_density`, `gas_velocity` and `liquid_velocity` need `alpha` strictly inside), `sin_angle` from -1 to 1, `g > 0`, `mass_flux >= 0`, and the phases.
- `acceleration_pressure_change_u`, `homogeneous_acceleration_pressure_change_u`: limits: `mass_flux > 0`, `x_in`, `x_out` (and for the first `alpha_in`, `alpha_out`) from 0 to 1, and the phases at inlet and outlet.
- `drift_flux_void_fraction_u`: limits: `x` from 0 to 1, `mass_flux > 0`, `c0 >= 1`, `drift_velocity >= 0` and the phases.
- `zivi_void_fraction_u`, `chisholm_void_fraction_u`, `smith_void_fraction_u`, `armand_void_fraction_u`, `fauske_void_fraction_u`, `huq_loth_void_fraction_u`, `gregory_scott_void_fraction_u`: limits: `x` from 0 to 1 and the phases. No corner and no jump: the formulas have no seam, and the slopes are finite on the whole range.
- `lockhart_martinelli_void_fraction_u`, `baroczy_void_fraction_u`, `dix_void_fraction_u`: limits: `x` from 0 to 1 and the phases (`dix` also needs `sigma`, `mass_flux` and `g` above 0). The slope in `x` is infinite at `x = 0` and `x = 1` (for `dix` at `x = 1`): with a standard deviation above 0 on `x` there, the output is unavailable and the reason names `x`; inside the range near that edge the result is normal with `near_limit`.
- `rouhani_axelsson_void_fraction_u`, `nicklin_wilkes_davidson_void_fraction_u`, `rouhani_axelsson_2_void_fraction_u`: limits: `x` from 0 to 1, `mass_flux`, `g` (and `sigma` or `diameter` where the function has them) above 0, and the phases. No corner and no jump.
- `thom_void_fraction_u`: limits: `x` from 0 to 1, `gamma > 0`. No corner and no jump.
- `thom_boiling_superheat_u`: limits: `heat_flux >= 0`, `pressure >= 0`. No corner and no jump.
- `cooper_pool_boiling_htc_u`: limits: `p_r` strictly between 0 and 1, `roughness_um`, `molar_mass`, `heat_flux` above 0. No corner and no jump.
- `chen_enhancement_factor_u`: limit: `x_tt > 0`. Jump where `1/x_tt = 0.1` (`x_tt = 10`): the formula changes and the value steps. Within 2 standard deviations of `x_tt` of that point the output is unavailable and the reason names `x_tt`.
- `chen_suppression_factor_u`: limit: `re_tp >= 0`. No corner and no jump.
- `nusselt_vertical_condensation_htc_u`: limits: all eight inputs above 0. No corner and no jump.
- `shah_condensation_htc_u`: limits: `h_liquid >= 0`, `x` from 0 to 1, `p_r` strictly between 0 and 1. No corner and no jump.
- `martinelli_parameter_u`, `chisholm_liquid_multiplier_u`, `chisholm_gas_multiplier_u`, `lockhart_martinelli_gradient_u`: limits: `dp_liquid >= 0`, `dp_gas > 0` for the first; `martinelli > 0` (liquid) or `>= 0` (gas) and `c >= 0` for the multipliers; `dp_liquid`, `dp_gas`, `c >= 0` for the gradient. No corner and no jump.
- `chisholm_b_coefficient_u`, `chisholm_b_multiplier_u`, `chisholm_b_gradient_u`: limits: `gamma > 0`, `mass_flux > 0`; the last two also need `x` from 0 to 1 and `dp_liquid_only`, `dp_gas_only` above 0. The coefficient is a table, so the formula changes at `gamma = 9.5`, `gamma = 28` and at mass fluxes 500, 600 and 1900. Corner: `mass_flux = 500` with `gamma <= 9.5` (the value is continuous, the slope changes): the result has `near_limit` and the larger standard deviation plus the step. Every other seam is a jump: within 2 standard deviations the output is unavailable and the reason names `gamma` or `mass_flux`.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fluid-twophase/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
