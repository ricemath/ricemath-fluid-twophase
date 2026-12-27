// DO NOT EDIT: written by tools/gen_kotlin.py from the Java sources.
// Run python3 -I tools/gen_kotlin.py to write it again.

package com.ricemath.fluidtwophase.kotlin

import com.ricemath.fluidtwophase.FluidTwophase as JavaFluidTwophase

/** Quality-independent Chisholm constant for turbulent liquid and turbulent gas. */
const val CHISHOLM_C_TT: Double = 20.0

/** Chisholm constant for viscous liquid and turbulent gas. */
const val CHISHOLM_C_VT: Double = 12.0

/** Chisholm constant for turbulent liquid and viscous gas. */
const val CHISHOLM_C_TV: Double = 10.0

/** Chisholm constant for viscous liquid and viscous gas. */
const val CHISHOLM_C_VV: Double = 5.0

/** The constant of the Smith void fraction. */
const val SMITH_K: Double = 0.4

/**
 * Gives the version of the C library.
 *
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun version(): String =
    JavaFluidTwophase.version()

/**
 * Packs the density and the viscosity of the liquid and of the gas into one checked value. You make it once and pass it to most other functions. Those functions then do not check these four numbers again.
 *
 * @param rhoLiquid the density of the liquid, in kg/m³. More than 0.
 * @param rhoGas the density of the gas, in kg/m³. More than 0 and less than `rho_liquid`.
 * @param muLiquid the dynamic viscosity of the liquid, in Pa s. More than 0.
 * @param muGas the dynamic viscosity of the gas, in Pa s. More than 0 and not more than `mu_liquid`.
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun phasesNew(rhoLiquid: Double, rhoGas: Double, muLiquid: Double, muGas: Double): Phases =
    JavaFluidTwophase.phasesNew(rhoLiquid, rhoGas, muLiquid, muGas)

/**
 * Tells you how much of the pipe cross-section the gas fills, when gas and liquid move at the same speed. Use it for a first estimate, or for a well mixed flow.
 *
 * @param x the quality, no unit. From 0 to 1, both included.
 * @param phases the densities and viscosities of the two phases.
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun homogeneousVoidFraction(x: Double, phases: Phases): Double =
    JavaFluidTwophase.homogeneousVoidFraction(x, phases)

/**
 * Tells you the density of the gas-liquid mixture, when gas and liquid move at the same speed. Use it when you need the weight of the mixture in the pipe.
 *
 * @param x the quality, no unit. From 0 to 1, both included.
 * @param phases the densities and viscosities of the two phases.
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun homogeneousDensity(x: Double, phases: Phases): Double =
    JavaFluidTwophase.homogeneousDensity(x, phases)

/**
 * Tells you the viscosity of the gas-liquid mixture, when you treat it as one fluid. Use it when you need one viscosity for the whole flow.
 *
 * @param x the quality, no unit. From 0 to 1, both included.
 * @param phases the densities and viscosities of the two phases.
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun mcadamsViscosity(x: Double, phases: Phases): Double =
    JavaFluidTwophase.mcadamsViscosity(x, phases)

/**
 * Tells you how much the liquid dominates the flow, as one number. A small number means mostly gas. A large number means mostly liquid. Use it with the Lockhart-Martinelli methods, when both phases flow fast and in a rough, swirling way (turbulent).
 *
 * @param x the quality, no unit. More than 0 and not more than 1.
 * @param phases the densities and viscosities of the two phases.
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun lockhartMartinelliXtt(x: Double, phases: Phases): Double =
    JavaFluidTwophase.lockhartMartinelliXtt(x, phases)

/**
 * Tells you how much of the pipe cross-section the gas fills, when you know the quality and how much faster the gas moves than the liquid. Use it when you have a measured or chosen slip ratio.
 *
 * @param x the quality, no unit. From 0 to 1, both included.
 * @param phases the densities and viscosities of the two phases.
 * @param slip the slip ratio, no unit. More than 0.
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun slipVoidFraction(x: Double, phases: Phases, slip: Double): Double =
    JavaFluidTwophase.slipVoidFraction(x, phases, slip)

/**
 * Tells you the void fraction with a simple guess for how much faster the gas moves. The guess uses only the densities. Use it for a quick estimate.
 *
 * @param x the quality, no unit. From 0 to 1, both included.
 * @param phases the densities and viscosities of the two phases.
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun ziviVoidFraction(x: Double, phases: Phases): Double =
    JavaFluidTwophase.ziviVoidFraction(x, phases)

/**
 * Tells you the void fraction with a guess for the speed difference that also depends on the quality. Use it when you want a result that goes to the right limits at quality 0 and 1.
 *
 * @param x the quality, no unit. From 0 to 1, both included.
 * @param phases the densities and viscosities of the two phases.
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun chisholmVoidFraction(x: Double, phases: Phases): Double =
    JavaFluidTwophase.chisholmVoidFraction(x, phases)

/**
 * Tells you the void fraction with a model in which part of the liquid moves with the gas. Use it for a comparison with other estimates.
 *
 * @param x the quality, no unit. From 0 to 1, both included.
 * @param phases the densities and viscosities of the two phases.
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun smithVoidFraction(x: Double, phases: Phases): Double =
    JavaFluidTwophase.smithVoidFraction(x, phases)

/**
 * Tells you the void fraction as a fixed share of the well mixed value. Use it for a quick estimate that is lower than the well mixed one.
 *
 * @param x the quality, no unit. From 0 to 1, both included.
 * @param phases the densities and viscosities of the two phases.
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun armandVoidFraction(x: Double, phases: Phases): Double =
    JavaFluidTwophase.armandVoidFraction(x, phases)

/**
 * Tells you the void fraction from the Lockhart-Martinelli parameter, which compares the liquid and the gas. Use it when you already work with the Lockhart-Martinelli method.
 *
 * @param x the quality, no unit. From 0 to 1, both included.
 * @param phases the densities and viscosities of the two phases.
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun lockhartMartinelliVoidFraction(x: Double, phases: Phases): Double =
    JavaFluidTwophase.lockhartMartinelliVoidFraction(x, phases)

/**
 * Tells you how much the liquid dominates the pressure loss. Use it when you have the pressure loss of each phase alone.
 *
 * @param dpLiquid the friction pressure gradient of the liquid alone, in Pa/m. 0 or more.
 * @param dpGas the friction pressure gradient of the gas alone, in the same unit. More than 0.
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun martinelliParameter(dpLiquid: Double, dpGas: Double): Double =
    JavaFluidTwophase.martinelliParameter(dpLiquid, dpGas)

/**
 * Tells you how many times the two-phase pressure loss is bigger than the loss of the liquid alone. Use it with the Martinelli parameter.
 *
 * @param martinelli the Martinelli parameter, no unit. More than 0.
 * @param c the Chisholm constant, no unit. 0 or more. Use one of the constants `CHISHOLM_C_TT` (20), `CHISHOLM_C_VT` (12), `CHISHOLM_C_TV` (10) or `CHISHOLM_C_VV` (5).
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun chisholmLiquidMultiplier(martinelli: Double, c: Double): Double =
    JavaFluidTwophase.chisholmLiquidMultiplier(martinelli, c)

/**
 * Tells you how many times the two-phase pressure loss is bigger than the loss of the gas alone. Use it with the Martinelli parameter.
 *
 * @param martinelli the Martinelli parameter, no unit. 0 or more.
 * @param c the Chisholm constant, no unit. 0 or more. Use one of the constants `CHISHOLM_C_TT`, `CHISHOLM_C_VT`, `CHISHOLM_C_TV` or `CHISHOLM_C_VV`.
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun chisholmGasMultiplier(martinelli: Double, c: Double): Double =
    JavaFluidTwophase.chisholmGasMultiplier(martinelli, c)

/**
 * Tells you the pressure loss for each metre of pipe for the gas-liquid flow, when you know the loss of each phase alone. Use it for a first design estimate.
 *
 * @param dpLiquid the friction pressure gradient of the liquid alone, in Pa/m. 0 or more.
 * @param dpGas the friction pressure gradient of the gas alone, in the same unit. 0 or more.
 * @param c the Chisholm constant, no unit. 0 or more.
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun lockhartMartinelliGradient(dpLiquid: Double, dpGas: Double, c: Double): Double =
    JavaFluidTwophase.lockhartMartinelliGradient(dpLiquid, dpGas, c)

/**
 * Tells you the quality from the heat content of the fluid. Use it for a boiling flow, when you know the enthalpy of the mixture and of each phase.
 *
 * @param enthalpy the enthalpy of the mixture, in J/kg. Any finite number.
 * @param hLiquid the enthalpy of the liquid, in J/kg. Any finite number.
 * @param hGas the enthalpy of the gas, in J/kg. It must be more than `h_liquid`.
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun equilibriumQuality(enthalpy: Double, hLiquid: Double, hGas: Double): Double =
    JavaFluidTwophase.equilibriumQuality(enthalpy, hLiquid, hGas)

/**
 * Tells you how strong the push of the flow is compared to gravity, for the mixture. Use it when a correlation asks for a Froude number.
 *
 * @param massFlux the total mass flow for each unit of pipe cross-section, in kg/(m² s). 0 or more.
 * @param density the density of the mixture, in kg/m³. More than 0.
 * @param diameter the inside diameter of the pipe, in m. More than 0.
 * @param g the acceleration of gravity, in m/s². More than 0.
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun twoPhaseFroudeNumber(massFlux: Double, density: Double, diameter: Double, g: Double): Double =
    JavaFluidTwophase.twoPhaseFroudeNumber(massFlux, density, diameter, g)

/**
 * Tells you how strong the push of the flow is compared to surface tension, for the mixture. Use it when a correlation asks for a Weber number.
 *
 * @param massFlux the total mass flow for each unit of pipe cross-section, in kg/(m² s). 0 or more.
 * @param density the density of the mixture, in kg/m³. More than 0.
 * @param diameter the inside diameter of the pipe, in m. More than 0.
 * @param sigma the surface tension of the liquid, in N/m. More than 0.
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun twoPhaseWeberNumber(massFlux: Double, density: Double, diameter: Double, sigma: Double): Double =
    JavaFluidTwophase.twoPhaseWeberNumber(massFlux, density, diameter, sigma)

/**
 * Tells you the pressure loss for each metre of pipe for one fluid. Use it to get the liquid-only and gas-only values that the two-phase methods need.
 *
 * @param darcyF the Darcy friction factor, no unit. More than 0.
 * @param massFlux the mass flow for each unit of pipe cross-section, in kg/(m² s). 0 or more.
 * @param diameter the inside diameter of the pipe, in m. More than 0.
 * @param density the density of the fluid, in kg/m³. More than 0.
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun frictionGradient(darcyF: Double, massFlux: Double, diameter: Double, density: Double): Double =
    JavaFluidTwophase.frictionGradient(darcyF, massFlux, diameter, density)

/**
 * Tells you the pressure loss for each metre of pipe for the gas-liquid flow, from the loss of each phase alone and the quality. Use it for a quick estimate over the whole range of the quality.
 *
 * @param x the quality, no unit. From 0 to 1, both included.
 * @param dpLiquidOnly the friction pressure gradient when all the flow is liquid, in Pa/m. 0 or more.
 * @param dpGasOnly the friction pressure gradient when all the flow is gas, in the same unit. 0 or more.
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun mullerSteinhagenHeckGradient(x: Double, dpLiquidOnly: Double, dpGasOnly: Double): Double =
    JavaFluidTwophase.mullerSteinhagenHeckGradient(x, dpLiquidOnly, dpGasOnly)

/**
 * Tells you how fast the gas would move if it filled the whole pipe cross-section alone. Use it to place a flow on a flow map.
 *
 * @param x the quality, no unit. From 0 to 1, both included.
 * @param phases the densities and viscosities of the two phases.
 * @param massFlux the total mass flow for each unit of pipe cross-section, in kg/(m² s). 0 or more.
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun superficialGasVelocity(x: Double, phases: Phases, massFlux: Double): Double =
    JavaFluidTwophase.superficialGasVelocity(x, phases, massFlux)

/**
 * Tells you how fast the liquid would move if it filled the whole pipe cross-section alone. Use it to place a flow on a flow map.
 *
 * @param x the quality, no unit. From 0 to 1, both included.
 * @param phases the densities and viscosities of the two phases.
 * @param massFlux the total mass flow for each unit of pipe cross-section, in kg/(m² s). 0 or more.
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun superficialLiquidVelocity(x: Double, phases: Phases, massFlux: Double): Double =
    JavaFluidTwophase.superficialLiquidVelocity(x, phases, massFlux)

/**
 * Tells you the quality from the void fraction and the slip ratio. It is the reverse of `slip_void_fraction`. Use it when you measured the void fraction.
 *
 * @param alpha the void fraction, no unit. From 0 to 1, both included.
 * @param phases the densities and viscosities of the two phases.
 * @param slip the slip ratio, no unit. More than 0.
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun slipQuality(alpha: Double, phases: Phases, slip: Double): Double =
    JavaFluidTwophase.slipQuality(alpha, phases, slip)

/**
 * Tells you how much faster the gas moves than the liquid, when you know the quality and the void fraction. Use it to check a void fraction that you measured.
 *
 * @param x the quality, no unit. More than 0 and less than 1.
 * @param alpha the void fraction, no unit. More than 0 and less than 1.
 * @param phases the densities and viscosities of the two phases.
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun slipRatio(x: Double, alpha: Double, phases: Phases): Double =
    JavaFluidTwophase.slipRatio(x, alpha, phases)

/**
 * Tells you how many times the two-phase pressure loss is bigger than the loss of the whole flow as liquid. Use it when you know the friction factors of the two single-phase flows.
 *
 * @param x the quality, no unit. From 0 to 1, both included.
 * @param phases the densities and viscosities of the two phases.
 * @param sigma the surface tension of the liquid, in N/m. More than 0.
 * @param massFlux the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.
 * @param diameter the inside diameter of the pipe, in m. More than 0.
 * @param fLiquidOnly the friction factor when all the flow is liquid, no unit. More than 0.
 * @param fGasOnly the friction factor when all the flow is gas, no unit. More than 0. Use the same type of factor (Darcy or Fanning) as for the liquid.
 * @param g the acceleration of gravity, in m/s². More than 0.
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun friedelMultiplier(x: Double, phases: Phases, sigma: Double, massFlux: Double, diameter: Double, fLiquidOnly: Double, fGasOnly: Double, g: Double): Double =
    JavaFluidTwophase.friedelMultiplier(x, phases, sigma, massFlux, diameter, fLiquidOnly, fGasOnly, g)

/**
 * Tells you the average density of the gas-liquid mixture in a piece of pipe. Use it to find the weight of the contents.
 *
 * @param alpha the void fraction, no unit. From 0 to 1, both included.
 * @param phases the densities and viscosities of the two phases.
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun voidWeightedDensity(alpha: Double, phases: Phases): Double =
    JavaFluidTwophase.voidWeightedDensity(alpha, phases)

/**
 * Tells you the density that gives the right momentum (the push) of the flow. Use it for the pressure change that comes from a change of speed.
 *
 * @param x the quality, no unit. From 0 to 1, both included.
 * @param alpha the void fraction, no unit. More than 0 and less than 1.
 * @param phases the densities and viscosities of the two phases.
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun momentumDensity(x: Double, alpha: Double, phases: Phases): Double =
    JavaFluidTwophase.momentumDensity(x, alpha, phases)

/**
 * Tells you the pressure change for each metre of pipe that comes from the weight of the fluid. Use it for a pipe that goes up or down.
 *
 * @param alpha the void fraction, no unit. From 0 to 1, both included.
 * @param phases the densities and viscosities of the two phases.
 * @param g the acceleration of gravity, in m/s². More than 0.
 * @param sinAngle the sine of the angle of the pipe above horizontal, no unit. From -1 (straight down) to 1 (straight up).
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun hydrostaticGradient(alpha: Double, phases: Phases, g: Double, sinAngle: Double): Double =
    JavaFluidTwophase.hydrostaticGradient(alpha, phases, g, sinAngle)

/**
 * Tells you how fast the gas really moves in the pipe. Use it when you know the void fraction.
 *
 * @param x the quality, no unit. From 0 to 1, both included.
 * @param alpha the void fraction, no unit. More than 0 and less than 1.
 * @param phases the densities and viscosities of the two phases.
 * @param massFlux the total mass flow for each unit of pipe cross-section, in kg/(m² s). 0 or more.
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun gasVelocity(x: Double, alpha: Double, phases: Phases, massFlux: Double): Double =
    JavaFluidTwophase.gasVelocity(x, alpha, phases, massFlux)

/**
 * Tells you how fast the liquid really moves in the pipe. Use it when you know the void fraction.
 *
 * @param x the quality, no unit. From 0 to 1, both included.
 * @param alpha the void fraction, no unit. More than 0 and less than 1.
 * @param phases the densities and viscosities of the two phases.
 * @param massFlux the total mass flow for each unit of pipe cross-section, in kg/(m² s). 0 or more.
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun liquidVelocity(x: Double, alpha: Double, phases: Phases, massFlux: Double): Double =
    JavaFluidTwophase.liquidVelocity(x, alpha, phases, massFlux)

/**
 * Tells you how much of the pipe the gas fills, when you know how the gas spreads over the cross-section and how fast it rises through the liquid. Use it when you have values for these two effects.
 *
 * @param x the quality, no unit. From 0 to 1, both included.
 * @param phases the densities and viscosities of the two phases.
 * @param massFlux the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.
 * @param c0 the distribution parameter. It tells how the gas spreads over the cross-section. No unit. 1 or more.
 * @param driftVelocity the speed at which the gas rises through the liquid, in m/s. 0 or more.
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun driftFluxVoidFraction(x: Double, phases: Phases, massFlux: Double, c0: Double, driftVelocity: Double): Double =
    JavaFluidTwophase.driftFluxVoidFraction(x, phases, massFlux, c0, driftVelocity)

/**
 * Tells you the void fraction with a drift-flux estimate that needs no fitted constant from you. Use it when you know the surface tension.
 *
 * @param x the quality, no unit. From 0 to 1, both included.
 * @param phases the densities and viscosities of the two phases.
 * @param sigma the surface tension of the liquid, in N/m. More than 0.
 * @param massFlux the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.
 * @param g the acceleration of gravity, in m/s². More than 0 (9.81 on Earth).
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun rouhaniAxelssonVoidFraction(x: Double, phases: Phases, sigma: Double, massFlux: Double, g: Double): Double =
    JavaFluidTwophase.rouhaniAxelssonVoidFraction(x, phases, sigma, massFlux, g)

/**
 * Tells you the B coefficient that the Chisholm B method needs. It depends on the ratio of the two phase-alone losses and on the mass flux. Use it only when you want to see this number.
 *
 * @param gamma the square root of the gas-only gradient divided by the square root of the liquid-only gradient, no unit. More than 0.
 * @param massFlux the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun chisholmBCoefficient(gamma: Double, massFlux: Double): Double =
    JavaFluidTwophase.chisholmBCoefficient(gamma, massFlux)

/**
 * Tells you how many times the two-phase pressure loss is bigger than the loss of the liquid alone, with the Chisholm B method. Use it for a design estimate.
 *
 * @param x the quality, no unit. From 0 to 1, both included.
 * @param dpLiquidOnly the friction pressure gradient when all the flow is liquid, in Pa/m. More than 0.
 * @param dpGasOnly the friction pressure gradient when all the flow is gas, in the same unit. More than 0.
 * @param massFlux the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun chisholmBMultiplier(x: Double, dpLiquidOnly: Double, dpGasOnly: Double, massFlux: Double): Double =
    JavaFluidTwophase.chisholmBMultiplier(x, dpLiquidOnly, dpGasOnly, massFlux)

/**
 * Tells you the pressure loss for each metre of pipe for the gas-liquid flow, with the Chisholm B method. Use it for a design estimate.
 *
 * @param x the quality, no unit. From 0 to 1, both included.
 * @param dpLiquidOnly the friction pressure gradient when all the flow is liquid, in Pa/m. More than 0.
 * @param dpGasOnly the friction pressure gradient when all the flow is gas, in the same unit. More than 0.
 * @param massFlux the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun chisholmBGradient(x: Double, dpLiquidOnly: Double, dpGasOnly: Double, massFlux: Double): Double =
    JavaFluidTwophase.chisholmBGradient(x, dpLiquidOnly, dpGasOnly, massFlux)

/**
 * Tells you the quality that gives a void fraction that you know, in the drift-flux model. It is the reverse of `drift_flux_void_fraction`. Use it when you measured the void fraction.
 *
 * @param alpha the void fraction, no unit. From 0 to 1, both included.
 * @param phases the densities and viscosities of the two phases.
 * @param massFlux the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.
 * @param c0 the distribution parameter, no unit. 1 or more.
 * @param driftVelocity the speed at which the gas rises through the liquid, in m/s. 0 or more.
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun driftFluxQuality(alpha: Double, phases: Phases, massFlux: Double, c0: Double, driftVelocity: Double): Double =
    JavaFluidTwophase.driftFluxQuality(alpha, phases, massFlux, c0, driftVelocity)

/**
 * Tells you the speed that the whole flow would have in the pipe. It is the gas part and the liquid part added. Use it for a flow map or a drift-flux model.
 *
 * @param x the quality, no unit. From 0 to 1, both included.
 * @param phases the densities and viscosities of the two phases.
 * @param massFlux the total mass flow for each unit of pipe cross-section, in kg/(m² s). 0 or more.
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun totalSuperficialVelocity(x: Double, phases: Phases, massFlux: Double): Double =
    JavaFluidTwophase.totalSuperficialVelocity(x, phases, massFlux)

/**
 * Calls the C function thom_void_fraction.
 *
 * @param x the input x
 * @param gamma the input gamma
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun thomVoidFraction(x: Double, gamma: Double): Double =
    JavaFluidTwophase.thomVoidFraction(x, gamma)

/**
 * Calls the C function thom_boiling_superheat.
 *
 * @param heatFlux the input heat_flux
 * @param pressure the input pressure
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun thomBoilingSuperheat(heatFlux: Double, pressure: Double): Double =
    JavaFluidTwophase.thomBoilingSuperheat(heatFlux, pressure)

/**
 * Calls the C function cooper_pool_boiling_htc.
 *
 * @param pR the input p_r
 * @param roughnessUm the input roughness_um
 * @param molarMass the input molar_mass
 * @param heatFlux the input heat_flux
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun cooperPoolBoilingHtc(pR: Double, roughnessUm: Double, molarMass: Double, heatFlux: Double): Double =
    JavaFluidTwophase.cooperPoolBoilingHtc(pR, roughnessUm, molarMass, heatFlux)

/**
 * Calls the C function chen_enhancement_factor.
 *
 * @param xTt the input x_tt
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun chenEnhancementFactor(xTt: Double): Double =
    JavaFluidTwophase.chenEnhancementFactor(xTt)

/**
 * Calls the C function chen_suppression_factor.
 *
 * @param reTp the input re_tp
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun chenSuppressionFactor(reTp: Double): Double =
    JavaFluidTwophase.chenSuppressionFactor(reTp)

/**
 * Calls the C function nusselt_vertical_condensation_htc.
 *
 * @param rhoLiquid the input rho_liquid
 * @param rhoGas the input rho_gas
 * @param muLiquid the input mu_liquid
 * @param kLiquid the input k_liquid
 * @param hFg the input h_fg
 * @param g the input g
 * @param length the input length
 * @param deltaT the input delta_t
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun nusseltVerticalCondensationHtc(rhoLiquid: Double, rhoGas: Double, muLiquid: Double, kLiquid: Double, hFg: Double, g: Double, length: Double, deltaT: Double): Double =
    JavaFluidTwophase.nusseltVerticalCondensationHtc(rhoLiquid, rhoGas, muLiquid, kLiquid, hFg, g, length, deltaT)

/**
 * Calls the C function shah_condensation_htc.
 *
 * @param hLiquid the input h_liquid
 * @param x the input x
 * @param pR the input p_r
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun shahCondensationHtc(hLiquid: Double, x: Double, pR: Double): Double =
    JavaFluidTwophase.shahCondensationHtc(hLiquid, x, pR)

/**
 * Calls the C function critical_pressure_ratio_leung.
 *
 * @param w the input w
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun criticalPressureRatioLeung(w: Double): Double =
    JavaFluidTwophase.criticalPressureRatioLeung(w)

/**
 * Calls the C function critical_mass_flux_leung.
 *
 * @param w the input w
 * @param p0 the input p0
 * @param rho0 the input rho0
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun criticalMassFluxLeung(w: Double, p0: Double, rho0: Double): Double =
    JavaFluidTwophase.criticalMassFluxLeung(w, p0, rho0)

/**
 * Calls the C function critical_slip_ratio_fauske.
 *
 * @param rhoLiquid the input rho_liquid
 * @param rhoGas the input rho_gas
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun criticalSlipRatioFauske(rhoLiquid: Double, rhoGas: Double): Double =
    JavaFluidTwophase.criticalSlipRatioFauske(rhoLiquid, rhoGas)

/**
 * Calls the C function critical_slip_ratio_moody.
 *
 * @param rhoLiquid the input rho_liquid
 * @param rhoGas the input rho_gas
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun criticalSlipRatioMoody(rhoLiquid: Double, rhoGas: Double): Double =
    JavaFluidTwophase.criticalSlipRatioMoody(rhoLiquid, rhoGas)

/**
 * Calls the C function fitting_multiplier_homogeneous.
 *
 * @param x the input x
 * @param rhoLiquid the input rho_liquid
 * @param rhoGas the input rho_gas
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun fittingMultiplierHomogeneous(x: Double, rhoLiquid: Double, rhoGas: Double): Double =
    JavaFluidTwophase.fittingMultiplierHomogeneous(x, rhoLiquid, rhoGas)

/**
 * Calls the C function fitting_multiplier_chisholm.
 *
 * @param x the input x
 * @param rhoLiquid the input rho_liquid
 * @param rhoGas the input rho_gas
 * @param b the input b
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun fittingMultiplierChisholm(x: Double, rhoLiquid: Double, rhoGas: Double, b: Double): Double =
    JavaFluidTwophase.fittingMultiplierChisholm(x, rhoLiquid, rhoGas, b)

/**
 * Tells you how many times the two-phase pressure loss is bigger than the loss of the whole flow as liquid. Use it for refrigerant in a pipe.
 *
 * @param x the quality, no unit. From 0 to 1, both included.
 * @param phases the densities and viscosities of the two phases.
 * @param massFlux the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.
 * @param diameter the inside diameter of the pipe, in m. More than 0.
 * @param g the acceleration of gravity, in m/s². More than 0.
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun gronnerudMultiplier(x: Double, phases: Phases, massFlux: Double, diameter: Double, g: Double): Double =
    JavaFluidTwophase.gronnerudMultiplier(x, phases, massFlux, diameter, g)

/**
 * Tells you the pressure loss for each metre of pipe for the gas-liquid flow, with the Gronnerud method. Use it for refrigerant when you know the liquid-only loss.
 *
 * @param x the quality, no unit. From 0 to 1, both included.
 * @param phases the densities and viscosities of the two phases.
 * @param dpLiquidOnly the friction pressure gradient when all the flow is liquid, in Pa/m. 0 or more.
 * @param massFlux the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.
 * @param diameter the inside diameter of the pipe, in m. More than 0.
 * @param g the acceleration of gravity, in m/s². More than 0.
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun gronnerudGradient(x: Double, phases: Phases, dpLiquidOnly: Double, massFlux: Double, diameter: Double, g: Double): Double =
    JavaFluidTwophase.gronnerudGradient(x, phases, dpLiquidOnly, massFlux, diameter, g)

/**
 * Tells you the pressure change that comes from the flow speeding up, for example when liquid boils along the pipe. Add it to the friction and gravity terms.
 *
 * @param massFlux the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.
 * @param xIn the quality at the inlet, no unit. From 0 to 1, both included.
 * @param alphaIn the void fraction at the inlet, no unit. More than 0 and less than 1.
 * @param phasesIn the phase properties at the inlet.
 * @param xOut the quality at the outlet, no unit. From 0 to 1, both included.
 * @param alphaOut the void fraction at the outlet, no unit. More than 0 and less than 1.
 * @param phasesOut the phase properties at the outlet.
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun accelerationPressureChange(massFlux: Double, xIn: Double, alphaIn: Double, phasesIn: Phases, xOut: Double, alphaOut: Double, phasesOut: Phases): Double =
    JavaFluidTwophase.accelerationPressureChange(massFlux, xIn, alphaIn, phasesIn, xOut, alphaOut, phasesOut)

/**
 * Tells you the pressure change that comes from the flow speeding up, when gas and liquid move at the same speed. Use it for a simple estimate.
 *
 * @param massFlux the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.
 * @param xIn the quality at the inlet, no unit. From 0 to 1, both included.
 * @param phasesIn the phase properties at the inlet.
 * @param xOut the quality at the outlet, no unit. From 0 to 1, both included.
 * @param phasesOut the phase properties at the outlet.
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun homogeneousAccelerationPressureChange(massFlux: Double, xIn: Double, phasesIn: Phases, xOut: Double, phasesOut: Phases): Double =
    JavaFluidTwophase.homogeneousAccelerationPressureChange(massFlux, xIn, phasesIn, xOut, phasesOut)

/**
 * Tells you the void fraction with a drift-flux estimate that needs only the quality and the phase properties. Use it for a quick estimate.
 *
 * @param x the quality, no unit. From 0 to 1, both included.
 * @param phases the densities and viscosities of the two phases.
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun gregoryScottVoidFraction(x: Double, phases: Phases): Double =
    JavaFluidTwophase.gregoryScottVoidFraction(x, phases)

/**
 * Tells you the void fraction for a pipe in which the gas moves as big bubbles. You need the pipe diameter.
 *
 * @param x the quality, no unit. From 0 to 1, both included.
 * @param phases the densities and viscosities of the two phases.
 * @param massFlux the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.
 * @param diameter the inside diameter of the pipe, in m. More than 0.
 * @param g the acceleration of gravity, in m/s². More than 0.
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun nicklinWilkesDavidsonVoidFraction(x: Double, phases: Phases, massFlux: Double, diameter: Double, g: Double): Double =
    JavaFluidTwophase.nicklinWilkesDavidsonVoidFraction(x, phases, massFlux, diameter, g)

/**
 * Tells you the void fraction with a drift-flux estimate in which the spread of the gas depends on the density ratio. Use it for a vertical pipe.
 *
 * @param x the quality, no unit. From 0 to 1, both included.
 * @param phases the densities and viscosities of the two phases.
 * @param sigma the surface tension of the liquid, in N/m. More than 0.
 * @param massFlux the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.
 * @param g the acceleration of gravity, in m/s². More than 0.
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun dixVoidFraction(x: Double, phases: Phases, sigma: Double, massFlux: Double, g: Double): Double =
    JavaFluidTwophase.dixVoidFraction(x, phases, sigma, massFlux, g)

/**
 * Tells you the void fraction with a second form of the Rouhani-Axelsson estimate. This form also uses the pipe diameter. Use it when you know the diameter.
 *
 * @param x the quality, no unit. From 0 to 1, both included.
 * @param phases the densities and viscosities of the two phases.
 * @param sigma the surface tension of the liquid, in N/m. More than 0.
 * @param massFlux the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.
 * @param diameter the inside diameter of the pipe, in m. More than 0.
 * @param g the acceleration of gravity, in m/s². More than 0.
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun rouhaniAxelsson2VoidFraction(x: Double, phases: Phases, sigma: Double, massFlux: Double, diameter: Double, g: Double): Double =
    JavaFluidTwophase.rouhaniAxelsson2VoidFraction(x, phases, sigma, massFlux, diameter, g)

/**
 * Tells you the void fraction with a simple guess for the speed difference. The guess uses the square root of the density ratio. Use it for a quick estimate.
 *
 * @param x the quality, no unit. From 0 to 1, both included.
 * @param phases the densities and viscosities of the two phases.
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun fauskeVoidFraction(x: Double, phases: Phases): Double =
    JavaFluidTwophase.fauskeVoidFraction(x, phases)

/**
 * Tells you the void fraction with a formula that uses only the quality and the density ratio. Use it when you do not know the speeds.
 *
 * @param x the quality, no unit. From 0 to 1, both included.
 * @param phases the densities and viscosities of the two phases.
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun huqLothVoidFraction(x: Double, phases: Phases): Double =
    JavaFluidTwophase.huqLothVoidFraction(x, phases)

/**
 * Tells you the void fraction from the quality, the densities and the viscosities. Use it when the viscosity of the liquid is important.
 *
 * @param x the quality, no unit. From 0 to 1, both included.
 * @param phases the densities and viscosities of the two phases.
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun baroczyVoidFraction(x: Double, phases: Phases): Double =
    JavaFluidTwophase.baroczyVoidFraction(x, phases)
