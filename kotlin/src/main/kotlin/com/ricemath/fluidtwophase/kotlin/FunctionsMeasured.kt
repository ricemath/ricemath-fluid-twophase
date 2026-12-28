// DO NOT EDIT: written by tools/gen_kotlin.py from the Java sources.
// Run python3 -I tools/gen_kotlin.py to write it again.

package com.ricemath.fluidtwophase.kotlin

import com.ricemath.fluidtwophase.FluidTwophase as JavaFluidTwophase

/**
 * Propagates the uncertainty of the inputs through `homogeneous_void_fraction` with independent inputs. The inputs are in the order of the plain method; a phases value is its four properties.
 *
 * @param x the measured input `x`
 * @param rhoLiquid the measured input `rho_liquid`
 * @param rhoGas the measured input `rho_gas`
 * @param muLiquid the measured input `mu_liquid`
 * @param muGas the measured input `mu_gas`
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun homogeneousVoidFraction(x: Measured, rhoLiquid: Measured, rhoGas: Measured, muLiquid: Measured, muGas: Measured): MeasuredResult =
    JavaFluidTwophase.homogeneousVoidFraction(x, rhoLiquid, rhoGas, muLiquid, muGas)

/**
 * Propagates the uncertainty of the inputs through `homogeneous_void_fraction`.
 *
 * @param values the nominal inputs in the order of the plain method
 * @param stdDevs the standard deviation of each input
 * @param correlation the correlation matrix, or null for independent inputs
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun homogeneousVoidFractionPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult =
    JavaFluidTwophase.homogeneousVoidFractionPropagate(values, stdDevs, correlation)

/**
 * Propagates the uncertainty of the inputs through `homogeneous_density` with independent inputs. The inputs are in the order of the plain method; a phases value is its four properties.
 *
 * @param x the measured input `x`
 * @param rhoLiquid the measured input `rho_liquid`
 * @param rhoGas the measured input `rho_gas`
 * @param muLiquid the measured input `mu_liquid`
 * @param muGas the measured input `mu_gas`
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun homogeneousDensity(x: Measured, rhoLiquid: Measured, rhoGas: Measured, muLiquid: Measured, muGas: Measured): MeasuredResult =
    JavaFluidTwophase.homogeneousDensity(x, rhoLiquid, rhoGas, muLiquid, muGas)

/**
 * Propagates the uncertainty of the inputs through `homogeneous_density`.
 *
 * @param values the nominal inputs in the order of the plain method
 * @param stdDevs the standard deviation of each input
 * @param correlation the correlation matrix, or null for independent inputs
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun homogeneousDensityPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult =
    JavaFluidTwophase.homogeneousDensityPropagate(values, stdDevs, correlation)

/**
 * Propagates the uncertainty of the inputs through `mcadams_viscosity` with independent inputs. The inputs are in the order of the plain method; a phases value is its four properties.
 *
 * @param x the measured input `x`
 * @param rhoLiquid the measured input `rho_liquid`
 * @param rhoGas the measured input `rho_gas`
 * @param muLiquid the measured input `mu_liquid`
 * @param muGas the measured input `mu_gas`
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun mcadamsViscosity(x: Measured, rhoLiquid: Measured, rhoGas: Measured, muLiquid: Measured, muGas: Measured): MeasuredResult =
    JavaFluidTwophase.mcadamsViscosity(x, rhoLiquid, rhoGas, muLiquid, muGas)

/**
 * Propagates the uncertainty of the inputs through `mcadams_viscosity`.
 *
 * @param values the nominal inputs in the order of the plain method
 * @param stdDevs the standard deviation of each input
 * @param correlation the correlation matrix, or null for independent inputs
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun mcadamsViscosityPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult =
    JavaFluidTwophase.mcadamsViscosityPropagate(values, stdDevs, correlation)

/**
 * Propagates the uncertainty of the inputs through `lockhart_martinelli_xtt` with independent inputs. The inputs are in the order of the plain method; a phases value is its four properties.
 *
 * @param x the measured input `x`
 * @param rhoLiquid the measured input `rho_liquid`
 * @param rhoGas the measured input `rho_gas`
 * @param muLiquid the measured input `mu_liquid`
 * @param muGas the measured input `mu_gas`
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun lockhartMartinelliXtt(x: Measured, rhoLiquid: Measured, rhoGas: Measured, muLiquid: Measured, muGas: Measured): MeasuredResult =
    JavaFluidTwophase.lockhartMartinelliXtt(x, rhoLiquid, rhoGas, muLiquid, muGas)

/**
 * Propagates the uncertainty of the inputs through `lockhart_martinelli_xtt`.
 *
 * @param values the nominal inputs in the order of the plain method
 * @param stdDevs the standard deviation of each input
 * @param correlation the correlation matrix, or null for independent inputs
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun lockhartMartinelliXttPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult =
    JavaFluidTwophase.lockhartMartinelliXttPropagate(values, stdDevs, correlation)

/**
 * Propagates the uncertainty of the inputs through `slip_void_fraction` with independent inputs. The inputs are in the order of the plain method; a phases value is its four properties.
 *
 * @param x the measured input `x`
 * @param rhoLiquid the measured input `rho_liquid`
 * @param rhoGas the measured input `rho_gas`
 * @param muLiquid the measured input `mu_liquid`
 * @param muGas the measured input `mu_gas`
 * @param slip the measured input `slip`
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun slipVoidFraction(x: Measured, rhoLiquid: Measured, rhoGas: Measured, muLiquid: Measured, muGas: Measured, slip: Measured): MeasuredResult =
    JavaFluidTwophase.slipVoidFraction(x, rhoLiquid, rhoGas, muLiquid, muGas, slip)

/**
 * Propagates the uncertainty of the inputs through `slip_void_fraction`.
 *
 * @param values the nominal inputs in the order of the plain method
 * @param stdDevs the standard deviation of each input
 * @param correlation the correlation matrix, or null for independent inputs
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun slipVoidFractionPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult =
    JavaFluidTwophase.slipVoidFractionPropagate(values, stdDevs, correlation)

/**
 * Propagates the uncertainty of the inputs through `zivi_void_fraction` with independent inputs. The inputs are in the order of the plain method; a phases value is its four properties.
 *
 * @param x the measured input `x`
 * @param rhoLiquid the measured input `rho_liquid`
 * @param rhoGas the measured input `rho_gas`
 * @param muLiquid the measured input `mu_liquid`
 * @param muGas the measured input `mu_gas`
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun ziviVoidFraction(x: Measured, rhoLiquid: Measured, rhoGas: Measured, muLiquid: Measured, muGas: Measured): MeasuredResult =
    JavaFluidTwophase.ziviVoidFraction(x, rhoLiquid, rhoGas, muLiquid, muGas)

/**
 * Propagates the uncertainty of the inputs through `zivi_void_fraction`.
 *
 * @param values the nominal inputs in the order of the plain method
 * @param stdDevs the standard deviation of each input
 * @param correlation the correlation matrix, or null for independent inputs
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun ziviVoidFractionPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult =
    JavaFluidTwophase.ziviVoidFractionPropagate(values, stdDevs, correlation)

/**
 * Propagates the uncertainty of the inputs through `chisholm_void_fraction` with independent inputs. The inputs are in the order of the plain method; a phases value is its four properties.
 *
 * @param x the measured input `x`
 * @param rhoLiquid the measured input `rho_liquid`
 * @param rhoGas the measured input `rho_gas`
 * @param muLiquid the measured input `mu_liquid`
 * @param muGas the measured input `mu_gas`
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun chisholmVoidFraction(x: Measured, rhoLiquid: Measured, rhoGas: Measured, muLiquid: Measured, muGas: Measured): MeasuredResult =
    JavaFluidTwophase.chisholmVoidFraction(x, rhoLiquid, rhoGas, muLiquid, muGas)

/**
 * Propagates the uncertainty of the inputs through `chisholm_void_fraction`.
 *
 * @param values the nominal inputs in the order of the plain method
 * @param stdDevs the standard deviation of each input
 * @param correlation the correlation matrix, or null for independent inputs
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun chisholmVoidFractionPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult =
    JavaFluidTwophase.chisholmVoidFractionPropagate(values, stdDevs, correlation)

/**
 * Propagates the uncertainty of the inputs through `smith_void_fraction` with independent inputs. The inputs are in the order of the plain method; a phases value is its four properties.
 *
 * @param x the measured input `x`
 * @param rhoLiquid the measured input `rho_liquid`
 * @param rhoGas the measured input `rho_gas`
 * @param muLiquid the measured input `mu_liquid`
 * @param muGas the measured input `mu_gas`
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun smithVoidFraction(x: Measured, rhoLiquid: Measured, rhoGas: Measured, muLiquid: Measured, muGas: Measured): MeasuredResult =
    JavaFluidTwophase.smithVoidFraction(x, rhoLiquid, rhoGas, muLiquid, muGas)

/**
 * Propagates the uncertainty of the inputs through `smith_void_fraction`.
 *
 * @param values the nominal inputs in the order of the plain method
 * @param stdDevs the standard deviation of each input
 * @param correlation the correlation matrix, or null for independent inputs
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun smithVoidFractionPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult =
    JavaFluidTwophase.smithVoidFractionPropagate(values, stdDevs, correlation)

/**
 * Propagates the uncertainty of the inputs through `armand_void_fraction` with independent inputs. The inputs are in the order of the plain method; a phases value is its four properties.
 *
 * @param x the measured input `x`
 * @param rhoLiquid the measured input `rho_liquid`
 * @param rhoGas the measured input `rho_gas`
 * @param muLiquid the measured input `mu_liquid`
 * @param muGas the measured input `mu_gas`
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun armandVoidFraction(x: Measured, rhoLiquid: Measured, rhoGas: Measured, muLiquid: Measured, muGas: Measured): MeasuredResult =
    JavaFluidTwophase.armandVoidFraction(x, rhoLiquid, rhoGas, muLiquid, muGas)

/**
 * Propagates the uncertainty of the inputs through `armand_void_fraction`.
 *
 * @param values the nominal inputs in the order of the plain method
 * @param stdDevs the standard deviation of each input
 * @param correlation the correlation matrix, or null for independent inputs
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun armandVoidFractionPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult =
    JavaFluidTwophase.armandVoidFractionPropagate(values, stdDevs, correlation)

/**
 * Propagates the uncertainty of the inputs through `lockhart_martinelli_void_fraction` with independent inputs. The inputs are in the order of the plain method; a phases value is its four properties.
 *
 * @param x the measured input `x`
 * @param rhoLiquid the measured input `rho_liquid`
 * @param rhoGas the measured input `rho_gas`
 * @param muLiquid the measured input `mu_liquid`
 * @param muGas the measured input `mu_gas`
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun lockhartMartinelliVoidFraction(x: Measured, rhoLiquid: Measured, rhoGas: Measured, muLiquid: Measured, muGas: Measured): MeasuredResult =
    JavaFluidTwophase.lockhartMartinelliVoidFraction(x, rhoLiquid, rhoGas, muLiquid, muGas)

/**
 * Propagates the uncertainty of the inputs through `lockhart_martinelli_void_fraction`.
 *
 * @param values the nominal inputs in the order of the plain method
 * @param stdDevs the standard deviation of each input
 * @param correlation the correlation matrix, or null for independent inputs
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun lockhartMartinelliVoidFractionPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult =
    JavaFluidTwophase.lockhartMartinelliVoidFractionPropagate(values, stdDevs, correlation)

/**
 * Propagates the uncertainty of the inputs through `martinelli_parameter` with independent inputs. The inputs are in the order of the plain method; a phases value is its four properties.
 *
 * @param dpLiquid the measured input `dp_liquid`
 * @param dpGas the measured input `dp_gas`
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun martinelliParameter(dpLiquid: Measured, dpGas: Measured): MeasuredResult =
    JavaFluidTwophase.martinelliParameter(dpLiquid, dpGas)

/**
 * Propagates the uncertainty of the inputs through `martinelli_parameter`.
 *
 * @param values the nominal inputs in the order of the plain method
 * @param stdDevs the standard deviation of each input
 * @param correlation the correlation matrix, or null for independent inputs
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun martinelliParameterPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult =
    JavaFluidTwophase.martinelliParameterPropagate(values, stdDevs, correlation)

/**
 * Propagates the uncertainty of the inputs through `chisholm_liquid_multiplier` with independent inputs. The inputs are in the order of the plain method; a phases value is its four properties.
 *
 * @param martinelli the measured input `martinelli`
 * @param c the measured input `c`
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun chisholmLiquidMultiplier(martinelli: Measured, c: Measured): MeasuredResult =
    JavaFluidTwophase.chisholmLiquidMultiplier(martinelli, c)

/**
 * Propagates the uncertainty of the inputs through `chisholm_liquid_multiplier`.
 *
 * @param values the nominal inputs in the order of the plain method
 * @param stdDevs the standard deviation of each input
 * @param correlation the correlation matrix, or null for independent inputs
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun chisholmLiquidMultiplierPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult =
    JavaFluidTwophase.chisholmLiquidMultiplierPropagate(values, stdDevs, correlation)

/**
 * Propagates the uncertainty of the inputs through `chisholm_gas_multiplier` with independent inputs. The inputs are in the order of the plain method; a phases value is its four properties.
 *
 * @param martinelli the measured input `martinelli`
 * @param c the measured input `c`
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun chisholmGasMultiplier(martinelli: Measured, c: Measured): MeasuredResult =
    JavaFluidTwophase.chisholmGasMultiplier(martinelli, c)

/**
 * Propagates the uncertainty of the inputs through `chisholm_gas_multiplier`.
 *
 * @param values the nominal inputs in the order of the plain method
 * @param stdDevs the standard deviation of each input
 * @param correlation the correlation matrix, or null for independent inputs
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun chisholmGasMultiplierPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult =
    JavaFluidTwophase.chisholmGasMultiplierPropagate(values, stdDevs, correlation)

/**
 * Propagates the uncertainty of the inputs through `lockhart_martinelli_gradient` with independent inputs. The inputs are in the order of the plain method; a phases value is its four properties.
 *
 * @param dpLiquid the measured input `dp_liquid`
 * @param dpGas the measured input `dp_gas`
 * @param c the measured input `c`
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun lockhartMartinelliGradient(dpLiquid: Measured, dpGas: Measured, c: Measured): MeasuredResult =
    JavaFluidTwophase.lockhartMartinelliGradient(dpLiquid, dpGas, c)

/**
 * Propagates the uncertainty of the inputs through `lockhart_martinelli_gradient`.
 *
 * @param values the nominal inputs in the order of the plain method
 * @param stdDevs the standard deviation of each input
 * @param correlation the correlation matrix, or null for independent inputs
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun lockhartMartinelliGradientPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult =
    JavaFluidTwophase.lockhartMartinelliGradientPropagate(values, stdDevs, correlation)

/**
 * Propagates the uncertainty of the inputs through `equilibrium_quality` with independent inputs. The inputs are in the order of the plain method; a phases value is its four properties.
 *
 * @param enthalpy the measured input `enthalpy`
 * @param hLiquid the measured input `h_liquid`
 * @param hGas the measured input `h_gas`
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun equilibriumQuality(enthalpy: Measured, hLiquid: Measured, hGas: Measured): MeasuredResult =
    JavaFluidTwophase.equilibriumQuality(enthalpy, hLiquid, hGas)

/**
 * Propagates the uncertainty of the inputs through `equilibrium_quality`.
 *
 * @param values the nominal inputs in the order of the plain method
 * @param stdDevs the standard deviation of each input
 * @param correlation the correlation matrix, or null for independent inputs
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun equilibriumQualityPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult =
    JavaFluidTwophase.equilibriumQualityPropagate(values, stdDevs, correlation)

/**
 * Propagates the uncertainty of the inputs through `two_phase_froude_number` with independent inputs. The inputs are in the order of the plain method; a phases value is its four properties.
 *
 * @param massFlux the measured input `mass_flux`
 * @param density the measured input `density`
 * @param diameter the measured input `diameter`
 * @param g the measured input `g`
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun twoPhaseFroudeNumber(massFlux: Measured, density: Measured, diameter: Measured, g: Measured): MeasuredResult =
    JavaFluidTwophase.twoPhaseFroudeNumber(massFlux, density, diameter, g)

/**
 * Propagates the uncertainty of the inputs through `two_phase_froude_number`.
 *
 * @param values the nominal inputs in the order of the plain method
 * @param stdDevs the standard deviation of each input
 * @param correlation the correlation matrix, or null for independent inputs
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun twoPhaseFroudeNumberPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult =
    JavaFluidTwophase.twoPhaseFroudeNumberPropagate(values, stdDevs, correlation)

/**
 * Propagates the uncertainty of the inputs through `two_phase_weber_number` with independent inputs. The inputs are in the order of the plain method; a phases value is its four properties.
 *
 * @param massFlux the measured input `mass_flux`
 * @param density the measured input `density`
 * @param diameter the measured input `diameter`
 * @param sigma the measured input `sigma`
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun twoPhaseWeberNumber(massFlux: Measured, density: Measured, diameter: Measured, sigma: Measured): MeasuredResult =
    JavaFluidTwophase.twoPhaseWeberNumber(massFlux, density, diameter, sigma)

/**
 * Propagates the uncertainty of the inputs through `two_phase_weber_number`.
 *
 * @param values the nominal inputs in the order of the plain method
 * @param stdDevs the standard deviation of each input
 * @param correlation the correlation matrix, or null for independent inputs
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun twoPhaseWeberNumberPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult =
    JavaFluidTwophase.twoPhaseWeberNumberPropagate(values, stdDevs, correlation)

/**
 * Propagates the uncertainty of the inputs through `friction_gradient` with independent inputs. The inputs are in the order of the plain method; a phases value is its four properties.
 *
 * @param darcyF the measured input `darcy_f`
 * @param massFlux the measured input `mass_flux`
 * @param diameter the measured input `diameter`
 * @param density the measured input `density`
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun frictionGradient(darcyF: Measured, massFlux: Measured, diameter: Measured, density: Measured): MeasuredResult =
    JavaFluidTwophase.frictionGradient(darcyF, massFlux, diameter, density)

/**
 * Propagates the uncertainty of the inputs through `friction_gradient`.
 *
 * @param values the nominal inputs in the order of the plain method
 * @param stdDevs the standard deviation of each input
 * @param correlation the correlation matrix, or null for independent inputs
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun frictionGradientPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult =
    JavaFluidTwophase.frictionGradientPropagate(values, stdDevs, correlation)

/**
 * Propagates the uncertainty of the inputs through `muller_steinhagen_heck_gradient` with independent inputs. The inputs are in the order of the plain method; a phases value is its four properties.
 *
 * @param x the measured input `x`
 * @param dpLiquidOnly the measured input `dp_liquid_only`
 * @param dpGasOnly the measured input `dp_gas_only`
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun mullerSteinhagenHeckGradient(x: Measured, dpLiquidOnly: Measured, dpGasOnly: Measured): MeasuredResult =
    JavaFluidTwophase.mullerSteinhagenHeckGradient(x, dpLiquidOnly, dpGasOnly)

/**
 * Propagates the uncertainty of the inputs through `muller_steinhagen_heck_gradient`.
 *
 * @param values the nominal inputs in the order of the plain method
 * @param stdDevs the standard deviation of each input
 * @param correlation the correlation matrix, or null for independent inputs
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun mullerSteinhagenHeckGradientPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult =
    JavaFluidTwophase.mullerSteinhagenHeckGradientPropagate(values, stdDevs, correlation)

/**
 * Propagates the uncertainty of the inputs through `superficial_gas_velocity` with independent inputs. The inputs are in the order of the plain method; a phases value is its four properties.
 *
 * @param x the measured input `x`
 * @param rhoLiquid the measured input `rho_liquid`
 * @param rhoGas the measured input `rho_gas`
 * @param muLiquid the measured input `mu_liquid`
 * @param muGas the measured input `mu_gas`
 * @param massFlux the measured input `mass_flux`
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun superficialGasVelocity(x: Measured, rhoLiquid: Measured, rhoGas: Measured, muLiquid: Measured, muGas: Measured, massFlux: Measured): MeasuredResult =
    JavaFluidTwophase.superficialGasVelocity(x, rhoLiquid, rhoGas, muLiquid, muGas, massFlux)

/**
 * Propagates the uncertainty of the inputs through `superficial_gas_velocity`.
 *
 * @param values the nominal inputs in the order of the plain method
 * @param stdDevs the standard deviation of each input
 * @param correlation the correlation matrix, or null for independent inputs
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun superficialGasVelocityPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult =
    JavaFluidTwophase.superficialGasVelocityPropagate(values, stdDevs, correlation)

/**
 * Propagates the uncertainty of the inputs through `superficial_liquid_velocity` with independent inputs. The inputs are in the order of the plain method; a phases value is its four properties.
 *
 * @param x the measured input `x`
 * @param rhoLiquid the measured input `rho_liquid`
 * @param rhoGas the measured input `rho_gas`
 * @param muLiquid the measured input `mu_liquid`
 * @param muGas the measured input `mu_gas`
 * @param massFlux the measured input `mass_flux`
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun superficialLiquidVelocity(x: Measured, rhoLiquid: Measured, rhoGas: Measured, muLiquid: Measured, muGas: Measured, massFlux: Measured): MeasuredResult =
    JavaFluidTwophase.superficialLiquidVelocity(x, rhoLiquid, rhoGas, muLiquid, muGas, massFlux)

/**
 * Propagates the uncertainty of the inputs through `superficial_liquid_velocity`.
 *
 * @param values the nominal inputs in the order of the plain method
 * @param stdDevs the standard deviation of each input
 * @param correlation the correlation matrix, or null for independent inputs
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun superficialLiquidVelocityPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult =
    JavaFluidTwophase.superficialLiquidVelocityPropagate(values, stdDevs, correlation)

/**
 * Propagates the uncertainty of the inputs through `slip_quality` with independent inputs. The inputs are in the order of the plain method; a phases value is its four properties.
 *
 * @param alpha the measured input `alpha`
 * @param rhoLiquid the measured input `rho_liquid`
 * @param rhoGas the measured input `rho_gas`
 * @param muLiquid the measured input `mu_liquid`
 * @param muGas the measured input `mu_gas`
 * @param slip the measured input `slip`
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun slipQuality(alpha: Measured, rhoLiquid: Measured, rhoGas: Measured, muLiquid: Measured, muGas: Measured, slip: Measured): MeasuredResult =
    JavaFluidTwophase.slipQuality(alpha, rhoLiquid, rhoGas, muLiquid, muGas, slip)

/**
 * Propagates the uncertainty of the inputs through `slip_quality`.
 *
 * @param values the nominal inputs in the order of the plain method
 * @param stdDevs the standard deviation of each input
 * @param correlation the correlation matrix, or null for independent inputs
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun slipQualityPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult =
    JavaFluidTwophase.slipQualityPropagate(values, stdDevs, correlation)

/**
 * Propagates the uncertainty of the inputs through `slip_ratio` with independent inputs. The inputs are in the order of the plain method; a phases value is its four properties.
 *
 * @param x the measured input `x`
 * @param alpha the measured input `alpha`
 * @param rhoLiquid the measured input `rho_liquid`
 * @param rhoGas the measured input `rho_gas`
 * @param muLiquid the measured input `mu_liquid`
 * @param muGas the measured input `mu_gas`
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun slipRatio(x: Measured, alpha: Measured, rhoLiquid: Measured, rhoGas: Measured, muLiquid: Measured, muGas: Measured): MeasuredResult =
    JavaFluidTwophase.slipRatio(x, alpha, rhoLiquid, rhoGas, muLiquid, muGas)

/**
 * Propagates the uncertainty of the inputs through `slip_ratio`.
 *
 * @param values the nominal inputs in the order of the plain method
 * @param stdDevs the standard deviation of each input
 * @param correlation the correlation matrix, or null for independent inputs
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun slipRatioPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult =
    JavaFluidTwophase.slipRatioPropagate(values, stdDevs, correlation)

/**
 * Propagates the uncertainty of the inputs through `friedel_multiplier` with independent inputs. The inputs are in the order of the plain method; a phases value is its four properties.
 *
 * @param x the measured input `x`
 * @param rhoLiquid the measured input `rho_liquid`
 * @param rhoGas the measured input `rho_gas`
 * @param muLiquid the measured input `mu_liquid`
 * @param muGas the measured input `mu_gas`
 * @param sigma the measured input `sigma`
 * @param massFlux the measured input `mass_flux`
 * @param diameter the measured input `diameter`
 * @param fLiquidOnly the measured input `f_liquid_only`
 * @param fGasOnly the measured input `f_gas_only`
 * @param g the measured input `g`
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun friedelMultiplier(x: Measured, rhoLiquid: Measured, rhoGas: Measured, muLiquid: Measured, muGas: Measured, sigma: Measured, massFlux: Measured, diameter: Measured, fLiquidOnly: Measured, fGasOnly: Measured, g: Measured): MeasuredResult =
    JavaFluidTwophase.friedelMultiplier(x, rhoLiquid, rhoGas, muLiquid, muGas, sigma, massFlux, diameter, fLiquidOnly, fGasOnly, g)

/**
 * Propagates the uncertainty of the inputs through `friedel_multiplier`.
 *
 * @param values the nominal inputs in the order of the plain method
 * @param stdDevs the standard deviation of each input
 * @param correlation the correlation matrix, or null for independent inputs
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun friedelMultiplierPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult =
    JavaFluidTwophase.friedelMultiplierPropagate(values, stdDevs, correlation)

/**
 * Propagates the uncertainty of the inputs through `void_weighted_density` with independent inputs. The inputs are in the order of the plain method; a phases value is its four properties.
 *
 * @param alpha the measured input `alpha`
 * @param rhoLiquid the measured input `rho_liquid`
 * @param rhoGas the measured input `rho_gas`
 * @param muLiquid the measured input `mu_liquid`
 * @param muGas the measured input `mu_gas`
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun voidWeightedDensity(alpha: Measured, rhoLiquid: Measured, rhoGas: Measured, muLiquid: Measured, muGas: Measured): MeasuredResult =
    JavaFluidTwophase.voidWeightedDensity(alpha, rhoLiquid, rhoGas, muLiquid, muGas)

/**
 * Propagates the uncertainty of the inputs through `void_weighted_density`.
 *
 * @param values the nominal inputs in the order of the plain method
 * @param stdDevs the standard deviation of each input
 * @param correlation the correlation matrix, or null for independent inputs
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun voidWeightedDensityPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult =
    JavaFluidTwophase.voidWeightedDensityPropagate(values, stdDevs, correlation)

/**
 * Propagates the uncertainty of the inputs through `momentum_density` with independent inputs. The inputs are in the order of the plain method; a phases value is its four properties.
 *
 * @param x the measured input `x`
 * @param alpha the measured input `alpha`
 * @param rhoLiquid the measured input `rho_liquid`
 * @param rhoGas the measured input `rho_gas`
 * @param muLiquid the measured input `mu_liquid`
 * @param muGas the measured input `mu_gas`
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun momentumDensity(x: Measured, alpha: Measured, rhoLiquid: Measured, rhoGas: Measured, muLiquid: Measured, muGas: Measured): MeasuredResult =
    JavaFluidTwophase.momentumDensity(x, alpha, rhoLiquid, rhoGas, muLiquid, muGas)

/**
 * Propagates the uncertainty of the inputs through `momentum_density`.
 *
 * @param values the nominal inputs in the order of the plain method
 * @param stdDevs the standard deviation of each input
 * @param correlation the correlation matrix, or null for independent inputs
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun momentumDensityPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult =
    JavaFluidTwophase.momentumDensityPropagate(values, stdDevs, correlation)

/**
 * Propagates the uncertainty of the inputs through `hydrostatic_gradient` with independent inputs. The inputs are in the order of the plain method; a phases value is its four properties.
 *
 * @param alpha the measured input `alpha`
 * @param rhoLiquid the measured input `rho_liquid`
 * @param rhoGas the measured input `rho_gas`
 * @param muLiquid the measured input `mu_liquid`
 * @param muGas the measured input `mu_gas`
 * @param g the measured input `g`
 * @param sinAngle the measured input `sin_angle`
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun hydrostaticGradient(alpha: Measured, rhoLiquid: Measured, rhoGas: Measured, muLiquid: Measured, muGas: Measured, g: Measured, sinAngle: Measured): MeasuredResult =
    JavaFluidTwophase.hydrostaticGradient(alpha, rhoLiquid, rhoGas, muLiquid, muGas, g, sinAngle)

/**
 * Propagates the uncertainty of the inputs through `hydrostatic_gradient`.
 *
 * @param values the nominal inputs in the order of the plain method
 * @param stdDevs the standard deviation of each input
 * @param correlation the correlation matrix, or null for independent inputs
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun hydrostaticGradientPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult =
    JavaFluidTwophase.hydrostaticGradientPropagate(values, stdDevs, correlation)

/**
 * Propagates the uncertainty of the inputs through `gas_velocity` with independent inputs. The inputs are in the order of the plain method; a phases value is its four properties.
 *
 * @param x the measured input `x`
 * @param alpha the measured input `alpha`
 * @param rhoLiquid the measured input `rho_liquid`
 * @param rhoGas the measured input `rho_gas`
 * @param muLiquid the measured input `mu_liquid`
 * @param muGas the measured input `mu_gas`
 * @param massFlux the measured input `mass_flux`
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun gasVelocity(x: Measured, alpha: Measured, rhoLiquid: Measured, rhoGas: Measured, muLiquid: Measured, muGas: Measured, massFlux: Measured): MeasuredResult =
    JavaFluidTwophase.gasVelocity(x, alpha, rhoLiquid, rhoGas, muLiquid, muGas, massFlux)

/**
 * Propagates the uncertainty of the inputs through `gas_velocity`.
 *
 * @param values the nominal inputs in the order of the plain method
 * @param stdDevs the standard deviation of each input
 * @param correlation the correlation matrix, or null for independent inputs
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun gasVelocityPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult =
    JavaFluidTwophase.gasVelocityPropagate(values, stdDevs, correlation)

/**
 * Propagates the uncertainty of the inputs through `liquid_velocity` with independent inputs. The inputs are in the order of the plain method; a phases value is its four properties.
 *
 * @param x the measured input `x`
 * @param alpha the measured input `alpha`
 * @param rhoLiquid the measured input `rho_liquid`
 * @param rhoGas the measured input `rho_gas`
 * @param muLiquid the measured input `mu_liquid`
 * @param muGas the measured input `mu_gas`
 * @param massFlux the measured input `mass_flux`
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun liquidVelocity(x: Measured, alpha: Measured, rhoLiquid: Measured, rhoGas: Measured, muLiquid: Measured, muGas: Measured, massFlux: Measured): MeasuredResult =
    JavaFluidTwophase.liquidVelocity(x, alpha, rhoLiquid, rhoGas, muLiquid, muGas, massFlux)

/**
 * Propagates the uncertainty of the inputs through `liquid_velocity`.
 *
 * @param values the nominal inputs in the order of the plain method
 * @param stdDevs the standard deviation of each input
 * @param correlation the correlation matrix, or null for independent inputs
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun liquidVelocityPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult =
    JavaFluidTwophase.liquidVelocityPropagate(values, stdDevs, correlation)

/**
 * Propagates the uncertainty of the inputs through `drift_flux_void_fraction` with independent inputs. The inputs are in the order of the plain method; a phases value is its four properties.
 *
 * @param x the measured input `x`
 * @param rhoLiquid the measured input `rho_liquid`
 * @param rhoGas the measured input `rho_gas`
 * @param muLiquid the measured input `mu_liquid`
 * @param muGas the measured input `mu_gas`
 * @param massFlux the measured input `mass_flux`
 * @param c0 the measured input `c0`
 * @param driftVelocity the measured input `drift_velocity`
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun driftFluxVoidFraction(x: Measured, rhoLiquid: Measured, rhoGas: Measured, muLiquid: Measured, muGas: Measured, massFlux: Measured, c0: Measured, driftVelocity: Measured): MeasuredResult =
    JavaFluidTwophase.driftFluxVoidFraction(x, rhoLiquid, rhoGas, muLiquid, muGas, massFlux, c0, driftVelocity)

/**
 * Propagates the uncertainty of the inputs through `drift_flux_void_fraction`.
 *
 * @param values the nominal inputs in the order of the plain method
 * @param stdDevs the standard deviation of each input
 * @param correlation the correlation matrix, or null for independent inputs
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun driftFluxVoidFractionPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult =
    JavaFluidTwophase.driftFluxVoidFractionPropagate(values, stdDevs, correlation)

/**
 * Propagates the uncertainty of the inputs through `rouhani_axelsson_void_fraction` with independent inputs. The inputs are in the order of the plain method; a phases value is its four properties.
 *
 * @param x the measured input `x`
 * @param rhoLiquid the measured input `rho_liquid`
 * @param rhoGas the measured input `rho_gas`
 * @param muLiquid the measured input `mu_liquid`
 * @param muGas the measured input `mu_gas`
 * @param sigma the measured input `sigma`
 * @param massFlux the measured input `mass_flux`
 * @param g the measured input `g`
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun rouhaniAxelssonVoidFraction(x: Measured, rhoLiquid: Measured, rhoGas: Measured, muLiquid: Measured, muGas: Measured, sigma: Measured, massFlux: Measured, g: Measured): MeasuredResult =
    JavaFluidTwophase.rouhaniAxelssonVoidFraction(x, rhoLiquid, rhoGas, muLiquid, muGas, sigma, massFlux, g)

/**
 * Propagates the uncertainty of the inputs through `rouhani_axelsson_void_fraction`.
 *
 * @param values the nominal inputs in the order of the plain method
 * @param stdDevs the standard deviation of each input
 * @param correlation the correlation matrix, or null for independent inputs
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun rouhaniAxelssonVoidFractionPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult =
    JavaFluidTwophase.rouhaniAxelssonVoidFractionPropagate(values, stdDevs, correlation)

/**
 * Propagates the uncertainty of the inputs through `chisholm_b_coefficient` with independent inputs. The inputs are in the order of the plain method; a phases value is its four properties.
 *
 * @param gamma the measured input `gamma`
 * @param massFlux the measured input `mass_flux`
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun chisholmBCoefficient(gamma: Measured, massFlux: Measured): MeasuredResult =
    JavaFluidTwophase.chisholmBCoefficient(gamma, massFlux)

/**
 * Propagates the uncertainty of the inputs through `chisholm_b_coefficient`.
 *
 * @param values the nominal inputs in the order of the plain method
 * @param stdDevs the standard deviation of each input
 * @param correlation the correlation matrix, or null for independent inputs
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun chisholmBCoefficientPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult =
    JavaFluidTwophase.chisholmBCoefficientPropagate(values, stdDevs, correlation)

/**
 * Propagates the uncertainty of the inputs through `chisholm_b_multiplier` with independent inputs. The inputs are in the order of the plain method; a phases value is its four properties.
 *
 * @param x the measured input `x`
 * @param dpLiquidOnly the measured input `dp_liquid_only`
 * @param dpGasOnly the measured input `dp_gas_only`
 * @param massFlux the measured input `mass_flux`
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun chisholmBMultiplier(x: Measured, dpLiquidOnly: Measured, dpGasOnly: Measured, massFlux: Measured): MeasuredResult =
    JavaFluidTwophase.chisholmBMultiplier(x, dpLiquidOnly, dpGasOnly, massFlux)

/**
 * Propagates the uncertainty of the inputs through `chisholm_b_multiplier`.
 *
 * @param values the nominal inputs in the order of the plain method
 * @param stdDevs the standard deviation of each input
 * @param correlation the correlation matrix, or null for independent inputs
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun chisholmBMultiplierPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult =
    JavaFluidTwophase.chisholmBMultiplierPropagate(values, stdDevs, correlation)

/**
 * Propagates the uncertainty of the inputs through `chisholm_b_gradient` with independent inputs. The inputs are in the order of the plain method; a phases value is its four properties.
 *
 * @param x the measured input `x`
 * @param dpLiquidOnly the measured input `dp_liquid_only`
 * @param dpGasOnly the measured input `dp_gas_only`
 * @param massFlux the measured input `mass_flux`
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun chisholmBGradient(x: Measured, dpLiquidOnly: Measured, dpGasOnly: Measured, massFlux: Measured): MeasuredResult =
    JavaFluidTwophase.chisholmBGradient(x, dpLiquidOnly, dpGasOnly, massFlux)

/**
 * Propagates the uncertainty of the inputs through `chisholm_b_gradient`.
 *
 * @param values the nominal inputs in the order of the plain method
 * @param stdDevs the standard deviation of each input
 * @param correlation the correlation matrix, or null for independent inputs
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun chisholmBGradientPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult =
    JavaFluidTwophase.chisholmBGradientPropagate(values, stdDevs, correlation)

/**
 * Propagates the uncertainty of the inputs through `drift_flux_quality` with independent inputs. The inputs are in the order of the plain method; a phases value is its four properties.
 *
 * @param alpha the measured input `alpha`
 * @param rhoLiquid the measured input `rho_liquid`
 * @param rhoGas the measured input `rho_gas`
 * @param muLiquid the measured input `mu_liquid`
 * @param muGas the measured input `mu_gas`
 * @param massFlux the measured input `mass_flux`
 * @param c0 the measured input `c0`
 * @param driftVelocity the measured input `drift_velocity`
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun driftFluxQuality(alpha: Measured, rhoLiquid: Measured, rhoGas: Measured, muLiquid: Measured, muGas: Measured, massFlux: Measured, c0: Measured, driftVelocity: Measured): MeasuredResult =
    JavaFluidTwophase.driftFluxQuality(alpha, rhoLiquid, rhoGas, muLiquid, muGas, massFlux, c0, driftVelocity)

/**
 * Propagates the uncertainty of the inputs through `drift_flux_quality`.
 *
 * @param values the nominal inputs in the order of the plain method
 * @param stdDevs the standard deviation of each input
 * @param correlation the correlation matrix, or null for independent inputs
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun driftFluxQualityPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult =
    JavaFluidTwophase.driftFluxQualityPropagate(values, stdDevs, correlation)

/**
 * Propagates the uncertainty of the inputs through `total_superficial_velocity` with independent inputs. The inputs are in the order of the plain method; a phases value is its four properties.
 *
 * @param x the measured input `x`
 * @param rhoLiquid the measured input `rho_liquid`
 * @param rhoGas the measured input `rho_gas`
 * @param muLiquid the measured input `mu_liquid`
 * @param muGas the measured input `mu_gas`
 * @param massFlux the measured input `mass_flux`
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun totalSuperficialVelocity(x: Measured, rhoLiquid: Measured, rhoGas: Measured, muLiquid: Measured, muGas: Measured, massFlux: Measured): MeasuredResult =
    JavaFluidTwophase.totalSuperficialVelocity(x, rhoLiquid, rhoGas, muLiquid, muGas, massFlux)

/**
 * Propagates the uncertainty of the inputs through `total_superficial_velocity`.
 *
 * @param values the nominal inputs in the order of the plain method
 * @param stdDevs the standard deviation of each input
 * @param correlation the correlation matrix, or null for independent inputs
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun totalSuperficialVelocityPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult =
    JavaFluidTwophase.totalSuperficialVelocityPropagate(values, stdDevs, correlation)

/**
 * Propagates the uncertainty of the inputs through `thom_void_fraction` with independent inputs. The inputs are in the order of the plain method; a phases value is its four properties.
 *
 * @param x the measured input `x`
 * @param gamma the measured input `gamma`
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun thomVoidFraction(x: Measured, gamma: Measured): MeasuredResult =
    JavaFluidTwophase.thomVoidFraction(x, gamma)

/**
 * Propagates the uncertainty of the inputs through `thom_void_fraction`.
 *
 * @param values the nominal inputs in the order of the plain method
 * @param stdDevs the standard deviation of each input
 * @param correlation the correlation matrix, or null for independent inputs
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun thomVoidFractionPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult =
    JavaFluidTwophase.thomVoidFractionPropagate(values, stdDevs, correlation)

/**
 * Propagates the uncertainty of the inputs through `thom_boiling_superheat` with independent inputs. The inputs are in the order of the plain method; a phases value is its four properties.
 *
 * @param heatFlux the measured input `heat_flux`
 * @param pressure the measured input `pressure`
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun thomBoilingSuperheat(heatFlux: Measured, pressure: Measured): MeasuredResult =
    JavaFluidTwophase.thomBoilingSuperheat(heatFlux, pressure)

/**
 * Propagates the uncertainty of the inputs through `thom_boiling_superheat`.
 *
 * @param values the nominal inputs in the order of the plain method
 * @param stdDevs the standard deviation of each input
 * @param correlation the correlation matrix, or null for independent inputs
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun thomBoilingSuperheatPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult =
    JavaFluidTwophase.thomBoilingSuperheatPropagate(values, stdDevs, correlation)

/**
 * Propagates the uncertainty of the inputs through `cooper_pool_boiling_htc` with independent inputs. The inputs are in the order of the plain method; a phases value is its four properties.
 *
 * @param pR the measured input `p_r`
 * @param roughnessUm the measured input `roughness_um`
 * @param molarMass the measured input `molar_mass`
 * @param heatFlux the measured input `heat_flux`
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun cooperPoolBoilingHtc(pR: Measured, roughnessUm: Measured, molarMass: Measured, heatFlux: Measured): MeasuredResult =
    JavaFluidTwophase.cooperPoolBoilingHtc(pR, roughnessUm, molarMass, heatFlux)

/**
 * Propagates the uncertainty of the inputs through `cooper_pool_boiling_htc`.
 *
 * @param values the nominal inputs in the order of the plain method
 * @param stdDevs the standard deviation of each input
 * @param correlation the correlation matrix, or null for independent inputs
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun cooperPoolBoilingHtcPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult =
    JavaFluidTwophase.cooperPoolBoilingHtcPropagate(values, stdDevs, correlation)

/**
 * Propagates the uncertainty of the inputs through `chen_enhancement_factor` with independent inputs. The inputs are in the order of the plain method; a phases value is its four properties.
 *
 * @param xTt the measured input `x_tt`
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun chenEnhancementFactor(xTt: Measured): MeasuredResult =
    JavaFluidTwophase.chenEnhancementFactor(xTt)

/**
 * Propagates the uncertainty of the inputs through `chen_enhancement_factor`.
 *
 * @param values the nominal inputs in the order of the plain method
 * @param stdDevs the standard deviation of each input
 * @param correlation the correlation matrix, or null for independent inputs
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun chenEnhancementFactorPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult =
    JavaFluidTwophase.chenEnhancementFactorPropagate(values, stdDevs, correlation)

/**
 * Propagates the uncertainty of the inputs through `chen_suppression_factor` with independent inputs. The inputs are in the order of the plain method; a phases value is its four properties.
 *
 * @param reTp the measured input `re_tp`
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun chenSuppressionFactor(reTp: Measured): MeasuredResult =
    JavaFluidTwophase.chenSuppressionFactor(reTp)

/**
 * Propagates the uncertainty of the inputs through `chen_suppression_factor`.
 *
 * @param values the nominal inputs in the order of the plain method
 * @param stdDevs the standard deviation of each input
 * @param correlation the correlation matrix, or null for independent inputs
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun chenSuppressionFactorPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult =
    JavaFluidTwophase.chenSuppressionFactorPropagate(values, stdDevs, correlation)

/**
 * Propagates the uncertainty of the inputs through `nusselt_vertical_condensation_htc` with independent inputs. The inputs are in the order of the plain method; a phases value is its four properties.
 *
 * @param rhoLiquid the measured input `rho_liquid`
 * @param rhoGas the measured input `rho_gas`
 * @param muLiquid the measured input `mu_liquid`
 * @param kLiquid the measured input `k_liquid`
 * @param hFg the measured input `h_fg`
 * @param g the measured input `g`
 * @param length the measured input `length`
 * @param deltaT the measured input `delta_t`
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun nusseltVerticalCondensationHtc(rhoLiquid: Measured, rhoGas: Measured, muLiquid: Measured, kLiquid: Measured, hFg: Measured, g: Measured, length: Measured, deltaT: Measured): MeasuredResult =
    JavaFluidTwophase.nusseltVerticalCondensationHtc(rhoLiquid, rhoGas, muLiquid, kLiquid, hFg, g, length, deltaT)

/**
 * Propagates the uncertainty of the inputs through `nusselt_vertical_condensation_htc`.
 *
 * @param values the nominal inputs in the order of the plain method
 * @param stdDevs the standard deviation of each input
 * @param correlation the correlation matrix, or null for independent inputs
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun nusseltVerticalCondensationHtcPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult =
    JavaFluidTwophase.nusseltVerticalCondensationHtcPropagate(values, stdDevs, correlation)

/**
 * Propagates the uncertainty of the inputs through `shah_condensation_htc` with independent inputs. The inputs are in the order of the plain method; a phases value is its four properties.
 *
 * @param hLiquid the measured input `h_liquid`
 * @param x the measured input `x`
 * @param pR the measured input `p_r`
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun shahCondensationHtc(hLiquid: Measured, x: Measured, pR: Measured): MeasuredResult =
    JavaFluidTwophase.shahCondensationHtc(hLiquid, x, pR)

/**
 * Propagates the uncertainty of the inputs through `shah_condensation_htc`.
 *
 * @param values the nominal inputs in the order of the plain method
 * @param stdDevs the standard deviation of each input
 * @param correlation the correlation matrix, or null for independent inputs
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun shahCondensationHtcPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult =
    JavaFluidTwophase.shahCondensationHtcPropagate(values, stdDevs, correlation)

/**
 * Propagates the uncertainty of the inputs through `critical_pressure_ratio_leung` with independent inputs. The inputs are in the order of the plain method; a phases value is its four properties.
 *
 * @param w the measured input `w`
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun criticalPressureRatioLeung(w: Measured): MeasuredResult =
    JavaFluidTwophase.criticalPressureRatioLeung(w)

/**
 * Propagates the uncertainty of the inputs through `critical_pressure_ratio_leung`.
 *
 * @param values the nominal inputs in the order of the plain method
 * @param stdDevs the standard deviation of each input
 * @param correlation the correlation matrix, or null for independent inputs
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun criticalPressureRatioLeungPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult =
    JavaFluidTwophase.criticalPressureRatioLeungPropagate(values, stdDevs, correlation)

/**
 * Propagates the uncertainty of the inputs through `critical_mass_flux_leung` with independent inputs. The inputs are in the order of the plain method; a phases value is its four properties.
 *
 * @param w the measured input `w`
 * @param p0 the measured input `p0`
 * @param rho0 the measured input `rho0`
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun criticalMassFluxLeung(w: Measured, p0: Measured, rho0: Measured): MeasuredResult =
    JavaFluidTwophase.criticalMassFluxLeung(w, p0, rho0)

/**
 * Propagates the uncertainty of the inputs through `critical_mass_flux_leung`.
 *
 * @param values the nominal inputs in the order of the plain method
 * @param stdDevs the standard deviation of each input
 * @param correlation the correlation matrix, or null for independent inputs
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun criticalMassFluxLeungPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult =
    JavaFluidTwophase.criticalMassFluxLeungPropagate(values, stdDevs, correlation)

/**
 * Propagates the uncertainty of the inputs through `critical_slip_ratio_fauske` with independent inputs. The inputs are in the order of the plain method; a phases value is its four properties.
 *
 * @param rhoLiquid the measured input `rho_liquid`
 * @param rhoGas the measured input `rho_gas`
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun criticalSlipRatioFauske(rhoLiquid: Measured, rhoGas: Measured): MeasuredResult =
    JavaFluidTwophase.criticalSlipRatioFauske(rhoLiquid, rhoGas)

/**
 * Propagates the uncertainty of the inputs through `critical_slip_ratio_fauske`.
 *
 * @param values the nominal inputs in the order of the plain method
 * @param stdDevs the standard deviation of each input
 * @param correlation the correlation matrix, or null for independent inputs
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun criticalSlipRatioFauskePropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult =
    JavaFluidTwophase.criticalSlipRatioFauskePropagate(values, stdDevs, correlation)

/**
 * Propagates the uncertainty of the inputs through `critical_slip_ratio_moody` with independent inputs. The inputs are in the order of the plain method; a phases value is its four properties.
 *
 * @param rhoLiquid the measured input `rho_liquid`
 * @param rhoGas the measured input `rho_gas`
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun criticalSlipRatioMoody(rhoLiquid: Measured, rhoGas: Measured): MeasuredResult =
    JavaFluidTwophase.criticalSlipRatioMoody(rhoLiquid, rhoGas)

/**
 * Propagates the uncertainty of the inputs through `critical_slip_ratio_moody`.
 *
 * @param values the nominal inputs in the order of the plain method
 * @param stdDevs the standard deviation of each input
 * @param correlation the correlation matrix, or null for independent inputs
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun criticalSlipRatioMoodyPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult =
    JavaFluidTwophase.criticalSlipRatioMoodyPropagate(values, stdDevs, correlation)

/**
 * Propagates the uncertainty of the inputs through `fitting_multiplier_homogeneous` with independent inputs. The inputs are in the order of the plain method; a phases value is its four properties.
 *
 * @param x the measured input `x`
 * @param rhoLiquid the measured input `rho_liquid`
 * @param rhoGas the measured input `rho_gas`
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun fittingMultiplierHomogeneous(x: Measured, rhoLiquid: Measured, rhoGas: Measured): MeasuredResult =
    JavaFluidTwophase.fittingMultiplierHomogeneous(x, rhoLiquid, rhoGas)

/**
 * Propagates the uncertainty of the inputs through `fitting_multiplier_homogeneous`.
 *
 * @param values the nominal inputs in the order of the plain method
 * @param stdDevs the standard deviation of each input
 * @param correlation the correlation matrix, or null for independent inputs
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun fittingMultiplierHomogeneousPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult =
    JavaFluidTwophase.fittingMultiplierHomogeneousPropagate(values, stdDevs, correlation)

/**
 * Propagates the uncertainty of the inputs through `fitting_multiplier_chisholm` with independent inputs. The inputs are in the order of the plain method; a phases value is its four properties.
 *
 * @param x the measured input `x`
 * @param rhoLiquid the measured input `rho_liquid`
 * @param rhoGas the measured input `rho_gas`
 * @param b the measured input `b`
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun fittingMultiplierChisholm(x: Measured, rhoLiquid: Measured, rhoGas: Measured, b: Measured): MeasuredResult =
    JavaFluidTwophase.fittingMultiplierChisholm(x, rhoLiquid, rhoGas, b)

/**
 * Propagates the uncertainty of the inputs through `fitting_multiplier_chisholm`.
 *
 * @param values the nominal inputs in the order of the plain method
 * @param stdDevs the standard deviation of each input
 * @param correlation the correlation matrix, or null for independent inputs
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun fittingMultiplierChisholmPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult =
    JavaFluidTwophase.fittingMultiplierChisholmPropagate(values, stdDevs, correlation)

/**
 * Propagates the uncertainty of the inputs through `gronnerud_multiplier` with independent inputs. The inputs are in the order of the plain method; a phases value is its four properties.
 *
 * @param x the measured input `x`
 * @param rhoLiquid the measured input `rho_liquid`
 * @param rhoGas the measured input `rho_gas`
 * @param muLiquid the measured input `mu_liquid`
 * @param muGas the measured input `mu_gas`
 * @param massFlux the measured input `mass_flux`
 * @param diameter the measured input `diameter`
 * @param g the measured input `g`
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun gronnerudMultiplier(x: Measured, rhoLiquid: Measured, rhoGas: Measured, muLiquid: Measured, muGas: Measured, massFlux: Measured, diameter: Measured, g: Measured): MeasuredResult =
    JavaFluidTwophase.gronnerudMultiplier(x, rhoLiquid, rhoGas, muLiquid, muGas, massFlux, diameter, g)

/**
 * Propagates the uncertainty of the inputs through `gronnerud_multiplier`.
 *
 * @param values the nominal inputs in the order of the plain method
 * @param stdDevs the standard deviation of each input
 * @param correlation the correlation matrix, or null for independent inputs
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun gronnerudMultiplierPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult =
    JavaFluidTwophase.gronnerudMultiplierPropagate(values, stdDevs, correlation)

/**
 * Propagates the uncertainty of the inputs through `gronnerud_gradient` with independent inputs. The inputs are in the order of the plain method; a phases value is its four properties.
 *
 * @param x the measured input `x`
 * @param rhoLiquid the measured input `rho_liquid`
 * @param rhoGas the measured input `rho_gas`
 * @param muLiquid the measured input `mu_liquid`
 * @param muGas the measured input `mu_gas`
 * @param dpLiquidOnly the measured input `dp_liquid_only`
 * @param massFlux the measured input `mass_flux`
 * @param diameter the measured input `diameter`
 * @param g the measured input `g`
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun gronnerudGradient(x: Measured, rhoLiquid: Measured, rhoGas: Measured, muLiquid: Measured, muGas: Measured, dpLiquidOnly: Measured, massFlux: Measured, diameter: Measured, g: Measured): MeasuredResult =
    JavaFluidTwophase.gronnerudGradient(x, rhoLiquid, rhoGas, muLiquid, muGas, dpLiquidOnly, massFlux, diameter, g)

/**
 * Propagates the uncertainty of the inputs through `gronnerud_gradient`.
 *
 * @param values the nominal inputs in the order of the plain method
 * @param stdDevs the standard deviation of each input
 * @param correlation the correlation matrix, or null for independent inputs
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun gronnerudGradientPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult =
    JavaFluidTwophase.gronnerudGradientPropagate(values, stdDevs, correlation)

/**
 * Propagates the uncertainty of the inputs through `acceleration_pressure_change` with independent inputs. The inputs are in the order of the plain method; a phases value is its four properties.
 *
 * @param massFlux the measured input `mass_flux`
 * @param xIn the measured input `x_in`
 * @param alphaIn the measured input `alpha_in`
 * @param rhoLiquidIn the measured input `rho_liquid_in`
 * @param rhoGasIn the measured input `rho_gas_in`
 * @param muLiquidIn the measured input `mu_liquid_in`
 * @param muGasIn the measured input `mu_gas_in`
 * @param xOut the measured input `x_out`
 * @param alphaOut the measured input `alpha_out`
 * @param rhoLiquidOut the measured input `rho_liquid_out`
 * @param rhoGasOut the measured input `rho_gas_out`
 * @param muLiquidOut the measured input `mu_liquid_out`
 * @param muGasOut the measured input `mu_gas_out`
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun accelerationPressureChange(massFlux: Measured, xIn: Measured, alphaIn: Measured, rhoLiquidIn: Measured, rhoGasIn: Measured, muLiquidIn: Measured, muGasIn: Measured, xOut: Measured, alphaOut: Measured, rhoLiquidOut: Measured, rhoGasOut: Measured, muLiquidOut: Measured, muGasOut: Measured): MeasuredResult =
    JavaFluidTwophase.accelerationPressureChange(massFlux, xIn, alphaIn, rhoLiquidIn, rhoGasIn, muLiquidIn, muGasIn, xOut, alphaOut, rhoLiquidOut, rhoGasOut, muLiquidOut, muGasOut)

/**
 * Propagates the uncertainty of the inputs through `acceleration_pressure_change`.
 *
 * @param values the nominal inputs in the order of the plain method
 * @param stdDevs the standard deviation of each input
 * @param correlation the correlation matrix, or null for independent inputs
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun accelerationPressureChangePropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult =
    JavaFluidTwophase.accelerationPressureChangePropagate(values, stdDevs, correlation)

/**
 * Propagates the uncertainty of the inputs through `homogeneous_acceleration_pressure_change` with independent inputs. The inputs are in the order of the plain method; a phases value is its four properties.
 *
 * @param massFlux the measured input `mass_flux`
 * @param xIn the measured input `x_in`
 * @param rhoLiquidIn the measured input `rho_liquid_in`
 * @param rhoGasIn the measured input `rho_gas_in`
 * @param muLiquidIn the measured input `mu_liquid_in`
 * @param muGasIn the measured input `mu_gas_in`
 * @param xOut the measured input `x_out`
 * @param rhoLiquidOut the measured input `rho_liquid_out`
 * @param rhoGasOut the measured input `rho_gas_out`
 * @param muLiquidOut the measured input `mu_liquid_out`
 * @param muGasOut the measured input `mu_gas_out`
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun homogeneousAccelerationPressureChange(massFlux: Measured, xIn: Measured, rhoLiquidIn: Measured, rhoGasIn: Measured, muLiquidIn: Measured, muGasIn: Measured, xOut: Measured, rhoLiquidOut: Measured, rhoGasOut: Measured, muLiquidOut: Measured, muGasOut: Measured): MeasuredResult =
    JavaFluidTwophase.homogeneousAccelerationPressureChange(massFlux, xIn, rhoLiquidIn, rhoGasIn, muLiquidIn, muGasIn, xOut, rhoLiquidOut, rhoGasOut, muLiquidOut, muGasOut)

/**
 * Propagates the uncertainty of the inputs through `homogeneous_acceleration_pressure_change`.
 *
 * @param values the nominal inputs in the order of the plain method
 * @param stdDevs the standard deviation of each input
 * @param correlation the correlation matrix, or null for independent inputs
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun homogeneousAccelerationPressureChangePropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult =
    JavaFluidTwophase.homogeneousAccelerationPressureChangePropagate(values, stdDevs, correlation)

/**
 * Propagates the uncertainty of the inputs through `gregory_scott_void_fraction` with independent inputs. The inputs are in the order of the plain method; a phases value is its four properties.
 *
 * @param x the measured input `x`
 * @param rhoLiquid the measured input `rho_liquid`
 * @param rhoGas the measured input `rho_gas`
 * @param muLiquid the measured input `mu_liquid`
 * @param muGas the measured input `mu_gas`
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun gregoryScottVoidFraction(x: Measured, rhoLiquid: Measured, rhoGas: Measured, muLiquid: Measured, muGas: Measured): MeasuredResult =
    JavaFluidTwophase.gregoryScottVoidFraction(x, rhoLiquid, rhoGas, muLiquid, muGas)

/**
 * Propagates the uncertainty of the inputs through `gregory_scott_void_fraction`.
 *
 * @param values the nominal inputs in the order of the plain method
 * @param stdDevs the standard deviation of each input
 * @param correlation the correlation matrix, or null for independent inputs
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun gregoryScottVoidFractionPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult =
    JavaFluidTwophase.gregoryScottVoidFractionPropagate(values, stdDevs, correlation)

/**
 * Propagates the uncertainty of the inputs through `nicklin_wilkes_davidson_void_fraction` with independent inputs. The inputs are in the order of the plain method; a phases value is its four properties.
 *
 * @param x the measured input `x`
 * @param rhoLiquid the measured input `rho_liquid`
 * @param rhoGas the measured input `rho_gas`
 * @param muLiquid the measured input `mu_liquid`
 * @param muGas the measured input `mu_gas`
 * @param massFlux the measured input `mass_flux`
 * @param diameter the measured input `diameter`
 * @param g the measured input `g`
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun nicklinWilkesDavidsonVoidFraction(x: Measured, rhoLiquid: Measured, rhoGas: Measured, muLiquid: Measured, muGas: Measured, massFlux: Measured, diameter: Measured, g: Measured): MeasuredResult =
    JavaFluidTwophase.nicklinWilkesDavidsonVoidFraction(x, rhoLiquid, rhoGas, muLiquid, muGas, massFlux, diameter, g)

/**
 * Propagates the uncertainty of the inputs through `nicklin_wilkes_davidson_void_fraction`.
 *
 * @param values the nominal inputs in the order of the plain method
 * @param stdDevs the standard deviation of each input
 * @param correlation the correlation matrix, or null for independent inputs
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun nicklinWilkesDavidsonVoidFractionPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult =
    JavaFluidTwophase.nicklinWilkesDavidsonVoidFractionPropagate(values, stdDevs, correlation)

/**
 * Propagates the uncertainty of the inputs through `dix_void_fraction` with independent inputs. The inputs are in the order of the plain method; a phases value is its four properties.
 *
 * @param x the measured input `x`
 * @param rhoLiquid the measured input `rho_liquid`
 * @param rhoGas the measured input `rho_gas`
 * @param muLiquid the measured input `mu_liquid`
 * @param muGas the measured input `mu_gas`
 * @param sigma the measured input `sigma`
 * @param massFlux the measured input `mass_flux`
 * @param g the measured input `g`
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun dixVoidFraction(x: Measured, rhoLiquid: Measured, rhoGas: Measured, muLiquid: Measured, muGas: Measured, sigma: Measured, massFlux: Measured, g: Measured): MeasuredResult =
    JavaFluidTwophase.dixVoidFraction(x, rhoLiquid, rhoGas, muLiquid, muGas, sigma, massFlux, g)

/**
 * Propagates the uncertainty of the inputs through `dix_void_fraction`.
 *
 * @param values the nominal inputs in the order of the plain method
 * @param stdDevs the standard deviation of each input
 * @param correlation the correlation matrix, or null for independent inputs
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun dixVoidFractionPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult =
    JavaFluidTwophase.dixVoidFractionPropagate(values, stdDevs, correlation)

/**
 * Propagates the uncertainty of the inputs through `rouhani_axelsson_2_void_fraction` with independent inputs. The inputs are in the order of the plain method; a phases value is its four properties.
 *
 * @param x the measured input `x`
 * @param rhoLiquid the measured input `rho_liquid`
 * @param rhoGas the measured input `rho_gas`
 * @param muLiquid the measured input `mu_liquid`
 * @param muGas the measured input `mu_gas`
 * @param sigma the measured input `sigma`
 * @param massFlux the measured input `mass_flux`
 * @param diameter the measured input `diameter`
 * @param g the measured input `g`
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun rouhaniAxelsson2VoidFraction(x: Measured, rhoLiquid: Measured, rhoGas: Measured, muLiquid: Measured, muGas: Measured, sigma: Measured, massFlux: Measured, diameter: Measured, g: Measured): MeasuredResult =
    JavaFluidTwophase.rouhaniAxelsson2VoidFraction(x, rhoLiquid, rhoGas, muLiquid, muGas, sigma, massFlux, diameter, g)

/**
 * Propagates the uncertainty of the inputs through `rouhani_axelsson_2_void_fraction`.
 *
 * @param values the nominal inputs in the order of the plain method
 * @param stdDevs the standard deviation of each input
 * @param correlation the correlation matrix, or null for independent inputs
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun rouhaniAxelsson2VoidFractionPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult =
    JavaFluidTwophase.rouhaniAxelsson2VoidFractionPropagate(values, stdDevs, correlation)

/**
 * Propagates the uncertainty of the inputs through `fauske_void_fraction` with independent inputs. The inputs are in the order of the plain method; a phases value is its four properties.
 *
 * @param x the measured input `x`
 * @param rhoLiquid the measured input `rho_liquid`
 * @param rhoGas the measured input `rho_gas`
 * @param muLiquid the measured input `mu_liquid`
 * @param muGas the measured input `mu_gas`
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun fauskeVoidFraction(x: Measured, rhoLiquid: Measured, rhoGas: Measured, muLiquid: Measured, muGas: Measured): MeasuredResult =
    JavaFluidTwophase.fauskeVoidFraction(x, rhoLiquid, rhoGas, muLiquid, muGas)

/**
 * Propagates the uncertainty of the inputs through `fauske_void_fraction`.
 *
 * @param values the nominal inputs in the order of the plain method
 * @param stdDevs the standard deviation of each input
 * @param correlation the correlation matrix, or null for independent inputs
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun fauskeVoidFractionPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult =
    JavaFluidTwophase.fauskeVoidFractionPropagate(values, stdDevs, correlation)

/**
 * Propagates the uncertainty of the inputs through `huq_loth_void_fraction` with independent inputs. The inputs are in the order of the plain method; a phases value is its four properties.
 *
 * @param x the measured input `x`
 * @param rhoLiquid the measured input `rho_liquid`
 * @param rhoGas the measured input `rho_gas`
 * @param muLiquid the measured input `mu_liquid`
 * @param muGas the measured input `mu_gas`
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun huqLothVoidFraction(x: Measured, rhoLiquid: Measured, rhoGas: Measured, muLiquid: Measured, muGas: Measured): MeasuredResult =
    JavaFluidTwophase.huqLothVoidFraction(x, rhoLiquid, rhoGas, muLiquid, muGas)

/**
 * Propagates the uncertainty of the inputs through `huq_loth_void_fraction`.
 *
 * @param values the nominal inputs in the order of the plain method
 * @param stdDevs the standard deviation of each input
 * @param correlation the correlation matrix, or null for independent inputs
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun huqLothVoidFractionPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult =
    JavaFluidTwophase.huqLothVoidFractionPropagate(values, stdDevs, correlation)

/**
 * Propagates the uncertainty of the inputs through `baroczy_void_fraction` with independent inputs. The inputs are in the order of the plain method; a phases value is its four properties.
 *
 * @param x the measured input `x`
 * @param rhoLiquid the measured input `rho_liquid`
 * @param rhoGas the measured input `rho_gas`
 * @param muLiquid the measured input `mu_liquid`
 * @param muGas the measured input `mu_gas`
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun baroczyVoidFraction(x: Measured, rhoLiquid: Measured, rhoGas: Measured, muLiquid: Measured, muGas: Measured): MeasuredResult =
    JavaFluidTwophase.baroczyVoidFraction(x, rhoLiquid, rhoGas, muLiquid, muGas)

/**
 * Propagates the uncertainty of the inputs through `baroczy_void_fraction`.
 *
 * @param values the nominal inputs in the order of the plain method
 * @param stdDevs the standard deviation of each input
 * @param correlation the correlation matrix, or null for independent inputs
 * @return the result of the Java method of the same name
 * @throws FluidTwophaseException when the C library rejects an input
 */
fun baroczyVoidFractionPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): MeasuredResult =
    JavaFluidTwophase.baroczyVoidFractionPropagate(values, stdDevs, correlation)
