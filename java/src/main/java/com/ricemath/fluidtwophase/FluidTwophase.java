package com.ricemath.fluidtwophase;

/**
 * Two-phase flow functions over the C library {@code ricemath_fluid_twophase_capi}.
 *
 * <p>Every method has a {@code double} form and a {@code float} form. A method throws
 * {@link FluidTwophaseException} when the C library rejects the input.</p>
 */
public final class FluidTwophase {

    /** Quality-independent Chisholm constant for turbulent liquid and turbulent gas. */
    public static final double CHISHOLM_C_TT = 20.0;
    /** Chisholm constant for viscous liquid and turbulent gas. */
    public static final double CHISHOLM_C_VT = 12.0;
    /** Chisholm constant for turbulent liquid and viscous gas. */
    public static final double CHISHOLM_C_TV = 10.0;
    /** Chisholm constant for viscous liquid and viscous gas. */
    public static final double CHISHOLM_C_VV = 5.0;
    /** The constant of the Smith void fraction. */
    public static final double SMITH_K = 0.4;

    private FluidTwophase() {
    }

    /**
     * Gives the version of the C library.
     *
     * @return the version text
     */
    public static String version() {
        return Native.version();
    }

    /**
     * Packs the density and the viscosity of the liquid and of the gas into one checked value. You make it once and pass it to most other functions. Those functions then do not check these four numbers again.
     *
     * @param rhoLiquid the density of the liquid, in kg/m³. More than 0.
     * @param rhoGas the density of the gas, in kg/m³. More than 0 and less than `rho_liquid`.
     * @param muLiquid the dynamic viscosity of the liquid, in Pa s. More than 0.
     * @param muGas the dynamic viscosity of the gas, in Pa s. More than 0 and not more than `mu_liquid`.
     * @return the result of the C function {@code phases_new}
     * @throws FluidTwophaseException when the C library rejects an input
     */
    public static Phases phasesNew(double rhoLiquid, double rhoGas, double muLiquid, double muGas) {
        return Native.phases("phases_new", rhoLiquid, rhoGas, muLiquid, muGas);
    }

    /**
     * Packs the density and the viscosity of the liquid and of the gas into one checked value. You make it once and pass it to most other functions. Those functions then do not check these four numbers again.
     *
     * @param rhoLiquid the density of the liquid, in kg/m³. More than 0.
     * @param rhoGas the density of the gas, in kg/m³. More than 0 and less than `rho_liquid`.
     * @param muLiquid the dynamic viscosity of the liquid, in Pa s. More than 0.
     * @param muGas the dynamic viscosity of the gas, in Pa s. More than 0 and not more than `mu_liquid`.
     * @return the result of the C function {@code phases_new_f32}
     * @throws FluidTwophaseException when the C library rejects an input
     */
    public static PhasesF32 phasesNew(float rhoLiquid, float rhoGas, float muLiquid, float muGas) {
        return Native.phasesF32("phases_new_f32", rhoLiquid, rhoGas, muLiquid, muGas);
    }

    /**
     * Tells you how much of the pipe cross-section the gas fills, when gas and liquid move at the same speed. Use it for a first estimate, or for a well mixed flow.
     *
     * @param x the quality, no unit. From 0 to 1, both included.
     * @param phases the densities and viscosities of the two phases.
     * @return the result of the C function {@code homogeneous_void_fraction}
     * @throws FluidTwophaseException when the C library rejects an input
     */
    public static double homogeneousVoidFraction(double x, Phases phases) {
        return Native.real("homogeneous_void_fraction", x, phases);
    }

    /**
     * Tells you how much of the pipe cross-section the gas fills, when gas and liquid move at the same speed. Use it for a first estimate, or for a well mixed flow.
     *
     * @param x the quality, no unit. From 0 to 1, both included.
     * @param phases the densities and viscosities of the two phases.
     * @return the result of the C function {@code homogeneous_void_fraction_f32}
     * @throws FluidTwophaseException when the C library rejects an input
     */
    public static float homogeneousVoidFraction(float x, PhasesF32 phases) {
        return Native.realF32("homogeneous_void_fraction_f32", x, phases);
    }

    /**
     * Tells you the density of the gas-liquid mixture, when gas and liquid move at the same speed. Use it when you need the weight of the mixture in the pipe.
     *
     * @param x the quality, no unit. From 0 to 1, both included.
     * @param phases the densities and viscosities of the two phases.
     * @return the result of the C function {@code homogeneous_density}
     * @throws FluidTwophaseException when the C library rejects an input
     */
    public static double homogeneousDensity(double x, Phases phases) {
        return Native.real("homogeneous_density", x, phases);
    }

    /**
     * Tells you the density of the gas-liquid mixture, when gas and liquid move at the same speed. Use it when you need the weight of the mixture in the pipe.
     *
     * @param x the quality, no unit. From 0 to 1, both included.
     * @param phases the densities and viscosities of the two phases.
     * @return the result of the C function {@code homogeneous_density_f32}
     * @throws FluidTwophaseException when the C library rejects an input
     */
    public static float homogeneousDensity(float x, PhasesF32 phases) {
        return Native.realF32("homogeneous_density_f32", x, phases);
    }

    /**
     * Tells you the viscosity of the gas-liquid mixture, when you treat it as one fluid. Use it when you need one viscosity for the whole flow.
     *
     * @param x the quality, no unit. From 0 to 1, both included.
     * @param phases the densities and viscosities of the two phases.
     * @return the result of the C function {@code mcadams_viscosity}
     * @throws FluidTwophaseException when the C library rejects an input
     */
    public static double mcadamsViscosity(double x, Phases phases) {
        return Native.real("mcadams_viscosity", x, phases);
    }

    /**
     * Tells you the viscosity of the gas-liquid mixture, when you treat it as one fluid. Use it when you need one viscosity for the whole flow.
     *
     * @param x the quality, no unit. From 0 to 1, both included.
     * @param phases the densities and viscosities of the two phases.
     * @return the result of the C function {@code mcadams_viscosity_f32}
     * @throws FluidTwophaseException when the C library rejects an input
     */
    public static float mcadamsViscosity(float x, PhasesF32 phases) {
        return Native.realF32("mcadams_viscosity_f32", x, phases);
    }

    /**
     * Tells you how much the liquid dominates the flow, as one number. A small number means mostly gas. A large number means mostly liquid. Use it with the Lockhart-Martinelli methods, when both phases flow fast and in a rough, swirling way (turbulent).
     *
     * @param x the quality, no unit. More than 0 and not more than 1.
     * @param phases the densities and viscosities of the two phases.
     * @return the result of the C function {@code lockhart_martinelli_xtt}
     * @throws FluidTwophaseException when the C library rejects an input
     */
    public static double lockhartMartinelliXtt(double x, Phases phases) {
        return Native.real("lockhart_martinelli_xtt", x, phases);
    }

    /**
     * Tells you how much the liquid dominates the flow, as one number. A small number means mostly gas. A large number means mostly liquid. Use it with the Lockhart-Martinelli methods, when both phases flow fast and in a rough, swirling way (turbulent).
     *
     * @param x the quality, no unit. More than 0 and not more than 1.
     * @param phases the densities and viscosities of the two phases.
     * @return the result of the C function {@code lockhart_martinelli_xtt_f32}
     * @throws FluidTwophaseException when the C library rejects an input
     */
    public static float lockhartMartinelliXtt(float x, PhasesF32 phases) {
        return Native.realF32("lockhart_martinelli_xtt_f32", x, phases);
    }

    /**
     * Tells you how much of the pipe cross-section the gas fills, when you know the quality and how much faster the gas moves than the liquid. Use it when you have a measured or chosen slip ratio.
     *
     * @param x the quality, no unit. From 0 to 1, both included.
     * @param phases the densities and viscosities of the two phases.
     * @param slip the slip ratio, no unit. More than 0.
     * @return the result of the C function {@code slip_void_fraction}
     * @throws FluidTwophaseException when the C library rejects an input
     */
    public static double slipVoidFraction(double x, Phases phases, double slip) {
        return Native.real("slip_void_fraction", x, phases, slip);
    }

    /**
     * Tells you how much of the pipe cross-section the gas fills, when you know the quality and how much faster the gas moves than the liquid. Use it when you have a measured or chosen slip ratio.
     *
     * @param x the quality, no unit. From 0 to 1, both included.
     * @param phases the densities and viscosities of the two phases.
     * @param slip the slip ratio, no unit. More than 0.
     * @return the result of the C function {@code slip_void_fraction_f32}
     * @throws FluidTwophaseException when the C library rejects an input
     */
    public static float slipVoidFraction(float x, PhasesF32 phases, float slip) {
        return Native.realF32("slip_void_fraction_f32", x, phases, slip);
    }

    /**
     * Tells you the void fraction with a simple guess for how much faster the gas moves. The guess uses only the densities. Use it for a quick estimate.
     *
     * @param x the quality, no unit. From 0 to 1, both included.
     * @param phases the densities and viscosities of the two phases.
     * @return the result of the C function {@code zivi_void_fraction}
     * @throws FluidTwophaseException when the C library rejects an input
     */
    public static double ziviVoidFraction(double x, Phases phases) {
        return Native.real("zivi_void_fraction", x, phases);
    }

    /**
     * Tells you the void fraction with a simple guess for how much faster the gas moves. The guess uses only the densities. Use it for a quick estimate.
     *
     * @param x the quality, no unit. From 0 to 1, both included.
     * @param phases the densities and viscosities of the two phases.
     * @return the result of the C function {@code zivi_void_fraction_f32}
     * @throws FluidTwophaseException when the C library rejects an input
     */
    public static float ziviVoidFraction(float x, PhasesF32 phases) {
        return Native.realF32("zivi_void_fraction_f32", x, phases);
    }

    /**
     * Tells you the void fraction with a guess for the speed difference that also depends on the quality. Use it when you want a result that goes to the right limits at quality 0 and 1.
     *
     * @param x the quality, no unit. From 0 to 1, both included.
     * @param phases the densities and viscosities of the two phases.
     * @return the result of the C function {@code chisholm_void_fraction}
     * @throws FluidTwophaseException when the C library rejects an input
     */
    public static double chisholmVoidFraction(double x, Phases phases) {
        return Native.real("chisholm_void_fraction", x, phases);
    }

    /**
     * Tells you the void fraction with a guess for the speed difference that also depends on the quality. Use it when you want a result that goes to the right limits at quality 0 and 1.
     *
     * @param x the quality, no unit. From 0 to 1, both included.
     * @param phases the densities and viscosities of the two phases.
     * @return the result of the C function {@code chisholm_void_fraction_f32}
     * @throws FluidTwophaseException when the C library rejects an input
     */
    public static float chisholmVoidFraction(float x, PhasesF32 phases) {
        return Native.realF32("chisholm_void_fraction_f32", x, phases);
    }

    /**
     * Tells you the void fraction with a model in which part of the liquid moves with the gas. Use it for a comparison with other estimates.
     *
     * @param x the quality, no unit. From 0 to 1, both included.
     * @param phases the densities and viscosities of the two phases.
     * @return the result of the C function {@code smith_void_fraction}
     * @throws FluidTwophaseException when the C library rejects an input
     */
    public static double smithVoidFraction(double x, Phases phases) {
        return Native.real("smith_void_fraction", x, phases);
    }

    /**
     * Tells you the void fraction with a model in which part of the liquid moves with the gas. Use it for a comparison with other estimates.
     *
     * @param x the quality, no unit. From 0 to 1, both included.
     * @param phases the densities and viscosities of the two phases.
     * @return the result of the C function {@code smith_void_fraction_f32}
     * @throws FluidTwophaseException when the C library rejects an input
     */
    public static float smithVoidFraction(float x, PhasesF32 phases) {
        return Native.realF32("smith_void_fraction_f32", x, phases);
    }

    /**
     * Tells you the void fraction as a fixed share of the well mixed value. Use it for a quick estimate that is lower than the well mixed one.
     *
     * @param x the quality, no unit. From 0 to 1, both included.
     * @param phases the densities and viscosities of the two phases.
     * @return the result of the C function {@code armand_void_fraction}
     * @throws FluidTwophaseException when the C library rejects an input
     */
    public static double armandVoidFraction(double x, Phases phases) {
        return Native.real("armand_void_fraction", x, phases);
    }

    /**
     * Tells you the void fraction as a fixed share of the well mixed value. Use it for a quick estimate that is lower than the well mixed one.
     *
     * @param x the quality, no unit. From 0 to 1, both included.
     * @param phases the densities and viscosities of the two phases.
     * @return the result of the C function {@code armand_void_fraction_f32}
     * @throws FluidTwophaseException when the C library rejects an input
     */
    public static float armandVoidFraction(float x, PhasesF32 phases) {
        return Native.realF32("armand_void_fraction_f32", x, phases);
    }

    /**
     * Tells you the void fraction from the Lockhart-Martinelli parameter, which compares the liquid and the gas. Use it when you already work with the Lockhart-Martinelli method.
     *
     * @param x the quality, no unit. From 0 to 1, both included.
     * @param phases the densities and viscosities of the two phases.
     * @return the result of the C function {@code lockhart_martinelli_void_fraction}
     * @throws FluidTwophaseException when the C library rejects an input
     */
    public static double lockhartMartinelliVoidFraction(double x, Phases phases) {
        return Native.real("lockhart_martinelli_void_fraction", x, phases);
    }

    /**
     * Tells you the void fraction from the Lockhart-Martinelli parameter, which compares the liquid and the gas. Use it when you already work with the Lockhart-Martinelli method.
     *
     * @param x the quality, no unit. From 0 to 1, both included.
     * @param phases the densities and viscosities of the two phases.
     * @return the result of the C function {@code lockhart_martinelli_void_fraction_f32}
     * @throws FluidTwophaseException when the C library rejects an input
     */
    public static float lockhartMartinelliVoidFraction(float x, PhasesF32 phases) {
        return Native.realF32("lockhart_martinelli_void_fraction_f32", x, phases);
    }

    /**
     * Tells you how much the liquid dominates the pressure loss. Use it when you have the pressure loss of each phase alone.
     *
     * @param dpLiquid the friction pressure gradient of the liquid alone, in Pa/m. 0 or more.
     * @param dpGas the friction pressure gradient of the gas alone, in the same unit. More than 0.
     * @return the result of the C function {@code martinelli_parameter}
     * @throws FluidTwophaseException when the C library rejects an input
     */
    public static double martinelliParameter(double dpLiquid, double dpGas) {
        return Native.real("martinelli_parameter", dpLiquid, dpGas);
    }

    /**
     * Tells you how much the liquid dominates the pressure loss. Use it when you have the pressure loss of each phase alone.
     *
     * @param dpLiquid the friction pressure gradient of the liquid alone, in Pa/m. 0 or more.
     * @param dpGas the friction pressure gradient of the gas alone, in the same unit. More than 0.
     * @return the result of the C function {@code martinelli_parameter_f32}
     * @throws FluidTwophaseException when the C library rejects an input
     */
    public static float martinelliParameter(float dpLiquid, float dpGas) {
        return Native.realF32("martinelli_parameter_f32", dpLiquid, dpGas);
    }

    /**
     * Tells you how many times the two-phase pressure loss is bigger than the loss of the liquid alone. Use it with the Martinelli parameter.
     *
     * @param martinelli the Martinelli parameter, no unit. More than 0.
     * @param c the Chisholm constant, no unit. 0 or more. Use one of the constants `CHISHOLM_C_TT` (20), `CHISHOLM_C_VT` (12), `CHISHOLM_C_TV` (10) or `CHISHOLM_C_VV` (5).
     * @return the result of the C function {@code chisholm_liquid_multiplier}
     * @throws FluidTwophaseException when the C library rejects an input
     */
    public static double chisholmLiquidMultiplier(double martinelli, double c) {
        return Native.real("chisholm_liquid_multiplier", martinelli, c);
    }

    /**
     * Tells you how many times the two-phase pressure loss is bigger than the loss of the liquid alone. Use it with the Martinelli parameter.
     *
     * @param martinelli the Martinelli parameter, no unit. More than 0.
     * @param c the Chisholm constant, no unit. 0 or more. Use one of the constants `CHISHOLM_C_TT` (20), `CHISHOLM_C_VT` (12), `CHISHOLM_C_TV` (10) or `CHISHOLM_C_VV` (5).
     * @return the result of the C function {@code chisholm_liquid_multiplier_f32}
     * @throws FluidTwophaseException when the C library rejects an input
     */
    public static float chisholmLiquidMultiplier(float martinelli, float c) {
        return Native.realF32("chisholm_liquid_multiplier_f32", martinelli, c);
    }

    /**
     * Tells you how many times the two-phase pressure loss is bigger than the loss of the gas alone. Use it with the Martinelli parameter.
     *
     * @param martinelli the Martinelli parameter, no unit. 0 or more.
     * @param c the Chisholm constant, no unit. 0 or more. Use one of the constants `CHISHOLM_C_TT`, `CHISHOLM_C_VT`, `CHISHOLM_C_TV` or `CHISHOLM_C_VV`.
     * @return the result of the C function {@code chisholm_gas_multiplier}
     * @throws FluidTwophaseException when the C library rejects an input
     */
    public static double chisholmGasMultiplier(double martinelli, double c) {
        return Native.real("chisholm_gas_multiplier", martinelli, c);
    }

    /**
     * Tells you how many times the two-phase pressure loss is bigger than the loss of the gas alone. Use it with the Martinelli parameter.
     *
     * @param martinelli the Martinelli parameter, no unit. 0 or more.
     * @param c the Chisholm constant, no unit. 0 or more. Use one of the constants `CHISHOLM_C_TT`, `CHISHOLM_C_VT`, `CHISHOLM_C_TV` or `CHISHOLM_C_VV`.
     * @return the result of the C function {@code chisholm_gas_multiplier_f32}
     * @throws FluidTwophaseException when the C library rejects an input
     */
    public static float chisholmGasMultiplier(float martinelli, float c) {
        return Native.realF32("chisholm_gas_multiplier_f32", martinelli, c);
    }

    /**
     * Tells you the pressure loss for each metre of pipe for the gas-liquid flow, when you know the loss of each phase alone. Use it for a first design estimate.
     *
     * @param dpLiquid the friction pressure gradient of the liquid alone, in Pa/m. 0 or more.
     * @param dpGas the friction pressure gradient of the gas alone, in the same unit. 0 or more.
     * @param c the Chisholm constant, no unit. 0 or more.
     * @return the result of the C function {@code lockhart_martinelli_gradient}
     * @throws FluidTwophaseException when the C library rejects an input
     */
    public static double lockhartMartinelliGradient(double dpLiquid, double dpGas, double c) {
        return Native.real("lockhart_martinelli_gradient", dpLiquid, dpGas, c);
    }

    /**
     * Tells you the pressure loss for each metre of pipe for the gas-liquid flow, when you know the loss of each phase alone. Use it for a first design estimate.
     *
     * @param dpLiquid the friction pressure gradient of the liquid alone, in Pa/m. 0 or more.
     * @param dpGas the friction pressure gradient of the gas alone, in the same unit. 0 or more.
     * @param c the Chisholm constant, no unit. 0 or more.
     * @return the result of the C function {@code lockhart_martinelli_gradient_f32}
     * @throws FluidTwophaseException when the C library rejects an input
     */
    public static float lockhartMartinelliGradient(float dpLiquid, float dpGas, float c) {
        return Native.realF32("lockhart_martinelli_gradient_f32", dpLiquid, dpGas, c);
    }

    /**
     * Tells you the quality from the heat content of the fluid. Use it for a boiling flow, when you know the enthalpy of the mixture and of each phase.
     *
     * @param enthalpy the enthalpy of the mixture, in J/kg. Any finite number.
     * @param hLiquid the enthalpy of the liquid, in J/kg. Any finite number.
     * @param hGas the enthalpy of the gas, in J/kg. It must be more than `h_liquid`.
     * @return the result of the C function {@code equilibrium_quality}
     * @throws FluidTwophaseException when the C library rejects an input
     */
    public static double equilibriumQuality(double enthalpy, double hLiquid, double hGas) {
        return Native.real("equilibrium_quality", enthalpy, hLiquid, hGas);
    }

    /**
     * Tells you the quality from the heat content of the fluid. Use it for a boiling flow, when you know the enthalpy of the mixture and of each phase.
     *
     * @param enthalpy the enthalpy of the mixture, in J/kg. Any finite number.
     * @param hLiquid the enthalpy of the liquid, in J/kg. Any finite number.
     * @param hGas the enthalpy of the gas, in J/kg. It must be more than `h_liquid`.
     * @return the result of the C function {@code equilibrium_quality_f32}
     * @throws FluidTwophaseException when the C library rejects an input
     */
    public static float equilibriumQuality(float enthalpy, float hLiquid, float hGas) {
        return Native.realF32("equilibrium_quality_f32", enthalpy, hLiquid, hGas);
    }

    /**
     * Tells you how strong the push of the flow is compared to gravity, for the mixture. Use it when a correlation asks for a Froude number.
     *
     * @param massFlux the total mass flow for each unit of pipe cross-section, in kg/(m² s). 0 or more.
     * @param density the density of the mixture, in kg/m³. More than 0.
     * @param diameter the inside diameter of the pipe, in m. More than 0.
     * @param g the acceleration of gravity, in m/s². More than 0.
     * @return the result of the C function {@code two_phase_froude_number}
     * @throws FluidTwophaseException when the C library rejects an input
     */
    public static double twoPhaseFroudeNumber(double massFlux, double density, double diameter, double g) {
        return Native.real("two_phase_froude_number", massFlux, density, diameter, g);
    }

    /**
     * Tells you how strong the push of the flow is compared to gravity, for the mixture. Use it when a correlation asks for a Froude number.
     *
     * @param massFlux the total mass flow for each unit of pipe cross-section, in kg/(m² s). 0 or more.
     * @param density the density of the mixture, in kg/m³. More than 0.
     * @param diameter the inside diameter of the pipe, in m. More than 0.
     * @param g the acceleration of gravity, in m/s². More than 0.
     * @return the result of the C function {@code two_phase_froude_number_f32}
     * @throws FluidTwophaseException when the C library rejects an input
     */
    public static float twoPhaseFroudeNumber(float massFlux, float density, float diameter, float g) {
        return Native.realF32("two_phase_froude_number_f32", massFlux, density, diameter, g);
    }

    /**
     * Tells you how strong the push of the flow is compared to surface tension, for the mixture. Use it when a correlation asks for a Weber number.
     *
     * @param massFlux the total mass flow for each unit of pipe cross-section, in kg/(m² s). 0 or more.
     * @param density the density of the mixture, in kg/m³. More than 0.
     * @param diameter the inside diameter of the pipe, in m. More than 0.
     * @param sigma the surface tension of the liquid, in N/m. More than 0.
     * @return the result of the C function {@code two_phase_weber_number}
     * @throws FluidTwophaseException when the C library rejects an input
     */
    public static double twoPhaseWeberNumber(double massFlux, double density, double diameter, double sigma) {
        return Native.real("two_phase_weber_number", massFlux, density, diameter, sigma);
    }

    /**
     * Tells you how strong the push of the flow is compared to surface tension, for the mixture. Use it when a correlation asks for a Weber number.
     *
     * @param massFlux the total mass flow for each unit of pipe cross-section, in kg/(m² s). 0 or more.
     * @param density the density of the mixture, in kg/m³. More than 0.
     * @param diameter the inside diameter of the pipe, in m. More than 0.
     * @param sigma the surface tension of the liquid, in N/m. More than 0.
     * @return the result of the C function {@code two_phase_weber_number_f32}
     * @throws FluidTwophaseException when the C library rejects an input
     */
    public static float twoPhaseWeberNumber(float massFlux, float density, float diameter, float sigma) {
        return Native.realF32("two_phase_weber_number_f32", massFlux, density, diameter, sigma);
    }

    /**
     * Tells you the pressure loss for each metre of pipe for one fluid. Use it to get the liquid-only and gas-only values that the two-phase methods need.
     *
     * @param darcyF the Darcy friction factor, no unit. More than 0.
     * @param massFlux the mass flow for each unit of pipe cross-section, in kg/(m² s). 0 or more.
     * @param diameter the inside diameter of the pipe, in m. More than 0.
     * @param density the density of the fluid, in kg/m³. More than 0.
     * @return the result of the C function {@code friction_gradient}
     * @throws FluidTwophaseException when the C library rejects an input
     */
    public static double frictionGradient(double darcyF, double massFlux, double diameter, double density) {
        return Native.real("friction_gradient", darcyF, massFlux, diameter, density);
    }

    /**
     * Tells you the pressure loss for each metre of pipe for one fluid. Use it to get the liquid-only and gas-only values that the two-phase methods need.
     *
     * @param darcyF the Darcy friction factor, no unit. More than 0.
     * @param massFlux the mass flow for each unit of pipe cross-section, in kg/(m² s). 0 or more.
     * @param diameter the inside diameter of the pipe, in m. More than 0.
     * @param density the density of the fluid, in kg/m³. More than 0.
     * @return the result of the C function {@code friction_gradient_f32}
     * @throws FluidTwophaseException when the C library rejects an input
     */
    public static float frictionGradient(float darcyF, float massFlux, float diameter, float density) {
        return Native.realF32("friction_gradient_f32", darcyF, massFlux, diameter, density);
    }

    /**
     * Tells you the pressure loss for each metre of pipe for the gas-liquid flow, from the loss of each phase alone and the quality. Use it for a quick estimate over the whole range of the quality.
     *
     * @param x the quality, no unit. From 0 to 1, both included.
     * @param dpLiquidOnly the friction pressure gradient when all the flow is liquid, in Pa/m. 0 or more.
     * @param dpGasOnly the friction pressure gradient when all the flow is gas, in the same unit. 0 or more.
     * @return the result of the C function {@code muller_steinhagen_heck_gradient}
     * @throws FluidTwophaseException when the C library rejects an input
     */
    public static double mullerSteinhagenHeckGradient(double x, double dpLiquidOnly, double dpGasOnly) {
        return Native.real("muller_steinhagen_heck_gradient", x, dpLiquidOnly, dpGasOnly);
    }

    /**
     * Tells you the pressure loss for each metre of pipe for the gas-liquid flow, from the loss of each phase alone and the quality. Use it for a quick estimate over the whole range of the quality.
     *
     * @param x the quality, no unit. From 0 to 1, both included.
     * @param dpLiquidOnly the friction pressure gradient when all the flow is liquid, in Pa/m. 0 or more.
     * @param dpGasOnly the friction pressure gradient when all the flow is gas, in the same unit. 0 or more.
     * @return the result of the C function {@code muller_steinhagen_heck_gradient_f32}
     * @throws FluidTwophaseException when the C library rejects an input
     */
    public static float mullerSteinhagenHeckGradient(float x, float dpLiquidOnly, float dpGasOnly) {
        return Native.realF32("muller_steinhagen_heck_gradient_f32", x, dpLiquidOnly, dpGasOnly);
    }

    /**
     * Tells you how fast the gas would move if it filled the whole pipe cross-section alone. Use it to place a flow on a flow map.
     *
     * @param x the quality, no unit. From 0 to 1, both included.
     * @param phases the densities and viscosities of the two phases.
     * @param massFlux the total mass flow for each unit of pipe cross-section, in kg/(m² s). 0 or more.
     * @return the result of the C function {@code superficial_gas_velocity}
     * @throws FluidTwophaseException when the C library rejects an input
     */
    public static double superficialGasVelocity(double x, Phases phases, double massFlux) {
        return Native.real("superficial_gas_velocity", x, phases, massFlux);
    }

    /**
     * Tells you how fast the gas would move if it filled the whole pipe cross-section alone. Use it to place a flow on a flow map.
     *
     * @param x the quality, no unit. From 0 to 1, both included.
     * @param phases the densities and viscosities of the two phases.
     * @param massFlux the total mass flow for each unit of pipe cross-section, in kg/(m² s). 0 or more.
     * @return the result of the C function {@code superficial_gas_velocity_f32}
     * @throws FluidTwophaseException when the C library rejects an input
     */
    public static float superficialGasVelocity(float x, PhasesF32 phases, float massFlux) {
        return Native.realF32("superficial_gas_velocity_f32", x, phases, massFlux);
    }

    /**
     * Tells you how fast the liquid would move if it filled the whole pipe cross-section alone. Use it to place a flow on a flow map.
     *
     * @param x the quality, no unit. From 0 to 1, both included.
     * @param phases the densities and viscosities of the two phases.
     * @param massFlux the total mass flow for each unit of pipe cross-section, in kg/(m² s). 0 or more.
     * @return the result of the C function {@code superficial_liquid_velocity}
     * @throws FluidTwophaseException when the C library rejects an input
     */
    public static double superficialLiquidVelocity(double x, Phases phases, double massFlux) {
        return Native.real("superficial_liquid_velocity", x, phases, massFlux);
    }

    /**
     * Tells you how fast the liquid would move if it filled the whole pipe cross-section alone. Use it to place a flow on a flow map.
     *
     * @param x the quality, no unit. From 0 to 1, both included.
     * @param phases the densities and viscosities of the two phases.
     * @param massFlux the total mass flow for each unit of pipe cross-section, in kg/(m² s). 0 or more.
     * @return the result of the C function {@code superficial_liquid_velocity_f32}
     * @throws FluidTwophaseException when the C library rejects an input
     */
    public static float superficialLiquidVelocity(float x, PhasesF32 phases, float massFlux) {
        return Native.realF32("superficial_liquid_velocity_f32", x, phases, massFlux);
    }

    /**
     * Tells you the quality from the void fraction and the slip ratio. It is the reverse of `slip_void_fraction`. Use it when you measured the void fraction.
     *
     * @param alpha the void fraction, no unit. From 0 to 1, both included.
     * @param phases the densities and viscosities of the two phases.
     * @param slip the slip ratio, no unit. More than 0.
     * @return the result of the C function {@code slip_quality}
     * @throws FluidTwophaseException when the C library rejects an input
     */
    public static double slipQuality(double alpha, Phases phases, double slip) {
        return Native.real("slip_quality", alpha, phases, slip);
    }

    /**
     * Tells you the quality from the void fraction and the slip ratio. It is the reverse of `slip_void_fraction`. Use it when you measured the void fraction.
     *
     * @param alpha the void fraction, no unit. From 0 to 1, both included.
     * @param phases the densities and viscosities of the two phases.
     * @param slip the slip ratio, no unit. More than 0.
     * @return the result of the C function {@code slip_quality_f32}
     * @throws FluidTwophaseException when the C library rejects an input
     */
    public static float slipQuality(float alpha, PhasesF32 phases, float slip) {
        return Native.realF32("slip_quality_f32", alpha, phases, slip);
    }

    /**
     * Tells you how much faster the gas moves than the liquid, when you know the quality and the void fraction. Use it to check a void fraction that you measured.
     *
     * @param x the quality, no unit. More than 0 and less than 1.
     * @param alpha the void fraction, no unit. More than 0 and less than 1.
     * @param phases the densities and viscosities of the two phases.
     * @return the result of the C function {@code slip_ratio}
     * @throws FluidTwophaseException when the C library rejects an input
     */
    public static double slipRatio(double x, double alpha, Phases phases) {
        return Native.real("slip_ratio", x, alpha, phases);
    }

    /**
     * Tells you how much faster the gas moves than the liquid, when you know the quality and the void fraction. Use it to check a void fraction that you measured.
     *
     * @param x the quality, no unit. More than 0 and less than 1.
     * @param alpha the void fraction, no unit. More than 0 and less than 1.
     * @param phases the densities and viscosities of the two phases.
     * @return the result of the C function {@code slip_ratio_f32}
     * @throws FluidTwophaseException when the C library rejects an input
     */
    public static float slipRatio(float x, float alpha, PhasesF32 phases) {
        return Native.realF32("slip_ratio_f32", x, alpha, phases);
    }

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
     * @return the result of the C function {@code friedel_multiplier}
     * @throws FluidTwophaseException when the C library rejects an input
     */
    public static double friedelMultiplier(double x, Phases phases, double sigma, double massFlux, double diameter, double fLiquidOnly, double fGasOnly, double g) {
        return Native.real("friedel_multiplier", x, phases, sigma, massFlux, diameter, fLiquidOnly, fGasOnly, g);
    }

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
     * @return the result of the C function {@code friedel_multiplier_f32}
     * @throws FluidTwophaseException when the C library rejects an input
     */
    public static float friedelMultiplier(float x, PhasesF32 phases, float sigma, float massFlux, float diameter, float fLiquidOnly, float fGasOnly, float g) {
        return Native.realF32("friedel_multiplier_f32", x, phases, sigma, massFlux, diameter, fLiquidOnly, fGasOnly, g);
    }

    /**
     * Tells you the average density of the gas-liquid mixture in a piece of pipe. Use it to find the weight of the contents.
     *
     * @param alpha the void fraction, no unit. From 0 to 1, both included.
     * @param phases the densities and viscosities of the two phases.
     * @return the result of the C function {@code void_weighted_density}
     * @throws FluidTwophaseException when the C library rejects an input
     */
    public static double voidWeightedDensity(double alpha, Phases phases) {
        return Native.real("void_weighted_density", alpha, phases);
    }

    /**
     * Tells you the average density of the gas-liquid mixture in a piece of pipe. Use it to find the weight of the contents.
     *
     * @param alpha the void fraction, no unit. From 0 to 1, both included.
     * @param phases the densities and viscosities of the two phases.
     * @return the result of the C function {@code void_weighted_density_f32}
     * @throws FluidTwophaseException when the C library rejects an input
     */
    public static float voidWeightedDensity(float alpha, PhasesF32 phases) {
        return Native.realF32("void_weighted_density_f32", alpha, phases);
    }

    /**
     * Tells you the density that gives the right momentum (the push) of the flow. Use it for the pressure change that comes from a change of speed.
     *
     * @param x the quality, no unit. From 0 to 1, both included.
     * @param alpha the void fraction, no unit. More than 0 and less than 1.
     * @param phases the densities and viscosities of the two phases.
     * @return the result of the C function {@code momentum_density}
     * @throws FluidTwophaseException when the C library rejects an input
     */
    public static double momentumDensity(double x, double alpha, Phases phases) {
        return Native.real("momentum_density", x, alpha, phases);
    }

    /**
     * Tells you the density that gives the right momentum (the push) of the flow. Use it for the pressure change that comes from a change of speed.
     *
     * @param x the quality, no unit. From 0 to 1, both included.
     * @param alpha the void fraction, no unit. More than 0 and less than 1.
     * @param phases the densities and viscosities of the two phases.
     * @return the result of the C function {@code momentum_density_f32}
     * @throws FluidTwophaseException when the C library rejects an input
     */
    public static float momentumDensity(float x, float alpha, PhasesF32 phases) {
        return Native.realF32("momentum_density_f32", x, alpha, phases);
    }

    /**
     * Tells you the pressure change for each metre of pipe that comes from the weight of the fluid. Use it for a pipe that goes up or down.
     *
     * @param alpha the void fraction, no unit. From 0 to 1, both included.
     * @param phases the densities and viscosities of the two phases.
     * @param g the acceleration of gravity, in m/s². More than 0.
     * @param sinAngle the sine of the angle of the pipe above horizontal, no unit. From -1 (straight down) to 1 (straight up).
     * @return the result of the C function {@code hydrostatic_gradient}
     * @throws FluidTwophaseException when the C library rejects an input
     */
    public static double hydrostaticGradient(double alpha, Phases phases, double g, double sinAngle) {
        return Native.real("hydrostatic_gradient", alpha, phases, g, sinAngle);
    }

    /**
     * Tells you the pressure change for each metre of pipe that comes from the weight of the fluid. Use it for a pipe that goes up or down.
     *
     * @param alpha the void fraction, no unit. From 0 to 1, both included.
     * @param phases the densities and viscosities of the two phases.
     * @param g the acceleration of gravity, in m/s². More than 0.
     * @param sinAngle the sine of the angle of the pipe above horizontal, no unit. From -1 (straight down) to 1 (straight up).
     * @return the result of the C function {@code hydrostatic_gradient_f32}
     * @throws FluidTwophaseException when the C library rejects an input
     */
    public static float hydrostaticGradient(float alpha, PhasesF32 phases, float g, float sinAngle) {
        return Native.realF32("hydrostatic_gradient_f32", alpha, phases, g, sinAngle);
    }

    /**
     * Tells you how fast the gas really moves in the pipe. Use it when you know the void fraction.
     *
     * @param x the quality, no unit. From 0 to 1, both included.
     * @param alpha the void fraction, no unit. More than 0 and less than 1.
     * @param phases the densities and viscosities of the two phases.
     * @param massFlux the total mass flow for each unit of pipe cross-section, in kg/(m² s). 0 or more.
     * @return the result of the C function {@code gas_velocity}
     * @throws FluidTwophaseException when the C library rejects an input
     */
    public static double gasVelocity(double x, double alpha, Phases phases, double massFlux) {
        return Native.real("gas_velocity", x, alpha, phases, massFlux);
    }

    /**
     * Tells you how fast the gas really moves in the pipe. Use it when you know the void fraction.
     *
     * @param x the quality, no unit. From 0 to 1, both included.
     * @param alpha the void fraction, no unit. More than 0 and less than 1.
     * @param phases the densities and viscosities of the two phases.
     * @param massFlux the total mass flow for each unit of pipe cross-section, in kg/(m² s). 0 or more.
     * @return the result of the C function {@code gas_velocity_f32}
     * @throws FluidTwophaseException when the C library rejects an input
     */
    public static float gasVelocity(float x, float alpha, PhasesF32 phases, float massFlux) {
        return Native.realF32("gas_velocity_f32", x, alpha, phases, massFlux);
    }

    /**
     * Tells you how fast the liquid really moves in the pipe. Use it when you know the void fraction.
     *
     * @param x the quality, no unit. From 0 to 1, both included.
     * @param alpha the void fraction, no unit. More than 0 and less than 1.
     * @param phases the densities and viscosities of the two phases.
     * @param massFlux the total mass flow for each unit of pipe cross-section, in kg/(m² s). 0 or more.
     * @return the result of the C function {@code liquid_velocity}
     * @throws FluidTwophaseException when the C library rejects an input
     */
    public static double liquidVelocity(double x, double alpha, Phases phases, double massFlux) {
        return Native.real("liquid_velocity", x, alpha, phases, massFlux);
    }

    /**
     * Tells you how fast the liquid really moves in the pipe. Use it when you know the void fraction.
     *
     * @param x the quality, no unit. From 0 to 1, both included.
     * @param alpha the void fraction, no unit. More than 0 and less than 1.
     * @param phases the densities and viscosities of the two phases.
     * @param massFlux the total mass flow for each unit of pipe cross-section, in kg/(m² s). 0 or more.
     * @return the result of the C function {@code liquid_velocity_f32}
     * @throws FluidTwophaseException when the C library rejects an input
     */
    public static float liquidVelocity(float x, float alpha, PhasesF32 phases, float massFlux) {
        return Native.realF32("liquid_velocity_f32", x, alpha, phases, massFlux);
    }

    /**
     * Tells you how much of the pipe the gas fills, when you know how the gas spreads over the cross-section and how fast it rises through the liquid. Use it when you have values for these two effects.
     *
     * @param x the quality, no unit. From 0 to 1, both included.
     * @param phases the densities and viscosities of the two phases.
     * @param massFlux the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.
     * @param c0 the distribution parameter. It tells how the gas spreads over the cross-section. No unit. 1 or more.
     * @param driftVelocity the speed at which the gas rises through the liquid, in m/s. 0 or more.
     * @return the result of the C function {@code drift_flux_void_fraction}
     * @throws FluidTwophaseException when the C library rejects an input
     */
    public static double driftFluxVoidFraction(double x, Phases phases, double massFlux, double c0, double driftVelocity) {
        return Native.real("drift_flux_void_fraction", x, phases, massFlux, c0, driftVelocity);
    }

    /**
     * Tells you how much of the pipe the gas fills, when you know how the gas spreads over the cross-section and how fast it rises through the liquid. Use it when you have values for these two effects.
     *
     * @param x the quality, no unit. From 0 to 1, both included.
     * @param phases the densities and viscosities of the two phases.
     * @param massFlux the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.
     * @param c0 the distribution parameter. It tells how the gas spreads over the cross-section. No unit. 1 or more.
     * @param driftVelocity the speed at which the gas rises through the liquid, in m/s. 0 or more.
     * @return the result of the C function {@code drift_flux_void_fraction_f32}
     * @throws FluidTwophaseException when the C library rejects an input
     */
    public static float driftFluxVoidFraction(float x, PhasesF32 phases, float massFlux, float c0, float driftVelocity) {
        return Native.realF32("drift_flux_void_fraction_f32", x, phases, massFlux, c0, driftVelocity);
    }

    /**
     * Tells you the void fraction with a drift-flux estimate that needs no fitted constant from you. Use it when you know the surface tension.
     *
     * @param x the quality, no unit. From 0 to 1, both included.
     * @param phases the densities and viscosities of the two phases.
     * @param sigma the surface tension of the liquid, in N/m. More than 0.
     * @param massFlux the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.
     * @param g the acceleration of gravity, in m/s². More than 0 (9.81 on Earth).
     * @return the result of the C function {@code rouhani_axelsson_void_fraction}
     * @throws FluidTwophaseException when the C library rejects an input
     */
    public static double rouhaniAxelssonVoidFraction(double x, Phases phases, double sigma, double massFlux, double g) {
        return Native.real("rouhani_axelsson_void_fraction", x, phases, sigma, massFlux, g);
    }

    /**
     * Tells you the void fraction with a drift-flux estimate that needs no fitted constant from you. Use it when you know the surface tension.
     *
     * @param x the quality, no unit. From 0 to 1, both included.
     * @param phases the densities and viscosities of the two phases.
     * @param sigma the surface tension of the liquid, in N/m. More than 0.
     * @param massFlux the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.
     * @param g the acceleration of gravity, in m/s². More than 0 (9.81 on Earth).
     * @return the result of the C function {@code rouhani_axelsson_void_fraction_f32}
     * @throws FluidTwophaseException when the C library rejects an input
     */
    public static float rouhaniAxelssonVoidFraction(float x, PhasesF32 phases, float sigma, float massFlux, float g) {
        return Native.realF32("rouhani_axelsson_void_fraction_f32", x, phases, sigma, massFlux, g);
    }

    /**
     * Tells you the B coefficient that the Chisholm B method needs. It depends on the ratio of the two phase-alone losses and on the mass flux. Use it only when you want to see this number.
     *
     * @param gamma the square root of the gas-only gradient divided by the square root of the liquid-only gradient, no unit. More than 0.
     * @param massFlux the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.
     * @return the result of the C function {@code chisholm_b_coefficient}
     * @throws FluidTwophaseException when the C library rejects an input
     */
    public static double chisholmBCoefficient(double gamma, double massFlux) {
        return Native.real("chisholm_b_coefficient", gamma, massFlux);
    }

    /**
     * Tells you the B coefficient that the Chisholm B method needs. It depends on the ratio of the two phase-alone losses and on the mass flux. Use it only when you want to see this number.
     *
     * @param gamma the square root of the gas-only gradient divided by the square root of the liquid-only gradient, no unit. More than 0.
     * @param massFlux the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.
     * @return the result of the C function {@code chisholm_b_coefficient_f32}
     * @throws FluidTwophaseException when the C library rejects an input
     */
    public static float chisholmBCoefficient(float gamma, float massFlux) {
        return Native.realF32("chisholm_b_coefficient_f32", gamma, massFlux);
    }

    /**
     * Tells you how many times the two-phase pressure loss is bigger than the loss of the liquid alone, with the Chisholm B method. Use it for a design estimate.
     *
     * @param x the quality, no unit. From 0 to 1, both included.
     * @param dpLiquidOnly the friction pressure gradient when all the flow is liquid, in Pa/m. More than 0.
     * @param dpGasOnly the friction pressure gradient when all the flow is gas, in the same unit. More than 0.
     * @param massFlux the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.
     * @return the result of the C function {@code chisholm_b_multiplier}
     * @throws FluidTwophaseException when the C library rejects an input
     */
    public static double chisholmBMultiplier(double x, double dpLiquidOnly, double dpGasOnly, double massFlux) {
        return Native.real("chisholm_b_multiplier", x, dpLiquidOnly, dpGasOnly, massFlux);
    }

    /**
     * Tells you how many times the two-phase pressure loss is bigger than the loss of the liquid alone, with the Chisholm B method. Use it for a design estimate.
     *
     * @param x the quality, no unit. From 0 to 1, both included.
     * @param dpLiquidOnly the friction pressure gradient when all the flow is liquid, in Pa/m. More than 0.
     * @param dpGasOnly the friction pressure gradient when all the flow is gas, in the same unit. More than 0.
     * @param massFlux the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.
     * @return the result of the C function {@code chisholm_b_multiplier_f32}
     * @throws FluidTwophaseException when the C library rejects an input
     */
    public static float chisholmBMultiplier(float x, float dpLiquidOnly, float dpGasOnly, float massFlux) {
        return Native.realF32("chisholm_b_multiplier_f32", x, dpLiquidOnly, dpGasOnly, massFlux);
    }

    /**
     * Tells you the pressure loss for each metre of pipe for the gas-liquid flow, with the Chisholm B method. Use it for a design estimate.
     *
     * @param x the quality, no unit. From 0 to 1, both included.
     * @param dpLiquidOnly the friction pressure gradient when all the flow is liquid, in Pa/m. More than 0.
     * @param dpGasOnly the friction pressure gradient when all the flow is gas, in the same unit. More than 0.
     * @param massFlux the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.
     * @return the result of the C function {@code chisholm_b_gradient}
     * @throws FluidTwophaseException when the C library rejects an input
     */
    public static double chisholmBGradient(double x, double dpLiquidOnly, double dpGasOnly, double massFlux) {
        return Native.real("chisholm_b_gradient", x, dpLiquidOnly, dpGasOnly, massFlux);
    }

    /**
     * Tells you the pressure loss for each metre of pipe for the gas-liquid flow, with the Chisholm B method. Use it for a design estimate.
     *
     * @param x the quality, no unit. From 0 to 1, both included.
     * @param dpLiquidOnly the friction pressure gradient when all the flow is liquid, in Pa/m. More than 0.
     * @param dpGasOnly the friction pressure gradient when all the flow is gas, in the same unit. More than 0.
     * @param massFlux the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.
     * @return the result of the C function {@code chisholm_b_gradient_f32}
     * @throws FluidTwophaseException when the C library rejects an input
     */
    public static float chisholmBGradient(float x, float dpLiquidOnly, float dpGasOnly, float massFlux) {
        return Native.realF32("chisholm_b_gradient_f32", x, dpLiquidOnly, dpGasOnly, massFlux);
    }

    /**
     * Tells you the quality that gives a void fraction that you know, in the drift-flux model. It is the reverse of `drift_flux_void_fraction`. Use it when you measured the void fraction.
     *
     * @param alpha the void fraction, no unit. From 0 to 1, both included.
     * @param phases the densities and viscosities of the two phases.
     * @param massFlux the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.
     * @param c0 the distribution parameter, no unit. 1 or more.
     * @param driftVelocity the speed at which the gas rises through the liquid, in m/s. 0 or more.
     * @return the result of the C function {@code drift_flux_quality}
     * @throws FluidTwophaseException when the C library rejects an input
     */
    public static double driftFluxQuality(double alpha, Phases phases, double massFlux, double c0, double driftVelocity) {
        return Native.real("drift_flux_quality", alpha, phases, massFlux, c0, driftVelocity);
    }

    /**
     * Tells you the quality that gives a void fraction that you know, in the drift-flux model. It is the reverse of `drift_flux_void_fraction`. Use it when you measured the void fraction.
     *
     * @param alpha the void fraction, no unit. From 0 to 1, both included.
     * @param phases the densities and viscosities of the two phases.
     * @param massFlux the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.
     * @param c0 the distribution parameter, no unit. 1 or more.
     * @param driftVelocity the speed at which the gas rises through the liquid, in m/s. 0 or more.
     * @return the result of the C function {@code drift_flux_quality_f32}
     * @throws FluidTwophaseException when the C library rejects an input
     */
    public static float driftFluxQuality(float alpha, PhasesF32 phases, float massFlux, float c0, float driftVelocity) {
        return Native.realF32("drift_flux_quality_f32", alpha, phases, massFlux, c0, driftVelocity);
    }

    /**
     * Tells you the speed that the whole flow would have in the pipe. It is the gas part and the liquid part added. Use it for a flow map or a drift-flux model.
     *
     * @param x the quality, no unit. From 0 to 1, both included.
     * @param phases the densities and viscosities of the two phases.
     * @param massFlux the total mass flow for each unit of pipe cross-section, in kg/(m² s). 0 or more.
     * @return the result of the C function {@code total_superficial_velocity}
     * @throws FluidTwophaseException when the C library rejects an input
     */
    public static double totalSuperficialVelocity(double x, Phases phases, double massFlux) {
        return Native.real("total_superficial_velocity", x, phases, massFlux);
    }

    /**
     * Tells you the speed that the whole flow would have in the pipe. It is the gas part and the liquid part added. Use it for a flow map or a drift-flux model.
     *
     * @param x the quality, no unit. From 0 to 1, both included.
     * @param phases the densities and viscosities of the two phases.
     * @param massFlux the total mass flow for each unit of pipe cross-section, in kg/(m² s). 0 or more.
     * @return the result of the C function {@code total_superficial_velocity_f32}
     * @throws FluidTwophaseException when the C library rejects an input
     */
    public static float totalSuperficialVelocity(float x, PhasesF32 phases, float massFlux) {
        return Native.realF32("total_superficial_velocity_f32", x, phases, massFlux);
    }

    /**
     * Calls the C function thom_void_fraction.
     *
     * @param x the input x
     * @param gamma the input gamma
     * @return the result of the C function {@code thom_void_fraction}
     * @throws FluidTwophaseException when the C library rejects an input
     */
    public static double thomVoidFraction(double x, double gamma) {
        return Native.real("thom_void_fraction", x, gamma);
    }

    /**
     * Calls the C function thom_void_fraction_f32.
     *
     * @param x the input x
     * @param gamma the input gamma
     * @return the result of the C function {@code thom_void_fraction_f32}
     * @throws FluidTwophaseException when the C library rejects an input
     */
    public static float thomVoidFraction(float x, float gamma) {
        return Native.realF32("thom_void_fraction_f32", x, gamma);
    }

    /**
     * Calls the C function thom_boiling_superheat.
     *
     * @param heatFlux the input heat_flux
     * @param pressure the input pressure
     * @return the result of the C function {@code thom_boiling_superheat}
     * @throws FluidTwophaseException when the C library rejects an input
     */
    public static double thomBoilingSuperheat(double heatFlux, double pressure) {
        return Native.real("thom_boiling_superheat", heatFlux, pressure);
    }

    /**
     * Calls the C function thom_boiling_superheat_f32.
     *
     * @param heatFlux the input heat_flux
     * @param pressure the input pressure
     * @return the result of the C function {@code thom_boiling_superheat_f32}
     * @throws FluidTwophaseException when the C library rejects an input
     */
    public static float thomBoilingSuperheat(float heatFlux, float pressure) {
        return Native.realF32("thom_boiling_superheat_f32", heatFlux, pressure);
    }

    /**
     * Calls the C function cooper_pool_boiling_htc.
     *
     * @param pR the input p_r
     * @param roughnessUm the input roughness_um
     * @param molarMass the input molar_mass
     * @param heatFlux the input heat_flux
     * @return the result of the C function {@code cooper_pool_boiling_htc}
     * @throws FluidTwophaseException when the C library rejects an input
     */
    public static double cooperPoolBoilingHtc(double pR, double roughnessUm, double molarMass, double heatFlux) {
        return Native.real("cooper_pool_boiling_htc", pR, roughnessUm, molarMass, heatFlux);
    }

    /**
     * Calls the C function cooper_pool_boiling_htc_f32.
     *
     * @param pR the input p_r
     * @param roughnessUm the input roughness_um
     * @param molarMass the input molar_mass
     * @param heatFlux the input heat_flux
     * @return the result of the C function {@code cooper_pool_boiling_htc_f32}
     * @throws FluidTwophaseException when the C library rejects an input
     */
    public static float cooperPoolBoilingHtc(float pR, float roughnessUm, float molarMass, float heatFlux) {
        return Native.realF32("cooper_pool_boiling_htc_f32", pR, roughnessUm, molarMass, heatFlux);
    }

    /**
     * Calls the C function chen_enhancement_factor.
     *
     * @param xTt the input x_tt
     * @return the result of the C function {@code chen_enhancement_factor}
     * @throws FluidTwophaseException when the C library rejects an input
     */
    public static double chenEnhancementFactor(double xTt) {
        return Native.real("chen_enhancement_factor", xTt);
    }

    /**
     * Calls the C function chen_enhancement_factor_f32.
     *
     * @param xTt the input x_tt
     * @return the result of the C function {@code chen_enhancement_factor_f32}
     * @throws FluidTwophaseException when the C library rejects an input
     */
    public static float chenEnhancementFactor(float xTt) {
        return Native.realF32("chen_enhancement_factor_f32", xTt);
    }

    /**
     * Calls the C function chen_suppression_factor.
     *
     * @param reTp the input re_tp
     * @return the result of the C function {@code chen_suppression_factor}
     * @throws FluidTwophaseException when the C library rejects an input
     */
    public static double chenSuppressionFactor(double reTp) {
        return Native.real("chen_suppression_factor", reTp);
    }

    /**
     * Calls the C function chen_suppression_factor_f32.
     *
     * @param reTp the input re_tp
     * @return the result of the C function {@code chen_suppression_factor_f32}
     * @throws FluidTwophaseException when the C library rejects an input
     */
    public static float chenSuppressionFactor(float reTp) {
        return Native.realF32("chen_suppression_factor_f32", reTp);
    }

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
     * @return the result of the C function {@code nusselt_vertical_condensation_htc}
     * @throws FluidTwophaseException when the C library rejects an input
     */
    public static double nusseltVerticalCondensationHtc(double rhoLiquid, double rhoGas, double muLiquid, double kLiquid, double hFg, double g, double length, double deltaT) {
        return Native.real("nusselt_vertical_condensation_htc", rhoLiquid, rhoGas, muLiquid, kLiquid, hFg, g, length, deltaT);
    }

    /**
     * Calls the C function nusselt_vertical_condensation_htc_f32.
     *
     * @param rhoLiquid the input rho_liquid
     * @param rhoGas the input rho_gas
     * @param muLiquid the input mu_liquid
     * @param kLiquid the input k_liquid
     * @param hFg the input h_fg
     * @param g the input g
     * @param length the input length
     * @param deltaT the input delta_t
     * @return the result of the C function {@code nusselt_vertical_condensation_htc_f32}
     * @throws FluidTwophaseException when the C library rejects an input
     */
    public static float nusseltVerticalCondensationHtc(float rhoLiquid, float rhoGas, float muLiquid, float kLiquid, float hFg, float g, float length, float deltaT) {
        return Native.realF32("nusselt_vertical_condensation_htc_f32", rhoLiquid, rhoGas, muLiquid, kLiquid, hFg, g, length, deltaT);
    }

    /**
     * Calls the C function shah_condensation_htc.
     *
     * @param hLiquid the input h_liquid
     * @param x the input x
     * @param pR the input p_r
     * @return the result of the C function {@code shah_condensation_htc}
     * @throws FluidTwophaseException when the C library rejects an input
     */
    public static double shahCondensationHtc(double hLiquid, double x, double pR) {
        return Native.real("shah_condensation_htc", hLiquid, x, pR);
    }

    /**
     * Calls the C function shah_condensation_htc_f32.
     *
     * @param hLiquid the input h_liquid
     * @param x the input x
     * @param pR the input p_r
     * @return the result of the C function {@code shah_condensation_htc_f32}
     * @throws FluidTwophaseException when the C library rejects an input
     */
    public static float shahCondensationHtc(float hLiquid, float x, float pR) {
        return Native.realF32("shah_condensation_htc_f32", hLiquid, x, pR);
    }

    /**
     * Calls the C function critical_pressure_ratio_leung.
     *
     * @param w the input w
     * @return the result of the C function {@code critical_pressure_ratio_leung}
     * @throws FluidTwophaseException when the C library rejects an input
     */
    public static double criticalPressureRatioLeung(double w) {
        return Native.real("critical_pressure_ratio_leung", w);
    }

    /**
     * Calls the C function critical_pressure_ratio_leung_f32.
     *
     * @param w the input w
     * @return the result of the C function {@code critical_pressure_ratio_leung_f32}
     * @throws FluidTwophaseException when the C library rejects an input
     */
    public static float criticalPressureRatioLeung(float w) {
        return Native.realF32("critical_pressure_ratio_leung_f32", w);
    }

    /**
     * Calls the C function critical_mass_flux_leung.
     *
     * @param w the input w
     * @param p0 the input p0
     * @param rho0 the input rho0
     * @return the result of the C function {@code critical_mass_flux_leung}
     * @throws FluidTwophaseException when the C library rejects an input
     */
    public static double criticalMassFluxLeung(double w, double p0, double rho0) {
        return Native.real("critical_mass_flux_leung", w, p0, rho0);
    }

    /**
     * Calls the C function critical_mass_flux_leung_f32.
     *
     * @param w the input w
     * @param p0 the input p0
     * @param rho0 the input rho0
     * @return the result of the C function {@code critical_mass_flux_leung_f32}
     * @throws FluidTwophaseException when the C library rejects an input
     */
    public static float criticalMassFluxLeung(float w, float p0, float rho0) {
        return Native.realF32("critical_mass_flux_leung_f32", w, p0, rho0);
    }

    /**
     * Calls the C function critical_slip_ratio_fauske.
     *
     * @param rhoLiquid the input rho_liquid
     * @param rhoGas the input rho_gas
     * @return the result of the C function {@code critical_slip_ratio_fauske}
     * @throws FluidTwophaseException when the C library rejects an input
     */
    public static double criticalSlipRatioFauske(double rhoLiquid, double rhoGas) {
        return Native.real("critical_slip_ratio_fauske", rhoLiquid, rhoGas);
    }

    /**
     * Calls the C function critical_slip_ratio_fauske_f32.
     *
     * @param rhoLiquid the input rho_liquid
     * @param rhoGas the input rho_gas
     * @return the result of the C function {@code critical_slip_ratio_fauske_f32}
     * @throws FluidTwophaseException when the C library rejects an input
     */
    public static float criticalSlipRatioFauske(float rhoLiquid, float rhoGas) {
        return Native.realF32("critical_slip_ratio_fauske_f32", rhoLiquid, rhoGas);
    }

    /**
     * Calls the C function critical_slip_ratio_moody.
     *
     * @param rhoLiquid the input rho_liquid
     * @param rhoGas the input rho_gas
     * @return the result of the C function {@code critical_slip_ratio_moody}
     * @throws FluidTwophaseException when the C library rejects an input
     */
    public static double criticalSlipRatioMoody(double rhoLiquid, double rhoGas) {
        return Native.real("critical_slip_ratio_moody", rhoLiquid, rhoGas);
    }

    /**
     * Calls the C function critical_slip_ratio_moody_f32.
     *
     * @param rhoLiquid the input rho_liquid
     * @param rhoGas the input rho_gas
     * @return the result of the C function {@code critical_slip_ratio_moody_f32}
     * @throws FluidTwophaseException when the C library rejects an input
     */
    public static float criticalSlipRatioMoody(float rhoLiquid, float rhoGas) {
        return Native.realF32("critical_slip_ratio_moody_f32", rhoLiquid, rhoGas);
    }

    /**
     * Calls the C function fitting_multiplier_homogeneous.
     *
     * @param x the input x
     * @param rhoLiquid the input rho_liquid
     * @param rhoGas the input rho_gas
     * @return the result of the C function {@code fitting_multiplier_homogeneous}
     * @throws FluidTwophaseException when the C library rejects an input
     */
    public static double fittingMultiplierHomogeneous(double x, double rhoLiquid, double rhoGas) {
        return Native.real("fitting_multiplier_homogeneous", x, rhoLiquid, rhoGas);
    }

    /**
     * Calls the C function fitting_multiplier_homogeneous_f32.
     *
     * @param x the input x
     * @param rhoLiquid the input rho_liquid
     * @param rhoGas the input rho_gas
     * @return the result of the C function {@code fitting_multiplier_homogeneous_f32}
     * @throws FluidTwophaseException when the C library rejects an input
     */
    public static float fittingMultiplierHomogeneous(float x, float rhoLiquid, float rhoGas) {
        return Native.realF32("fitting_multiplier_homogeneous_f32", x, rhoLiquid, rhoGas);
    }

    /**
     * Calls the C function fitting_multiplier_chisholm.
     *
     * @param x the input x
     * @param rhoLiquid the input rho_liquid
     * @param rhoGas the input rho_gas
     * @param b the input b
     * @return the result of the C function {@code fitting_multiplier_chisholm}
     * @throws FluidTwophaseException when the C library rejects an input
     */
    public static double fittingMultiplierChisholm(double x, double rhoLiquid, double rhoGas, double b) {
        return Native.real("fitting_multiplier_chisholm", x, rhoLiquid, rhoGas, b);
    }

    /**
     * Calls the C function fitting_multiplier_chisholm_f32.
     *
     * @param x the input x
     * @param rhoLiquid the input rho_liquid
     * @param rhoGas the input rho_gas
     * @param b the input b
     * @return the result of the C function {@code fitting_multiplier_chisholm_f32}
     * @throws FluidTwophaseException when the C library rejects an input
     */
    public static float fittingMultiplierChisholm(float x, float rhoLiquid, float rhoGas, float b) {
        return Native.realF32("fitting_multiplier_chisholm_f32", x, rhoLiquid, rhoGas, b);
    }

    /**
     * Tells you how many times the two-phase pressure loss is bigger than the loss of the whole flow as liquid. Use it for refrigerant in a pipe.
     *
     * @param x the quality, no unit. From 0 to 1, both included.
     * @param phases the densities and viscosities of the two phases.
     * @param massFlux the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.
     * @param diameter the inside diameter of the pipe, in m. More than 0.
     * @param g the acceleration of gravity, in m/s². More than 0.
     * @return the result of the C function {@code gronnerud_multiplier}
     * @throws FluidTwophaseException when the C library rejects an input
     */
    public static double gronnerudMultiplier(double x, Phases phases, double massFlux, double diameter, double g) {
        return Native.real("gronnerud_multiplier", x, phases, massFlux, diameter, g);
    }

    /**
     * Tells you how many times the two-phase pressure loss is bigger than the loss of the whole flow as liquid. Use it for refrigerant in a pipe.
     *
     * @param x the quality, no unit. From 0 to 1, both included.
     * @param phases the densities and viscosities of the two phases.
     * @param massFlux the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.
     * @param diameter the inside diameter of the pipe, in m. More than 0.
     * @param g the acceleration of gravity, in m/s². More than 0.
     * @return the result of the C function {@code gronnerud_multiplier_f32}
     * @throws FluidTwophaseException when the C library rejects an input
     */
    public static float gronnerudMultiplier(float x, PhasesF32 phases, float massFlux, float diameter, float g) {
        return Native.realF32("gronnerud_multiplier_f32", x, phases, massFlux, diameter, g);
    }

    /**
     * Tells you the pressure loss for each metre of pipe for the gas-liquid flow, with the Gronnerud method. Use it for refrigerant when you know the liquid-only loss.
     *
     * @param x the quality, no unit. From 0 to 1, both included.
     * @param phases the densities and viscosities of the two phases.
     * @param dpLiquidOnly the friction pressure gradient when all the flow is liquid, in Pa/m. 0 or more.
     * @param massFlux the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.
     * @param diameter the inside diameter of the pipe, in m. More than 0.
     * @param g the acceleration of gravity, in m/s². More than 0.
     * @return the result of the C function {@code gronnerud_gradient}
     * @throws FluidTwophaseException when the C library rejects an input
     */
    public static double gronnerudGradient(double x, Phases phases, double dpLiquidOnly, double massFlux, double diameter, double g) {
        return Native.real("gronnerud_gradient", x, phases, dpLiquidOnly, massFlux, diameter, g);
    }

    /**
     * Tells you the pressure loss for each metre of pipe for the gas-liquid flow, with the Gronnerud method. Use it for refrigerant when you know the liquid-only loss.
     *
     * @param x the quality, no unit. From 0 to 1, both included.
     * @param phases the densities and viscosities of the two phases.
     * @param dpLiquidOnly the friction pressure gradient when all the flow is liquid, in Pa/m. 0 or more.
     * @param massFlux the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.
     * @param diameter the inside diameter of the pipe, in m. More than 0.
     * @param g the acceleration of gravity, in m/s². More than 0.
     * @return the result of the C function {@code gronnerud_gradient_f32}
     * @throws FluidTwophaseException when the C library rejects an input
     */
    public static float gronnerudGradient(float x, PhasesF32 phases, float dpLiquidOnly, float massFlux, float diameter, float g) {
        return Native.realF32("gronnerud_gradient_f32", x, phases, dpLiquidOnly, massFlux, diameter, g);
    }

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
     * @return the result of the C function {@code acceleration_pressure_change}
     * @throws FluidTwophaseException when the C library rejects an input
     */
    public static double accelerationPressureChange(double massFlux, double xIn, double alphaIn, Phases phasesIn, double xOut, double alphaOut, Phases phasesOut) {
        return Native.real("acceleration_pressure_change", massFlux, xIn, alphaIn, phasesIn, xOut, alphaOut, phasesOut);
    }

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
     * @return the result of the C function {@code acceleration_pressure_change_f32}
     * @throws FluidTwophaseException when the C library rejects an input
     */
    public static float accelerationPressureChange(float massFlux, float xIn, float alphaIn, PhasesF32 phasesIn, float xOut, float alphaOut, PhasesF32 phasesOut) {
        return Native.realF32("acceleration_pressure_change_f32", massFlux, xIn, alphaIn, phasesIn, xOut, alphaOut, phasesOut);
    }

    /**
     * Tells you the pressure change that comes from the flow speeding up, when gas and liquid move at the same speed. Use it for a simple estimate.
     *
     * @param massFlux the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.
     * @param xIn the quality at the inlet, no unit. From 0 to 1, both included.
     * @param phasesIn the phase properties at the inlet.
     * @param xOut the quality at the outlet, no unit. From 0 to 1, both included.
     * @param phasesOut the phase properties at the outlet.
     * @return the result of the C function {@code homogeneous_acceleration_pressure_change}
     * @throws FluidTwophaseException when the C library rejects an input
     */
    public static double homogeneousAccelerationPressureChange(double massFlux, double xIn, Phases phasesIn, double xOut, Phases phasesOut) {
        return Native.real("homogeneous_acceleration_pressure_change", massFlux, xIn, phasesIn, xOut, phasesOut);
    }

    /**
     * Tells you the pressure change that comes from the flow speeding up, when gas and liquid move at the same speed. Use it for a simple estimate.
     *
     * @param massFlux the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.
     * @param xIn the quality at the inlet, no unit. From 0 to 1, both included.
     * @param phasesIn the phase properties at the inlet.
     * @param xOut the quality at the outlet, no unit. From 0 to 1, both included.
     * @param phasesOut the phase properties at the outlet.
     * @return the result of the C function {@code homogeneous_acceleration_pressure_change_f32}
     * @throws FluidTwophaseException when the C library rejects an input
     */
    public static float homogeneousAccelerationPressureChange(float massFlux, float xIn, PhasesF32 phasesIn, float xOut, PhasesF32 phasesOut) {
        return Native.realF32("homogeneous_acceleration_pressure_change_f32", massFlux, xIn, phasesIn, xOut, phasesOut);
    }

    /**
     * Tells you the void fraction with a drift-flux estimate that needs only the quality and the phase properties. Use it for a quick estimate.
     *
     * @param x the quality, no unit. From 0 to 1, both included.
     * @param phases the densities and viscosities of the two phases.
     * @return the result of the C function {@code gregory_scott_void_fraction}
     * @throws FluidTwophaseException when the C library rejects an input
     */
    public static double gregoryScottVoidFraction(double x, Phases phases) {
        return Native.real("gregory_scott_void_fraction", x, phases);
    }

    /**
     * Tells you the void fraction with a drift-flux estimate that needs only the quality and the phase properties. Use it for a quick estimate.
     *
     * @param x the quality, no unit. From 0 to 1, both included.
     * @param phases the densities and viscosities of the two phases.
     * @return the result of the C function {@code gregory_scott_void_fraction_f32}
     * @throws FluidTwophaseException when the C library rejects an input
     */
    public static float gregoryScottVoidFraction(float x, PhasesF32 phases) {
        return Native.realF32("gregory_scott_void_fraction_f32", x, phases);
    }

    /**
     * Tells you the void fraction for a pipe in which the gas moves as big bubbles. You need the pipe diameter.
     *
     * @param x the quality, no unit. From 0 to 1, both included.
     * @param phases the densities and viscosities of the two phases.
     * @param massFlux the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.
     * @param diameter the inside diameter of the pipe, in m. More than 0.
     * @param g the acceleration of gravity, in m/s². More than 0.
     * @return the result of the C function {@code nicklin_wilkes_davidson_void_fraction}
     * @throws FluidTwophaseException when the C library rejects an input
     */
    public static double nicklinWilkesDavidsonVoidFraction(double x, Phases phases, double massFlux, double diameter, double g) {
        return Native.real("nicklin_wilkes_davidson_void_fraction", x, phases, massFlux, diameter, g);
    }

    /**
     * Tells you the void fraction for a pipe in which the gas moves as big bubbles. You need the pipe diameter.
     *
     * @param x the quality, no unit. From 0 to 1, both included.
     * @param phases the densities and viscosities of the two phases.
     * @param massFlux the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.
     * @param diameter the inside diameter of the pipe, in m. More than 0.
     * @param g the acceleration of gravity, in m/s². More than 0.
     * @return the result of the C function {@code nicklin_wilkes_davidson_void_fraction_f32}
     * @throws FluidTwophaseException when the C library rejects an input
     */
    public static float nicklinWilkesDavidsonVoidFraction(float x, PhasesF32 phases, float massFlux, float diameter, float g) {
        return Native.realF32("nicklin_wilkes_davidson_void_fraction_f32", x, phases, massFlux, diameter, g);
    }

    /**
     * Tells you the void fraction with a drift-flux estimate in which the spread of the gas depends on the density ratio. Use it for a vertical pipe.
     *
     * @param x the quality, no unit. From 0 to 1, both included.
     * @param phases the densities and viscosities of the two phases.
     * @param sigma the surface tension of the liquid, in N/m. More than 0.
     * @param massFlux the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.
     * @param g the acceleration of gravity, in m/s². More than 0.
     * @return the result of the C function {@code dix_void_fraction}
     * @throws FluidTwophaseException when the C library rejects an input
     */
    public static double dixVoidFraction(double x, Phases phases, double sigma, double massFlux, double g) {
        return Native.real("dix_void_fraction", x, phases, sigma, massFlux, g);
    }

    /**
     * Tells you the void fraction with a drift-flux estimate in which the spread of the gas depends on the density ratio. Use it for a vertical pipe.
     *
     * @param x the quality, no unit. From 0 to 1, both included.
     * @param phases the densities and viscosities of the two phases.
     * @param sigma the surface tension of the liquid, in N/m. More than 0.
     * @param massFlux the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.
     * @param g the acceleration of gravity, in m/s². More than 0.
     * @return the result of the C function {@code dix_void_fraction_f32}
     * @throws FluidTwophaseException when the C library rejects an input
     */
    public static float dixVoidFraction(float x, PhasesF32 phases, float sigma, float massFlux, float g) {
        return Native.realF32("dix_void_fraction_f32", x, phases, sigma, massFlux, g);
    }

    /**
     * Tells you the void fraction with a second form of the Rouhani-Axelsson estimate. This form also uses the pipe diameter. Use it when you know the diameter.
     *
     * @param x the quality, no unit. From 0 to 1, both included.
     * @param phases the densities and viscosities of the two phases.
     * @param sigma the surface tension of the liquid, in N/m. More than 0.
     * @param massFlux the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.
     * @param diameter the inside diameter of the pipe, in m. More than 0.
     * @param g the acceleration of gravity, in m/s². More than 0.
     * @return the result of the C function {@code rouhani_axelsson_2_void_fraction}
     * @throws FluidTwophaseException when the C library rejects an input
     */
    public static double rouhaniAxelsson2VoidFraction(double x, Phases phases, double sigma, double massFlux, double diameter, double g) {
        return Native.real("rouhani_axelsson_2_void_fraction", x, phases, sigma, massFlux, diameter, g);
    }

    /**
     * Tells you the void fraction with a second form of the Rouhani-Axelsson estimate. This form also uses the pipe diameter. Use it when you know the diameter.
     *
     * @param x the quality, no unit. From 0 to 1, both included.
     * @param phases the densities and viscosities of the two phases.
     * @param sigma the surface tension of the liquid, in N/m. More than 0.
     * @param massFlux the total mass flow for each unit of pipe cross-section, in kg/(m² s). More than 0.
     * @param diameter the inside diameter of the pipe, in m. More than 0.
     * @param g the acceleration of gravity, in m/s². More than 0.
     * @return the result of the C function {@code rouhani_axelsson_2_void_fraction_f32}
     * @throws FluidTwophaseException when the C library rejects an input
     */
    public static float rouhaniAxelsson2VoidFraction(float x, PhasesF32 phases, float sigma, float massFlux, float diameter, float g) {
        return Native.realF32("rouhani_axelsson_2_void_fraction_f32", x, phases, sigma, massFlux, diameter, g);
    }

    /**
     * Tells you the void fraction with a simple guess for the speed difference. The guess uses the square root of the density ratio. Use it for a quick estimate.
     *
     * @param x the quality, no unit. From 0 to 1, both included.
     * @param phases the densities and viscosities of the two phases.
     * @return the result of the C function {@code fauske_void_fraction}
     * @throws FluidTwophaseException when the C library rejects an input
     */
    public static double fauskeVoidFraction(double x, Phases phases) {
        return Native.real("fauske_void_fraction", x, phases);
    }

    /**
     * Tells you the void fraction with a simple guess for the speed difference. The guess uses the square root of the density ratio. Use it for a quick estimate.
     *
     * @param x the quality, no unit. From 0 to 1, both included.
     * @param phases the densities and viscosities of the two phases.
     * @return the result of the C function {@code fauske_void_fraction_f32}
     * @throws FluidTwophaseException when the C library rejects an input
     */
    public static float fauskeVoidFraction(float x, PhasesF32 phases) {
        return Native.realF32("fauske_void_fraction_f32", x, phases);
    }

    /**
     * Tells you the void fraction with a formula that uses only the quality and the density ratio. Use it when you do not know the speeds.
     *
     * @param x the quality, no unit. From 0 to 1, both included.
     * @param phases the densities and viscosities of the two phases.
     * @return the result of the C function {@code huq_loth_void_fraction}
     * @throws FluidTwophaseException when the C library rejects an input
     */
    public static double huqLothVoidFraction(double x, Phases phases) {
        return Native.real("huq_loth_void_fraction", x, phases);
    }

    /**
     * Tells you the void fraction with a formula that uses only the quality and the density ratio. Use it when you do not know the speeds.
     *
     * @param x the quality, no unit. From 0 to 1, both included.
     * @param phases the densities and viscosities of the two phases.
     * @return the result of the C function {@code huq_loth_void_fraction_f32}
     * @throws FluidTwophaseException when the C library rejects an input
     */
    public static float huqLothVoidFraction(float x, PhasesF32 phases) {
        return Native.realF32("huq_loth_void_fraction_f32", x, phases);
    }

    /**
     * Tells you the void fraction from the quality, the densities and the viscosities. Use it when the viscosity of the liquid is important.
     *
     * @param x the quality, no unit. From 0 to 1, both included.
     * @param phases the densities and viscosities of the two phases.
     * @return the result of the C function {@code baroczy_void_fraction}
     * @throws FluidTwophaseException when the C library rejects an input
     */
    public static double baroczyVoidFraction(double x, Phases phases) {
        return Native.real("baroczy_void_fraction", x, phases);
    }

    /**
     * Tells you the void fraction from the quality, the densities and the viscosities. Use it when the viscosity of the liquid is important.
     *
     * @param x the quality, no unit. From 0 to 1, both included.
     * @param phases the densities and viscosities of the two phases.
     * @return the result of the C function {@code baroczy_void_fraction_f32}
     * @throws FluidTwophaseException when the C library rejects an input
     */
    public static float baroczyVoidFraction(float x, PhasesF32 phases) {
        return Native.realF32("baroczy_void_fraction_f32", x, phases);
    }

    // BEGIN GENERATED UNCERTAIN OVERLOADS (python3 -I tools/gen_java_uncertain.py)

    /**
     * Propagates the uncertainty of the inputs through {@code homogeneous_void_fraction} with independent inputs.
     * The inputs are in the order of the plain method; a phases value is its four properties.
     *
     * @param x the measured input {@code x}
     * @param rhoLiquid the measured input {@code rho_liquid}
     * @param rhoGas the measured input {@code rho_gas}
     * @param muLiquid the measured input {@code mu_liquid}
     * @param muGas the measured input {@code mu_gas}
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws FluidTwophaseException when the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult homogeneousVoidFraction(Measured x, Measured rhoLiquid, Measured rhoGas, Measured muLiquid, Measured muGas) {
        return Propagation.propagate("homogeneous_void_fraction", new String[] {"x", "rho_liquid", "rho_gas", "mu_liquid", "mu_gas"},
            new Measured[] {x, rhoLiquid, rhoGas, muLiquid, muGas}, true);
    }

    /**
     * Propagates the uncertainty of the inputs through {@code homogeneous_void_fraction}.
     *
     * @param values the nominal inputs in the order of the plain method
     * @param stdDevs the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws FluidTwophaseException when the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult homogeneousVoidFractionPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Propagation.propagate("homogeneous_void_fraction", new String[] {"x", "rho_liquid", "rho_gas", "mu_liquid", "mu_gas"},
            values, stdDevs, correlation, true);
    }

    /**
     * Propagates the uncertainty of the inputs through {@code homogeneous_density} with independent inputs.
     * The inputs are in the order of the plain method; a phases value is its four properties.
     *
     * @param x the measured input {@code x}
     * @param rhoLiquid the measured input {@code rho_liquid}
     * @param rhoGas the measured input {@code rho_gas}
     * @param muLiquid the measured input {@code mu_liquid}
     * @param muGas the measured input {@code mu_gas}
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws FluidTwophaseException when the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult homogeneousDensity(Measured x, Measured rhoLiquid, Measured rhoGas, Measured muLiquid, Measured muGas) {
        return Propagation.propagate("homogeneous_density", new String[] {"x", "rho_liquid", "rho_gas", "mu_liquid", "mu_gas"},
            new Measured[] {x, rhoLiquid, rhoGas, muLiquid, muGas}, true);
    }

    /**
     * Propagates the uncertainty of the inputs through {@code homogeneous_density}.
     *
     * @param values the nominal inputs in the order of the plain method
     * @param stdDevs the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws FluidTwophaseException when the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult homogeneousDensityPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Propagation.propagate("homogeneous_density", new String[] {"x", "rho_liquid", "rho_gas", "mu_liquid", "mu_gas"},
            values, stdDevs, correlation, true);
    }

    /**
     * Propagates the uncertainty of the inputs through {@code mcadams_viscosity} with independent inputs.
     * The inputs are in the order of the plain method; a phases value is its four properties.
     *
     * @param x the measured input {@code x}
     * @param rhoLiquid the measured input {@code rho_liquid}
     * @param rhoGas the measured input {@code rho_gas}
     * @param muLiquid the measured input {@code mu_liquid}
     * @param muGas the measured input {@code mu_gas}
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws FluidTwophaseException when the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult mcadamsViscosity(Measured x, Measured rhoLiquid, Measured rhoGas, Measured muLiquid, Measured muGas) {
        return Propagation.propagate("mcadams_viscosity", new String[] {"x", "rho_liquid", "rho_gas", "mu_liquid", "mu_gas"},
            new Measured[] {x, rhoLiquid, rhoGas, muLiquid, muGas}, true);
    }

    /**
     * Propagates the uncertainty of the inputs through {@code mcadams_viscosity}.
     *
     * @param values the nominal inputs in the order of the plain method
     * @param stdDevs the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws FluidTwophaseException when the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult mcadamsViscosityPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Propagation.propagate("mcadams_viscosity", new String[] {"x", "rho_liquid", "rho_gas", "mu_liquid", "mu_gas"},
            values, stdDevs, correlation, true);
    }

    /**
     * Propagates the uncertainty of the inputs through {@code lockhart_martinelli_xtt} with independent inputs.
     * The inputs are in the order of the plain method; a phases value is its four properties.
     *
     * @param x the measured input {@code x}
     * @param rhoLiquid the measured input {@code rho_liquid}
     * @param rhoGas the measured input {@code rho_gas}
     * @param muLiquid the measured input {@code mu_liquid}
     * @param muGas the measured input {@code mu_gas}
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws FluidTwophaseException when the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult lockhartMartinelliXtt(Measured x, Measured rhoLiquid, Measured rhoGas, Measured muLiquid, Measured muGas) {
        return Propagation.propagate("lockhart_martinelli_xtt", new String[] {"x", "rho_liquid", "rho_gas", "mu_liquid", "mu_gas"},
            new Measured[] {x, rhoLiquid, rhoGas, muLiquid, muGas}, true);
    }

    /**
     * Propagates the uncertainty of the inputs through {@code lockhart_martinelli_xtt}.
     *
     * @param values the nominal inputs in the order of the plain method
     * @param stdDevs the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws FluidTwophaseException when the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult lockhartMartinelliXttPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Propagation.propagate("lockhart_martinelli_xtt", new String[] {"x", "rho_liquid", "rho_gas", "mu_liquid", "mu_gas"},
            values, stdDevs, correlation, true);
    }

    /**
     * Propagates the uncertainty of the inputs through {@code slip_void_fraction} with independent inputs.
     * The inputs are in the order of the plain method; a phases value is its four properties.
     *
     * @param x the measured input {@code x}
     * @param rhoLiquid the measured input {@code rho_liquid}
     * @param rhoGas the measured input {@code rho_gas}
     * @param muLiquid the measured input {@code mu_liquid}
     * @param muGas the measured input {@code mu_gas}
     * @param slip the measured input {@code slip}
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws FluidTwophaseException when the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult slipVoidFraction(Measured x, Measured rhoLiquid, Measured rhoGas, Measured muLiquid, Measured muGas, Measured slip) {
        return Propagation.propagate("slip_void_fraction", new String[] {"x", "rho_liquid", "rho_gas", "mu_liquid", "mu_gas", "slip"},
            new Measured[] {x, rhoLiquid, rhoGas, muLiquid, muGas, slip}, true);
    }

    /**
     * Propagates the uncertainty of the inputs through {@code slip_void_fraction}.
     *
     * @param values the nominal inputs in the order of the plain method
     * @param stdDevs the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws FluidTwophaseException when the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult slipVoidFractionPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Propagation.propagate("slip_void_fraction", new String[] {"x", "rho_liquid", "rho_gas", "mu_liquid", "mu_gas", "slip"},
            values, stdDevs, correlation, true);
    }

    /**
     * Propagates the uncertainty of the inputs through {@code zivi_void_fraction} with independent inputs.
     * The inputs are in the order of the plain method; a phases value is its four properties.
     *
     * @param x the measured input {@code x}
     * @param rhoLiquid the measured input {@code rho_liquid}
     * @param rhoGas the measured input {@code rho_gas}
     * @param muLiquid the measured input {@code mu_liquid}
     * @param muGas the measured input {@code mu_gas}
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws FluidTwophaseException when the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult ziviVoidFraction(Measured x, Measured rhoLiquid, Measured rhoGas, Measured muLiquid, Measured muGas) {
        return Propagation.propagate("zivi_void_fraction", new String[] {"x", "rho_liquid", "rho_gas", "mu_liquid", "mu_gas"},
            new Measured[] {x, rhoLiquid, rhoGas, muLiquid, muGas}, true);
    }

    /**
     * Propagates the uncertainty of the inputs through {@code zivi_void_fraction}.
     *
     * @param values the nominal inputs in the order of the plain method
     * @param stdDevs the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws FluidTwophaseException when the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult ziviVoidFractionPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Propagation.propagate("zivi_void_fraction", new String[] {"x", "rho_liquid", "rho_gas", "mu_liquid", "mu_gas"},
            values, stdDevs, correlation, true);
    }

    /**
     * Propagates the uncertainty of the inputs through {@code chisholm_void_fraction} with independent inputs.
     * The inputs are in the order of the plain method; a phases value is its four properties.
     *
     * @param x the measured input {@code x}
     * @param rhoLiquid the measured input {@code rho_liquid}
     * @param rhoGas the measured input {@code rho_gas}
     * @param muLiquid the measured input {@code mu_liquid}
     * @param muGas the measured input {@code mu_gas}
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws FluidTwophaseException when the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult chisholmVoidFraction(Measured x, Measured rhoLiquid, Measured rhoGas, Measured muLiquid, Measured muGas) {
        return Propagation.propagate("chisholm_void_fraction", new String[] {"x", "rho_liquid", "rho_gas", "mu_liquid", "mu_gas"},
            new Measured[] {x, rhoLiquid, rhoGas, muLiquid, muGas}, true);
    }

    /**
     * Propagates the uncertainty of the inputs through {@code chisholm_void_fraction}.
     *
     * @param values the nominal inputs in the order of the plain method
     * @param stdDevs the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws FluidTwophaseException when the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult chisholmVoidFractionPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Propagation.propagate("chisholm_void_fraction", new String[] {"x", "rho_liquid", "rho_gas", "mu_liquid", "mu_gas"},
            values, stdDevs, correlation, true);
    }

    /**
     * Propagates the uncertainty of the inputs through {@code smith_void_fraction} with independent inputs.
     * The inputs are in the order of the plain method; a phases value is its four properties.
     *
     * @param x the measured input {@code x}
     * @param rhoLiquid the measured input {@code rho_liquid}
     * @param rhoGas the measured input {@code rho_gas}
     * @param muLiquid the measured input {@code mu_liquid}
     * @param muGas the measured input {@code mu_gas}
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws FluidTwophaseException when the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult smithVoidFraction(Measured x, Measured rhoLiquid, Measured rhoGas, Measured muLiquid, Measured muGas) {
        return Propagation.propagate("smith_void_fraction", new String[] {"x", "rho_liquid", "rho_gas", "mu_liquid", "mu_gas"},
            new Measured[] {x, rhoLiquid, rhoGas, muLiquid, muGas}, true);
    }

    /**
     * Propagates the uncertainty of the inputs through {@code smith_void_fraction}.
     *
     * @param values the nominal inputs in the order of the plain method
     * @param stdDevs the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws FluidTwophaseException when the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult smithVoidFractionPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Propagation.propagate("smith_void_fraction", new String[] {"x", "rho_liquid", "rho_gas", "mu_liquid", "mu_gas"},
            values, stdDevs, correlation, true);
    }

    /**
     * Propagates the uncertainty of the inputs through {@code armand_void_fraction} with independent inputs.
     * The inputs are in the order of the plain method; a phases value is its four properties.
     *
     * @param x the measured input {@code x}
     * @param rhoLiquid the measured input {@code rho_liquid}
     * @param rhoGas the measured input {@code rho_gas}
     * @param muLiquid the measured input {@code mu_liquid}
     * @param muGas the measured input {@code mu_gas}
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws FluidTwophaseException when the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult armandVoidFraction(Measured x, Measured rhoLiquid, Measured rhoGas, Measured muLiquid, Measured muGas) {
        return Propagation.propagate("armand_void_fraction", new String[] {"x", "rho_liquid", "rho_gas", "mu_liquid", "mu_gas"},
            new Measured[] {x, rhoLiquid, rhoGas, muLiquid, muGas}, true);
    }

    /**
     * Propagates the uncertainty of the inputs through {@code armand_void_fraction}.
     *
     * @param values the nominal inputs in the order of the plain method
     * @param stdDevs the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws FluidTwophaseException when the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult armandVoidFractionPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Propagation.propagate("armand_void_fraction", new String[] {"x", "rho_liquid", "rho_gas", "mu_liquid", "mu_gas"},
            values, stdDevs, correlation, true);
    }

    /**
     * Propagates the uncertainty of the inputs through {@code lockhart_martinelli_void_fraction} with independent inputs.
     * The inputs are in the order of the plain method; a phases value is its four properties.
     *
     * @param x the measured input {@code x}
     * @param rhoLiquid the measured input {@code rho_liquid}
     * @param rhoGas the measured input {@code rho_gas}
     * @param muLiquid the measured input {@code mu_liquid}
     * @param muGas the measured input {@code mu_gas}
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws FluidTwophaseException when the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult lockhartMartinelliVoidFraction(Measured x, Measured rhoLiquid, Measured rhoGas, Measured muLiquid, Measured muGas) {
        return Propagation.propagate("lockhart_martinelli_void_fraction", new String[] {"x", "rho_liquid", "rho_gas", "mu_liquid", "mu_gas"},
            new Measured[] {x, rhoLiquid, rhoGas, muLiquid, muGas}, true);
    }

    /**
     * Propagates the uncertainty of the inputs through {@code lockhart_martinelli_void_fraction}.
     *
     * @param values the nominal inputs in the order of the plain method
     * @param stdDevs the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws FluidTwophaseException when the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult lockhartMartinelliVoidFractionPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Propagation.propagate("lockhart_martinelli_void_fraction", new String[] {"x", "rho_liquid", "rho_gas", "mu_liquid", "mu_gas"},
            values, stdDevs, correlation, true);
    }

    /**
     * Propagates the uncertainty of the inputs through {@code martinelli_parameter} with independent inputs.
     * The inputs are in the order of the plain method; a phases value is its four properties.
     *
     * @param dpLiquid the measured input {@code dp_liquid}
     * @param dpGas the measured input {@code dp_gas}
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws FluidTwophaseException when the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult martinelliParameter(Measured dpLiquid, Measured dpGas) {
        return Propagation.propagate("martinelli_parameter", new String[] {"dp_liquid", "dp_gas"},
            new Measured[] {dpLiquid, dpGas}, true);
    }

    /**
     * Propagates the uncertainty of the inputs through {@code martinelli_parameter}.
     *
     * @param values the nominal inputs in the order of the plain method
     * @param stdDevs the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws FluidTwophaseException when the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult martinelliParameterPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Propagation.propagate("martinelli_parameter", new String[] {"dp_liquid", "dp_gas"},
            values, stdDevs, correlation, true);
    }

    /**
     * Propagates the uncertainty of the inputs through {@code chisholm_liquid_multiplier} with independent inputs.
     * The inputs are in the order of the plain method; a phases value is its four properties.
     *
     * @param martinelli the measured input {@code martinelli}
     * @param c the measured input {@code c}
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws FluidTwophaseException when the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult chisholmLiquidMultiplier(Measured martinelli, Measured c) {
        return Propagation.propagate("chisholm_liquid_multiplier", new String[] {"martinelli", "c"},
            new Measured[] {martinelli, c}, true);
    }

    /**
     * Propagates the uncertainty of the inputs through {@code chisholm_liquid_multiplier}.
     *
     * @param values the nominal inputs in the order of the plain method
     * @param stdDevs the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws FluidTwophaseException when the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult chisholmLiquidMultiplierPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Propagation.propagate("chisholm_liquid_multiplier", new String[] {"martinelli", "c"},
            values, stdDevs, correlation, true);
    }

    /**
     * Propagates the uncertainty of the inputs through {@code chisholm_gas_multiplier} with independent inputs.
     * The inputs are in the order of the plain method; a phases value is its four properties.
     *
     * @param martinelli the measured input {@code martinelli}
     * @param c the measured input {@code c}
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws FluidTwophaseException when the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult chisholmGasMultiplier(Measured martinelli, Measured c) {
        return Propagation.propagate("chisholm_gas_multiplier", new String[] {"martinelli", "c"},
            new Measured[] {martinelli, c}, true);
    }

    /**
     * Propagates the uncertainty of the inputs through {@code chisholm_gas_multiplier}.
     *
     * @param values the nominal inputs in the order of the plain method
     * @param stdDevs the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws FluidTwophaseException when the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult chisholmGasMultiplierPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Propagation.propagate("chisholm_gas_multiplier", new String[] {"martinelli", "c"},
            values, stdDevs, correlation, true);
    }

    /**
     * Propagates the uncertainty of the inputs through {@code lockhart_martinelli_gradient} with independent inputs.
     * The inputs are in the order of the plain method; a phases value is its four properties.
     *
     * @param dpLiquid the measured input {@code dp_liquid}
     * @param dpGas the measured input {@code dp_gas}
     * @param c the measured input {@code c}
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws FluidTwophaseException when the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult lockhartMartinelliGradient(Measured dpLiquid, Measured dpGas, Measured c) {
        return Propagation.propagate("lockhart_martinelli_gradient", new String[] {"dp_liquid", "dp_gas", "c"},
            new Measured[] {dpLiquid, dpGas, c}, true);
    }

    /**
     * Propagates the uncertainty of the inputs through {@code lockhart_martinelli_gradient}.
     *
     * @param values the nominal inputs in the order of the plain method
     * @param stdDevs the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws FluidTwophaseException when the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult lockhartMartinelliGradientPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Propagation.propagate("lockhart_martinelli_gradient", new String[] {"dp_liquid", "dp_gas", "c"},
            values, stdDevs, correlation, true);
    }

    /**
     * Propagates the uncertainty of the inputs through {@code equilibrium_quality} with independent inputs.
     * The inputs are in the order of the plain method; a phases value is its four properties.
     *
     * @param enthalpy the measured input {@code enthalpy}
     * @param hLiquid the measured input {@code h_liquid}
     * @param hGas the measured input {@code h_gas}
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws FluidTwophaseException when the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult equilibriumQuality(Measured enthalpy, Measured hLiquid, Measured hGas) {
        return Propagation.propagate("equilibrium_quality", new String[] {"enthalpy", "h_liquid", "h_gas"},
            new Measured[] {enthalpy, hLiquid, hGas}, true);
    }

    /**
     * Propagates the uncertainty of the inputs through {@code equilibrium_quality}.
     *
     * @param values the nominal inputs in the order of the plain method
     * @param stdDevs the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws FluidTwophaseException when the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult equilibriumQualityPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Propagation.propagate("equilibrium_quality", new String[] {"enthalpy", "h_liquid", "h_gas"},
            values, stdDevs, correlation, true);
    }

    /**
     * Propagates the uncertainty of the inputs through {@code two_phase_froude_number} with independent inputs.
     * The inputs are in the order of the plain method; a phases value is its four properties.
     *
     * @param massFlux the measured input {@code mass_flux}
     * @param density the measured input {@code density}
     * @param diameter the measured input {@code diameter}
     * @param g the measured input {@code g}
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws FluidTwophaseException when the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult twoPhaseFroudeNumber(Measured massFlux, Measured density, Measured diameter, Measured g) {
        return Propagation.propagate("two_phase_froude_number", new String[] {"mass_flux", "density", "diameter", "g"},
            new Measured[] {massFlux, density, diameter, g}, true);
    }

    /**
     * Propagates the uncertainty of the inputs through {@code two_phase_froude_number}.
     *
     * @param values the nominal inputs in the order of the plain method
     * @param stdDevs the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws FluidTwophaseException when the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult twoPhaseFroudeNumberPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Propagation.propagate("two_phase_froude_number", new String[] {"mass_flux", "density", "diameter", "g"},
            values, stdDevs, correlation, true);
    }

    /**
     * Propagates the uncertainty of the inputs through {@code two_phase_weber_number} with independent inputs.
     * The inputs are in the order of the plain method; a phases value is its four properties.
     *
     * @param massFlux the measured input {@code mass_flux}
     * @param density the measured input {@code density}
     * @param diameter the measured input {@code diameter}
     * @param sigma the measured input {@code sigma}
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws FluidTwophaseException when the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult twoPhaseWeberNumber(Measured massFlux, Measured density, Measured diameter, Measured sigma) {
        return Propagation.propagate("two_phase_weber_number", new String[] {"mass_flux", "density", "diameter", "sigma"},
            new Measured[] {massFlux, density, diameter, sigma}, true);
    }

    /**
     * Propagates the uncertainty of the inputs through {@code two_phase_weber_number}.
     *
     * @param values the nominal inputs in the order of the plain method
     * @param stdDevs the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws FluidTwophaseException when the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult twoPhaseWeberNumberPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Propagation.propagate("two_phase_weber_number", new String[] {"mass_flux", "density", "diameter", "sigma"},
            values, stdDevs, correlation, true);
    }

    /**
     * Propagates the uncertainty of the inputs through {@code friction_gradient} with independent inputs.
     * The inputs are in the order of the plain method; a phases value is its four properties.
     *
     * @param darcyF the measured input {@code darcy_f}
     * @param massFlux the measured input {@code mass_flux}
     * @param diameter the measured input {@code diameter}
     * @param density the measured input {@code density}
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws FluidTwophaseException when the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult frictionGradient(Measured darcyF, Measured massFlux, Measured diameter, Measured density) {
        return Propagation.propagate("friction_gradient", new String[] {"darcy_f", "mass_flux", "diameter", "density"},
            new Measured[] {darcyF, massFlux, diameter, density}, true);
    }

    /**
     * Propagates the uncertainty of the inputs through {@code friction_gradient}.
     *
     * @param values the nominal inputs in the order of the plain method
     * @param stdDevs the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws FluidTwophaseException when the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult frictionGradientPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Propagation.propagate("friction_gradient", new String[] {"darcy_f", "mass_flux", "diameter", "density"},
            values, stdDevs, correlation, true);
    }

    /**
     * Propagates the uncertainty of the inputs through {@code muller_steinhagen_heck_gradient} with independent inputs.
     * The inputs are in the order of the plain method; a phases value is its four properties.
     *
     * @param x the measured input {@code x}
     * @param dpLiquidOnly the measured input {@code dp_liquid_only}
     * @param dpGasOnly the measured input {@code dp_gas_only}
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws FluidTwophaseException when the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult mullerSteinhagenHeckGradient(Measured x, Measured dpLiquidOnly, Measured dpGasOnly) {
        return Propagation.propagate("muller_steinhagen_heck_gradient", new String[] {"x", "dp_liquid_only", "dp_gas_only"},
            new Measured[] {x, dpLiquidOnly, dpGasOnly}, true);
    }

    /**
     * Propagates the uncertainty of the inputs through {@code muller_steinhagen_heck_gradient}.
     *
     * @param values the nominal inputs in the order of the plain method
     * @param stdDevs the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws FluidTwophaseException when the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult mullerSteinhagenHeckGradientPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Propagation.propagate("muller_steinhagen_heck_gradient", new String[] {"x", "dp_liquid_only", "dp_gas_only"},
            values, stdDevs, correlation, true);
    }

    /**
     * Propagates the uncertainty of the inputs through {@code superficial_gas_velocity} with independent inputs.
     * The inputs are in the order of the plain method; a phases value is its four properties.
     *
     * @param x the measured input {@code x}
     * @param rhoLiquid the measured input {@code rho_liquid}
     * @param rhoGas the measured input {@code rho_gas}
     * @param muLiquid the measured input {@code mu_liquid}
     * @param muGas the measured input {@code mu_gas}
     * @param massFlux the measured input {@code mass_flux}
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws FluidTwophaseException when the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult superficialGasVelocity(Measured x, Measured rhoLiquid, Measured rhoGas, Measured muLiquid, Measured muGas, Measured massFlux) {
        return Propagation.propagate("superficial_gas_velocity", new String[] {"x", "rho_liquid", "rho_gas", "mu_liquid", "mu_gas", "mass_flux"},
            new Measured[] {x, rhoLiquid, rhoGas, muLiquid, muGas, massFlux}, true);
    }

    /**
     * Propagates the uncertainty of the inputs through {@code superficial_gas_velocity}.
     *
     * @param values the nominal inputs in the order of the plain method
     * @param stdDevs the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws FluidTwophaseException when the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult superficialGasVelocityPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Propagation.propagate("superficial_gas_velocity", new String[] {"x", "rho_liquid", "rho_gas", "mu_liquid", "mu_gas", "mass_flux"},
            values, stdDevs, correlation, true);
    }

    /**
     * Propagates the uncertainty of the inputs through {@code superficial_liquid_velocity} with independent inputs.
     * The inputs are in the order of the plain method; a phases value is its four properties.
     *
     * @param x the measured input {@code x}
     * @param rhoLiquid the measured input {@code rho_liquid}
     * @param rhoGas the measured input {@code rho_gas}
     * @param muLiquid the measured input {@code mu_liquid}
     * @param muGas the measured input {@code mu_gas}
     * @param massFlux the measured input {@code mass_flux}
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws FluidTwophaseException when the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult superficialLiquidVelocity(Measured x, Measured rhoLiquid, Measured rhoGas, Measured muLiquid, Measured muGas, Measured massFlux) {
        return Propagation.propagate("superficial_liquid_velocity", new String[] {"x", "rho_liquid", "rho_gas", "mu_liquid", "mu_gas", "mass_flux"},
            new Measured[] {x, rhoLiquid, rhoGas, muLiquid, muGas, massFlux}, true);
    }

    /**
     * Propagates the uncertainty of the inputs through {@code superficial_liquid_velocity}.
     *
     * @param values the nominal inputs in the order of the plain method
     * @param stdDevs the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws FluidTwophaseException when the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult superficialLiquidVelocityPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Propagation.propagate("superficial_liquid_velocity", new String[] {"x", "rho_liquid", "rho_gas", "mu_liquid", "mu_gas", "mass_flux"},
            values, stdDevs, correlation, true);
    }

    /**
     * Propagates the uncertainty of the inputs through {@code slip_quality} with independent inputs.
     * The inputs are in the order of the plain method; a phases value is its four properties.
     *
     * @param alpha the measured input {@code alpha}
     * @param rhoLiquid the measured input {@code rho_liquid}
     * @param rhoGas the measured input {@code rho_gas}
     * @param muLiquid the measured input {@code mu_liquid}
     * @param muGas the measured input {@code mu_gas}
     * @param slip the measured input {@code slip}
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws FluidTwophaseException when the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult slipQuality(Measured alpha, Measured rhoLiquid, Measured rhoGas, Measured muLiquid, Measured muGas, Measured slip) {
        return Propagation.propagate("slip_quality", new String[] {"alpha", "rho_liquid", "rho_gas", "mu_liquid", "mu_gas", "slip"},
            new Measured[] {alpha, rhoLiquid, rhoGas, muLiquid, muGas, slip}, true);
    }

    /**
     * Propagates the uncertainty of the inputs through {@code slip_quality}.
     *
     * @param values the nominal inputs in the order of the plain method
     * @param stdDevs the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws FluidTwophaseException when the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult slipQualityPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Propagation.propagate("slip_quality", new String[] {"alpha", "rho_liquid", "rho_gas", "mu_liquid", "mu_gas", "slip"},
            values, stdDevs, correlation, true);
    }

    /**
     * Propagates the uncertainty of the inputs through {@code slip_ratio} with independent inputs.
     * The inputs are in the order of the plain method; a phases value is its four properties.
     *
     * @param x the measured input {@code x}
     * @param alpha the measured input {@code alpha}
     * @param rhoLiquid the measured input {@code rho_liquid}
     * @param rhoGas the measured input {@code rho_gas}
     * @param muLiquid the measured input {@code mu_liquid}
     * @param muGas the measured input {@code mu_gas}
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws FluidTwophaseException when the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult slipRatio(Measured x, Measured alpha, Measured rhoLiquid, Measured rhoGas, Measured muLiquid, Measured muGas) {
        return Propagation.propagate("slip_ratio", new String[] {"x", "alpha", "rho_liquid", "rho_gas", "mu_liquid", "mu_gas"},
            new Measured[] {x, alpha, rhoLiquid, rhoGas, muLiquid, muGas}, true);
    }

    /**
     * Propagates the uncertainty of the inputs through {@code slip_ratio}.
     *
     * @param values the nominal inputs in the order of the plain method
     * @param stdDevs the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws FluidTwophaseException when the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult slipRatioPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Propagation.propagate("slip_ratio", new String[] {"x", "alpha", "rho_liquid", "rho_gas", "mu_liquid", "mu_gas"},
            values, stdDevs, correlation, true);
    }

    /**
     * Propagates the uncertainty of the inputs through {@code friedel_multiplier} with independent inputs.
     * The inputs are in the order of the plain method; a phases value is its four properties.
     *
     * @param x the measured input {@code x}
     * @param rhoLiquid the measured input {@code rho_liquid}
     * @param rhoGas the measured input {@code rho_gas}
     * @param muLiquid the measured input {@code mu_liquid}
     * @param muGas the measured input {@code mu_gas}
     * @param sigma the measured input {@code sigma}
     * @param massFlux the measured input {@code mass_flux}
     * @param diameter the measured input {@code diameter}
     * @param fLiquidOnly the measured input {@code f_liquid_only}
     * @param fGasOnly the measured input {@code f_gas_only}
     * @param g the measured input {@code g}
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws FluidTwophaseException when the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult friedelMultiplier(Measured x, Measured rhoLiquid, Measured rhoGas, Measured muLiquid, Measured muGas, Measured sigma, Measured massFlux, Measured diameter, Measured fLiquidOnly, Measured fGasOnly, Measured g) {
        return Propagation.propagate("friedel_multiplier", new String[] {"x", "rho_liquid", "rho_gas", "mu_liquid", "mu_gas", "sigma", "mass_flux", "diameter", "f_liquid_only", "f_gas_only", "g"},
            new Measured[] {x, rhoLiquid, rhoGas, muLiquid, muGas, sigma, massFlux, diameter, fLiquidOnly, fGasOnly, g}, true);
    }

    /**
     * Propagates the uncertainty of the inputs through {@code friedel_multiplier}.
     *
     * @param values the nominal inputs in the order of the plain method
     * @param stdDevs the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws FluidTwophaseException when the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult friedelMultiplierPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Propagation.propagate("friedel_multiplier", new String[] {"x", "rho_liquid", "rho_gas", "mu_liquid", "mu_gas", "sigma", "mass_flux", "diameter", "f_liquid_only", "f_gas_only", "g"},
            values, stdDevs, correlation, true);
    }

    /**
     * Propagates the uncertainty of the inputs through {@code void_weighted_density} with independent inputs.
     * The inputs are in the order of the plain method; a phases value is its four properties.
     *
     * @param alpha the measured input {@code alpha}
     * @param rhoLiquid the measured input {@code rho_liquid}
     * @param rhoGas the measured input {@code rho_gas}
     * @param muLiquid the measured input {@code mu_liquid}
     * @param muGas the measured input {@code mu_gas}
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws FluidTwophaseException when the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult voidWeightedDensity(Measured alpha, Measured rhoLiquid, Measured rhoGas, Measured muLiquid, Measured muGas) {
        return Propagation.propagate("void_weighted_density", new String[] {"alpha", "rho_liquid", "rho_gas", "mu_liquid", "mu_gas"},
            new Measured[] {alpha, rhoLiquid, rhoGas, muLiquid, muGas}, true);
    }

    /**
     * Propagates the uncertainty of the inputs through {@code void_weighted_density}.
     *
     * @param values the nominal inputs in the order of the plain method
     * @param stdDevs the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws FluidTwophaseException when the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult voidWeightedDensityPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Propagation.propagate("void_weighted_density", new String[] {"alpha", "rho_liquid", "rho_gas", "mu_liquid", "mu_gas"},
            values, stdDevs, correlation, true);
    }

    /**
     * Propagates the uncertainty of the inputs through {@code momentum_density} with independent inputs.
     * The inputs are in the order of the plain method; a phases value is its four properties.
     *
     * @param x the measured input {@code x}
     * @param alpha the measured input {@code alpha}
     * @param rhoLiquid the measured input {@code rho_liquid}
     * @param rhoGas the measured input {@code rho_gas}
     * @param muLiquid the measured input {@code mu_liquid}
     * @param muGas the measured input {@code mu_gas}
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws FluidTwophaseException when the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult momentumDensity(Measured x, Measured alpha, Measured rhoLiquid, Measured rhoGas, Measured muLiquid, Measured muGas) {
        return Propagation.propagate("momentum_density", new String[] {"x", "alpha", "rho_liquid", "rho_gas", "mu_liquid", "mu_gas"},
            new Measured[] {x, alpha, rhoLiquid, rhoGas, muLiquid, muGas}, true);
    }

    /**
     * Propagates the uncertainty of the inputs through {@code momentum_density}.
     *
     * @param values the nominal inputs in the order of the plain method
     * @param stdDevs the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws FluidTwophaseException when the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult momentumDensityPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Propagation.propagate("momentum_density", new String[] {"x", "alpha", "rho_liquid", "rho_gas", "mu_liquid", "mu_gas"},
            values, stdDevs, correlation, true);
    }

    /**
     * Propagates the uncertainty of the inputs through {@code hydrostatic_gradient} with independent inputs.
     * The inputs are in the order of the plain method; a phases value is its four properties.
     *
     * @param alpha the measured input {@code alpha}
     * @param rhoLiquid the measured input {@code rho_liquid}
     * @param rhoGas the measured input {@code rho_gas}
     * @param muLiquid the measured input {@code mu_liquid}
     * @param muGas the measured input {@code mu_gas}
     * @param g the measured input {@code g}
     * @param sinAngle the measured input {@code sin_angle}
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws FluidTwophaseException when the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult hydrostaticGradient(Measured alpha, Measured rhoLiquid, Measured rhoGas, Measured muLiquid, Measured muGas, Measured g, Measured sinAngle) {
        return Propagation.propagate("hydrostatic_gradient", new String[] {"alpha", "rho_liquid", "rho_gas", "mu_liquid", "mu_gas", "g", "sin_angle"},
            new Measured[] {alpha, rhoLiquid, rhoGas, muLiquid, muGas, g, sinAngle}, true);
    }

    /**
     * Propagates the uncertainty of the inputs through {@code hydrostatic_gradient}.
     *
     * @param values the nominal inputs in the order of the plain method
     * @param stdDevs the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws FluidTwophaseException when the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult hydrostaticGradientPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Propagation.propagate("hydrostatic_gradient", new String[] {"alpha", "rho_liquid", "rho_gas", "mu_liquid", "mu_gas", "g", "sin_angle"},
            values, stdDevs, correlation, true);
    }

    /**
     * Propagates the uncertainty of the inputs through {@code gas_velocity} with independent inputs.
     * The inputs are in the order of the plain method; a phases value is its four properties.
     *
     * @param x the measured input {@code x}
     * @param alpha the measured input {@code alpha}
     * @param rhoLiquid the measured input {@code rho_liquid}
     * @param rhoGas the measured input {@code rho_gas}
     * @param muLiquid the measured input {@code mu_liquid}
     * @param muGas the measured input {@code mu_gas}
     * @param massFlux the measured input {@code mass_flux}
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws FluidTwophaseException when the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult gasVelocity(Measured x, Measured alpha, Measured rhoLiquid, Measured rhoGas, Measured muLiquid, Measured muGas, Measured massFlux) {
        return Propagation.propagate("gas_velocity", new String[] {"x", "alpha", "rho_liquid", "rho_gas", "mu_liquid", "mu_gas", "mass_flux"},
            new Measured[] {x, alpha, rhoLiquid, rhoGas, muLiquid, muGas, massFlux}, true);
    }

    /**
     * Propagates the uncertainty of the inputs through {@code gas_velocity}.
     *
     * @param values the nominal inputs in the order of the plain method
     * @param stdDevs the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws FluidTwophaseException when the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult gasVelocityPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Propagation.propagate("gas_velocity", new String[] {"x", "alpha", "rho_liquid", "rho_gas", "mu_liquid", "mu_gas", "mass_flux"},
            values, stdDevs, correlation, true);
    }

    /**
     * Propagates the uncertainty of the inputs through {@code liquid_velocity} with independent inputs.
     * The inputs are in the order of the plain method; a phases value is its four properties.
     *
     * @param x the measured input {@code x}
     * @param alpha the measured input {@code alpha}
     * @param rhoLiquid the measured input {@code rho_liquid}
     * @param rhoGas the measured input {@code rho_gas}
     * @param muLiquid the measured input {@code mu_liquid}
     * @param muGas the measured input {@code mu_gas}
     * @param massFlux the measured input {@code mass_flux}
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws FluidTwophaseException when the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult liquidVelocity(Measured x, Measured alpha, Measured rhoLiquid, Measured rhoGas, Measured muLiquid, Measured muGas, Measured massFlux) {
        return Propagation.propagate("liquid_velocity", new String[] {"x", "alpha", "rho_liquid", "rho_gas", "mu_liquid", "mu_gas", "mass_flux"},
            new Measured[] {x, alpha, rhoLiquid, rhoGas, muLiquid, muGas, massFlux}, true);
    }

    /**
     * Propagates the uncertainty of the inputs through {@code liquid_velocity}.
     *
     * @param values the nominal inputs in the order of the plain method
     * @param stdDevs the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws FluidTwophaseException when the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult liquidVelocityPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Propagation.propagate("liquid_velocity", new String[] {"x", "alpha", "rho_liquid", "rho_gas", "mu_liquid", "mu_gas", "mass_flux"},
            values, stdDevs, correlation, true);
    }

    /**
     * Propagates the uncertainty of the inputs through {@code drift_flux_void_fraction} with independent inputs.
     * The inputs are in the order of the plain method; a phases value is its four properties.
     *
     * @param x the measured input {@code x}
     * @param rhoLiquid the measured input {@code rho_liquid}
     * @param rhoGas the measured input {@code rho_gas}
     * @param muLiquid the measured input {@code mu_liquid}
     * @param muGas the measured input {@code mu_gas}
     * @param massFlux the measured input {@code mass_flux}
     * @param c0 the measured input {@code c0}
     * @param driftVelocity the measured input {@code drift_velocity}
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws FluidTwophaseException when the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult driftFluxVoidFraction(Measured x, Measured rhoLiquid, Measured rhoGas, Measured muLiquid, Measured muGas, Measured massFlux, Measured c0, Measured driftVelocity) {
        return Propagation.propagate("drift_flux_void_fraction", new String[] {"x", "rho_liquid", "rho_gas", "mu_liquid", "mu_gas", "mass_flux", "c0", "drift_velocity"},
            new Measured[] {x, rhoLiquid, rhoGas, muLiquid, muGas, massFlux, c0, driftVelocity}, true);
    }

    /**
     * Propagates the uncertainty of the inputs through {@code drift_flux_void_fraction}.
     *
     * @param values the nominal inputs in the order of the plain method
     * @param stdDevs the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws FluidTwophaseException when the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult driftFluxVoidFractionPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Propagation.propagate("drift_flux_void_fraction", new String[] {"x", "rho_liquid", "rho_gas", "mu_liquid", "mu_gas", "mass_flux", "c0", "drift_velocity"},
            values, stdDevs, correlation, true);
    }

    /**
     * Propagates the uncertainty of the inputs through {@code rouhani_axelsson_void_fraction} with independent inputs.
     * The inputs are in the order of the plain method; a phases value is its four properties.
     *
     * @param x the measured input {@code x}
     * @param rhoLiquid the measured input {@code rho_liquid}
     * @param rhoGas the measured input {@code rho_gas}
     * @param muLiquid the measured input {@code mu_liquid}
     * @param muGas the measured input {@code mu_gas}
     * @param sigma the measured input {@code sigma}
     * @param massFlux the measured input {@code mass_flux}
     * @param g the measured input {@code g}
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws FluidTwophaseException when the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult rouhaniAxelssonVoidFraction(Measured x, Measured rhoLiquid, Measured rhoGas, Measured muLiquid, Measured muGas, Measured sigma, Measured massFlux, Measured g) {
        return Propagation.propagate("rouhani_axelsson_void_fraction", new String[] {"x", "rho_liquid", "rho_gas", "mu_liquid", "mu_gas", "sigma", "mass_flux", "g"},
            new Measured[] {x, rhoLiquid, rhoGas, muLiquid, muGas, sigma, massFlux, g}, true);
    }

    /**
     * Propagates the uncertainty of the inputs through {@code rouhani_axelsson_void_fraction}.
     *
     * @param values the nominal inputs in the order of the plain method
     * @param stdDevs the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws FluidTwophaseException when the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult rouhaniAxelssonVoidFractionPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Propagation.propagate("rouhani_axelsson_void_fraction", new String[] {"x", "rho_liquid", "rho_gas", "mu_liquid", "mu_gas", "sigma", "mass_flux", "g"},
            values, stdDevs, correlation, true);
    }

    /**
     * Propagates the uncertainty of the inputs through {@code chisholm_b_coefficient} with independent inputs.
     * The inputs are in the order of the plain method; a phases value is its four properties.
     *
     * @param gamma the measured input {@code gamma}
     * @param massFlux the measured input {@code mass_flux}
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws FluidTwophaseException when the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult chisholmBCoefficient(Measured gamma, Measured massFlux) {
        return Propagation.propagate("chisholm_b_coefficient", new String[] {"gamma", "mass_flux"},
            new Measured[] {gamma, massFlux}, true);
    }

    /**
     * Propagates the uncertainty of the inputs through {@code chisholm_b_coefficient}.
     *
     * @param values the nominal inputs in the order of the plain method
     * @param stdDevs the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws FluidTwophaseException when the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult chisholmBCoefficientPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Propagation.propagate("chisholm_b_coefficient", new String[] {"gamma", "mass_flux"},
            values, stdDevs, correlation, true);
    }

    /**
     * Propagates the uncertainty of the inputs through {@code chisholm_b_multiplier} with independent inputs.
     * The inputs are in the order of the plain method; a phases value is its four properties.
     *
     * @param x the measured input {@code x}
     * @param dpLiquidOnly the measured input {@code dp_liquid_only}
     * @param dpGasOnly the measured input {@code dp_gas_only}
     * @param massFlux the measured input {@code mass_flux}
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws FluidTwophaseException when the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult chisholmBMultiplier(Measured x, Measured dpLiquidOnly, Measured dpGasOnly, Measured massFlux) {
        return Propagation.propagate("chisholm_b_multiplier", new String[] {"x", "dp_liquid_only", "dp_gas_only", "mass_flux"},
            new Measured[] {x, dpLiquidOnly, dpGasOnly, massFlux}, true);
    }

    /**
     * Propagates the uncertainty of the inputs through {@code chisholm_b_multiplier}.
     *
     * @param values the nominal inputs in the order of the plain method
     * @param stdDevs the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws FluidTwophaseException when the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult chisholmBMultiplierPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Propagation.propagate("chisholm_b_multiplier", new String[] {"x", "dp_liquid_only", "dp_gas_only", "mass_flux"},
            values, stdDevs, correlation, true);
    }

    /**
     * Propagates the uncertainty of the inputs through {@code chisholm_b_gradient} with independent inputs.
     * The inputs are in the order of the plain method; a phases value is its four properties.
     *
     * @param x the measured input {@code x}
     * @param dpLiquidOnly the measured input {@code dp_liquid_only}
     * @param dpGasOnly the measured input {@code dp_gas_only}
     * @param massFlux the measured input {@code mass_flux}
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws FluidTwophaseException when the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult chisholmBGradient(Measured x, Measured dpLiquidOnly, Measured dpGasOnly, Measured massFlux) {
        return Propagation.propagate("chisholm_b_gradient", new String[] {"x", "dp_liquid_only", "dp_gas_only", "mass_flux"},
            new Measured[] {x, dpLiquidOnly, dpGasOnly, massFlux}, true);
    }

    /**
     * Propagates the uncertainty of the inputs through {@code chisholm_b_gradient}.
     *
     * @param values the nominal inputs in the order of the plain method
     * @param stdDevs the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws FluidTwophaseException when the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult chisholmBGradientPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Propagation.propagate("chisholm_b_gradient", new String[] {"x", "dp_liquid_only", "dp_gas_only", "mass_flux"},
            values, stdDevs, correlation, true);
    }

    /**
     * Propagates the uncertainty of the inputs through {@code drift_flux_quality} with independent inputs.
     * The inputs are in the order of the plain method; a phases value is its four properties.
     *
     * @param alpha the measured input {@code alpha}
     * @param rhoLiquid the measured input {@code rho_liquid}
     * @param rhoGas the measured input {@code rho_gas}
     * @param muLiquid the measured input {@code mu_liquid}
     * @param muGas the measured input {@code mu_gas}
     * @param massFlux the measured input {@code mass_flux}
     * @param c0 the measured input {@code c0}
     * @param driftVelocity the measured input {@code drift_velocity}
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws FluidTwophaseException when the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult driftFluxQuality(Measured alpha, Measured rhoLiquid, Measured rhoGas, Measured muLiquid, Measured muGas, Measured massFlux, Measured c0, Measured driftVelocity) {
        return Propagation.propagate("drift_flux_quality", new String[] {"alpha", "rho_liquid", "rho_gas", "mu_liquid", "mu_gas", "mass_flux", "c0", "drift_velocity"},
            new Measured[] {alpha, rhoLiquid, rhoGas, muLiquid, muGas, massFlux, c0, driftVelocity}, true);
    }

    /**
     * Propagates the uncertainty of the inputs through {@code drift_flux_quality}.
     *
     * @param values the nominal inputs in the order of the plain method
     * @param stdDevs the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws FluidTwophaseException when the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult driftFluxQualityPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Propagation.propagate("drift_flux_quality", new String[] {"alpha", "rho_liquid", "rho_gas", "mu_liquid", "mu_gas", "mass_flux", "c0", "drift_velocity"},
            values, stdDevs, correlation, true);
    }

    /**
     * Propagates the uncertainty of the inputs through {@code total_superficial_velocity} with independent inputs.
     * The inputs are in the order of the plain method; a phases value is its four properties.
     *
     * @param x the measured input {@code x}
     * @param rhoLiquid the measured input {@code rho_liquid}
     * @param rhoGas the measured input {@code rho_gas}
     * @param muLiquid the measured input {@code mu_liquid}
     * @param muGas the measured input {@code mu_gas}
     * @param massFlux the measured input {@code mass_flux}
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws FluidTwophaseException when the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult totalSuperficialVelocity(Measured x, Measured rhoLiquid, Measured rhoGas, Measured muLiquid, Measured muGas, Measured massFlux) {
        return Propagation.propagate("total_superficial_velocity", new String[] {"x", "rho_liquid", "rho_gas", "mu_liquid", "mu_gas", "mass_flux"},
            new Measured[] {x, rhoLiquid, rhoGas, muLiquid, muGas, massFlux}, true);
    }

    /**
     * Propagates the uncertainty of the inputs through {@code total_superficial_velocity}.
     *
     * @param values the nominal inputs in the order of the plain method
     * @param stdDevs the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws FluidTwophaseException when the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult totalSuperficialVelocityPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Propagation.propagate("total_superficial_velocity", new String[] {"x", "rho_liquid", "rho_gas", "mu_liquid", "mu_gas", "mass_flux"},
            values, stdDevs, correlation, true);
    }

    /**
     * Propagates the uncertainty of the inputs through {@code thom_void_fraction} with independent inputs.
     * The inputs are in the order of the plain method; a phases value is its four properties.
     *
     * @param x the measured input {@code x}
     * @param gamma the measured input {@code gamma}
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws FluidTwophaseException when the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult thomVoidFraction(Measured x, Measured gamma) {
        return Propagation.propagate("thom_void_fraction", new String[] {"x", "gamma"},
            new Measured[] {x, gamma}, true);
    }

    /**
     * Propagates the uncertainty of the inputs through {@code thom_void_fraction}.
     *
     * @param values the nominal inputs in the order of the plain method
     * @param stdDevs the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws FluidTwophaseException when the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult thomVoidFractionPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Propagation.propagate("thom_void_fraction", new String[] {"x", "gamma"},
            values, stdDevs, correlation, true);
    }

    /**
     * Propagates the uncertainty of the inputs through {@code thom_boiling_superheat} with independent inputs.
     * The inputs are in the order of the plain method; a phases value is its four properties.
     *
     * @param heatFlux the measured input {@code heat_flux}
     * @param pressure the measured input {@code pressure}
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws FluidTwophaseException when the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult thomBoilingSuperheat(Measured heatFlux, Measured pressure) {
        return Propagation.propagate("thom_boiling_superheat", new String[] {"heat_flux", "pressure"},
            new Measured[] {heatFlux, pressure}, true);
    }

    /**
     * Propagates the uncertainty of the inputs through {@code thom_boiling_superheat}.
     *
     * @param values the nominal inputs in the order of the plain method
     * @param stdDevs the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws FluidTwophaseException when the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult thomBoilingSuperheatPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Propagation.propagate("thom_boiling_superheat", new String[] {"heat_flux", "pressure"},
            values, stdDevs, correlation, true);
    }

    /**
     * Propagates the uncertainty of the inputs through {@code cooper_pool_boiling_htc} with independent inputs.
     * The inputs are in the order of the plain method; a phases value is its four properties.
     *
     * @param pR the measured input {@code p_r}
     * @param roughnessUm the measured input {@code roughness_um}
     * @param molarMass the measured input {@code molar_mass}
     * @param heatFlux the measured input {@code heat_flux}
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws FluidTwophaseException when the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult cooperPoolBoilingHtc(Measured pR, Measured roughnessUm, Measured molarMass, Measured heatFlux) {
        return Propagation.propagate("cooper_pool_boiling_htc", new String[] {"p_r", "roughness_um", "molar_mass", "heat_flux"},
            new Measured[] {pR, roughnessUm, molarMass, heatFlux}, true);
    }

    /**
     * Propagates the uncertainty of the inputs through {@code cooper_pool_boiling_htc}.
     *
     * @param values the nominal inputs in the order of the plain method
     * @param stdDevs the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws FluidTwophaseException when the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult cooperPoolBoilingHtcPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Propagation.propagate("cooper_pool_boiling_htc", new String[] {"p_r", "roughness_um", "molar_mass", "heat_flux"},
            values, stdDevs, correlation, true);
    }

    /**
     * Propagates the uncertainty of the inputs through {@code chen_enhancement_factor} with independent inputs.
     * The inputs are in the order of the plain method; a phases value is its four properties.
     *
     * @param xTt the measured input {@code x_tt}
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws FluidTwophaseException when the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult chenEnhancementFactor(Measured xTt) {
        return Propagation.propagate("chen_enhancement_factor", new String[] {"x_tt"},
            new Measured[] {xTt}, true);
    }

    /**
     * Propagates the uncertainty of the inputs through {@code chen_enhancement_factor}.
     *
     * @param values the nominal inputs in the order of the plain method
     * @param stdDevs the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws FluidTwophaseException when the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult chenEnhancementFactorPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Propagation.propagate("chen_enhancement_factor", new String[] {"x_tt"},
            values, stdDevs, correlation, true);
    }

    /**
     * Propagates the uncertainty of the inputs through {@code chen_suppression_factor} with independent inputs.
     * The inputs are in the order of the plain method; a phases value is its four properties.
     *
     * @param reTp the measured input {@code re_tp}
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws FluidTwophaseException when the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult chenSuppressionFactor(Measured reTp) {
        return Propagation.propagate("chen_suppression_factor", new String[] {"re_tp"},
            new Measured[] {reTp}, true);
    }

    /**
     * Propagates the uncertainty of the inputs through {@code chen_suppression_factor}.
     *
     * @param values the nominal inputs in the order of the plain method
     * @param stdDevs the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws FluidTwophaseException when the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult chenSuppressionFactorPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Propagation.propagate("chen_suppression_factor", new String[] {"re_tp"},
            values, stdDevs, correlation, true);
    }

    /**
     * Propagates the uncertainty of the inputs through {@code nusselt_vertical_condensation_htc} with independent inputs.
     * The inputs are in the order of the plain method; a phases value is its four properties.
     *
     * @param rhoLiquid the measured input {@code rho_liquid}
     * @param rhoGas the measured input {@code rho_gas}
     * @param muLiquid the measured input {@code mu_liquid}
     * @param kLiquid the measured input {@code k_liquid}
     * @param hFg the measured input {@code h_fg}
     * @param g the measured input {@code g}
     * @param length the measured input {@code length}
     * @param deltaT the measured input {@code delta_t}
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws FluidTwophaseException when the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult nusseltVerticalCondensationHtc(Measured rhoLiquid, Measured rhoGas, Measured muLiquid, Measured kLiquid, Measured hFg, Measured g, Measured length, Measured deltaT) {
        return Propagation.propagate("nusselt_vertical_condensation_htc", new String[] {"rho_liquid", "rho_gas", "mu_liquid", "k_liquid", "h_fg", "g", "length", "delta_t"},
            new Measured[] {rhoLiquid, rhoGas, muLiquid, kLiquid, hFg, g, length, deltaT}, true);
    }

    /**
     * Propagates the uncertainty of the inputs through {@code nusselt_vertical_condensation_htc}.
     *
     * @param values the nominal inputs in the order of the plain method
     * @param stdDevs the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws FluidTwophaseException when the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult nusseltVerticalCondensationHtcPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Propagation.propagate("nusselt_vertical_condensation_htc", new String[] {"rho_liquid", "rho_gas", "mu_liquid", "k_liquid", "h_fg", "g", "length", "delta_t"},
            values, stdDevs, correlation, true);
    }

    /**
     * Propagates the uncertainty of the inputs through {@code shah_condensation_htc} with independent inputs.
     * The inputs are in the order of the plain method; a phases value is its four properties.
     *
     * @param hLiquid the measured input {@code h_liquid}
     * @param x the measured input {@code x}
     * @param pR the measured input {@code p_r}
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws FluidTwophaseException when the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult shahCondensationHtc(Measured hLiquid, Measured x, Measured pR) {
        return Propagation.propagate("shah_condensation_htc", new String[] {"h_liquid", "x", "p_r"},
            new Measured[] {hLiquid, x, pR}, true);
    }

    /**
     * Propagates the uncertainty of the inputs through {@code shah_condensation_htc}.
     *
     * @param values the nominal inputs in the order of the plain method
     * @param stdDevs the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws FluidTwophaseException when the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult shahCondensationHtcPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Propagation.propagate("shah_condensation_htc", new String[] {"h_liquid", "x", "p_r"},
            values, stdDevs, correlation, true);
    }

    /**
     * Propagates the uncertainty of the inputs through {@code critical_pressure_ratio_leung} with independent inputs.
     * The inputs are in the order of the plain method; a phases value is its four properties.
     *
     * @param w the measured input {@code w}
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws FluidTwophaseException when the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult criticalPressureRatioLeung(Measured w) {
        return Propagation.propagate("critical_pressure_ratio_leung", new String[] {"w"},
            new Measured[] {w}, true);
    }

    /**
     * Propagates the uncertainty of the inputs through {@code critical_pressure_ratio_leung}.
     *
     * @param values the nominal inputs in the order of the plain method
     * @param stdDevs the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws FluidTwophaseException when the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult criticalPressureRatioLeungPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Propagation.propagate("critical_pressure_ratio_leung", new String[] {"w"},
            values, stdDevs, correlation, true);
    }

    /**
     * Propagates the uncertainty of the inputs through {@code critical_mass_flux_leung} with independent inputs.
     * The inputs are in the order of the plain method; a phases value is its four properties.
     *
     * @param w the measured input {@code w}
     * @param p0 the measured input {@code p0}
     * @param rho0 the measured input {@code rho0}
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws FluidTwophaseException when the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult criticalMassFluxLeung(Measured w, Measured p0, Measured rho0) {
        return Propagation.propagate("critical_mass_flux_leung", new String[] {"w", "p0", "rho0"},
            new Measured[] {w, p0, rho0}, true);
    }

    /**
     * Propagates the uncertainty of the inputs through {@code critical_mass_flux_leung}.
     *
     * @param values the nominal inputs in the order of the plain method
     * @param stdDevs the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws FluidTwophaseException when the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult criticalMassFluxLeungPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Propagation.propagate("critical_mass_flux_leung", new String[] {"w", "p0", "rho0"},
            values, stdDevs, correlation, true);
    }

    /**
     * Propagates the uncertainty of the inputs through {@code critical_slip_ratio_fauske} with independent inputs.
     * The inputs are in the order of the plain method; a phases value is its four properties.
     *
     * @param rhoLiquid the measured input {@code rho_liquid}
     * @param rhoGas the measured input {@code rho_gas}
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws FluidTwophaseException when the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult criticalSlipRatioFauske(Measured rhoLiquid, Measured rhoGas) {
        return Propagation.propagate("critical_slip_ratio_fauske", new String[] {"rho_liquid", "rho_gas"},
            new Measured[] {rhoLiquid, rhoGas}, true);
    }

    /**
     * Propagates the uncertainty of the inputs through {@code critical_slip_ratio_fauske}.
     *
     * @param values the nominal inputs in the order of the plain method
     * @param stdDevs the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws FluidTwophaseException when the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult criticalSlipRatioFauskePropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Propagation.propagate("critical_slip_ratio_fauske", new String[] {"rho_liquid", "rho_gas"},
            values, stdDevs, correlation, true);
    }

    /**
     * Propagates the uncertainty of the inputs through {@code critical_slip_ratio_moody} with independent inputs.
     * The inputs are in the order of the plain method; a phases value is its four properties.
     *
     * @param rhoLiquid the measured input {@code rho_liquid}
     * @param rhoGas the measured input {@code rho_gas}
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws FluidTwophaseException when the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult criticalSlipRatioMoody(Measured rhoLiquid, Measured rhoGas) {
        return Propagation.propagate("critical_slip_ratio_moody", new String[] {"rho_liquid", "rho_gas"},
            new Measured[] {rhoLiquid, rhoGas}, true);
    }

    /**
     * Propagates the uncertainty of the inputs through {@code critical_slip_ratio_moody}.
     *
     * @param values the nominal inputs in the order of the plain method
     * @param stdDevs the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws FluidTwophaseException when the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult criticalSlipRatioMoodyPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Propagation.propagate("critical_slip_ratio_moody", new String[] {"rho_liquid", "rho_gas"},
            values, stdDevs, correlation, true);
    }

    /**
     * Propagates the uncertainty of the inputs through {@code fitting_multiplier_homogeneous} with independent inputs.
     * The inputs are in the order of the plain method; a phases value is its four properties.
     *
     * @param x the measured input {@code x}
     * @param rhoLiquid the measured input {@code rho_liquid}
     * @param rhoGas the measured input {@code rho_gas}
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws FluidTwophaseException when the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult fittingMultiplierHomogeneous(Measured x, Measured rhoLiquid, Measured rhoGas) {
        return Propagation.propagate("fitting_multiplier_homogeneous", new String[] {"x", "rho_liquid", "rho_gas"},
            new Measured[] {x, rhoLiquid, rhoGas}, true);
    }

    /**
     * Propagates the uncertainty of the inputs through {@code fitting_multiplier_homogeneous}.
     *
     * @param values the nominal inputs in the order of the plain method
     * @param stdDevs the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws FluidTwophaseException when the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult fittingMultiplierHomogeneousPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Propagation.propagate("fitting_multiplier_homogeneous", new String[] {"x", "rho_liquid", "rho_gas"},
            values, stdDevs, correlation, true);
    }

    /**
     * Propagates the uncertainty of the inputs through {@code fitting_multiplier_chisholm} with independent inputs.
     * The inputs are in the order of the plain method; a phases value is its four properties.
     *
     * @param x the measured input {@code x}
     * @param rhoLiquid the measured input {@code rho_liquid}
     * @param rhoGas the measured input {@code rho_gas}
     * @param b the measured input {@code b}
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws FluidTwophaseException when the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult fittingMultiplierChisholm(Measured x, Measured rhoLiquid, Measured rhoGas, Measured b) {
        return Propagation.propagate("fitting_multiplier_chisholm", new String[] {"x", "rho_liquid", "rho_gas", "b"},
            new Measured[] {x, rhoLiquid, rhoGas, b}, true);
    }

    /**
     * Propagates the uncertainty of the inputs through {@code fitting_multiplier_chisholm}.
     *
     * @param values the nominal inputs in the order of the plain method
     * @param stdDevs the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws FluidTwophaseException when the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult fittingMultiplierChisholmPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Propagation.propagate("fitting_multiplier_chisholm", new String[] {"x", "rho_liquid", "rho_gas", "b"},
            values, stdDevs, correlation, true);
    }

    /**
     * Propagates the uncertainty of the inputs through {@code gronnerud_multiplier} with independent inputs.
     * The inputs are in the order of the plain method; a phases value is its four properties.
     *
     * @param x the measured input {@code x}
     * @param rhoLiquid the measured input {@code rho_liquid}
     * @param rhoGas the measured input {@code rho_gas}
     * @param muLiquid the measured input {@code mu_liquid}
     * @param muGas the measured input {@code mu_gas}
     * @param massFlux the measured input {@code mass_flux}
     * @param diameter the measured input {@code diameter}
     * @param g the measured input {@code g}
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws FluidTwophaseException when the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult gronnerudMultiplier(Measured x, Measured rhoLiquid, Measured rhoGas, Measured muLiquid, Measured muGas, Measured massFlux, Measured diameter, Measured g) {
        return Propagation.propagate("gronnerud_multiplier", new String[] {"x", "rho_liquid", "rho_gas", "mu_liquid", "mu_gas", "mass_flux", "diameter", "g"},
            new Measured[] {x, rhoLiquid, rhoGas, muLiquid, muGas, massFlux, diameter, g}, true);
    }

    /**
     * Propagates the uncertainty of the inputs through {@code gronnerud_multiplier}.
     *
     * @param values the nominal inputs in the order of the plain method
     * @param stdDevs the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws FluidTwophaseException when the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult gronnerudMultiplierPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Propagation.propagate("gronnerud_multiplier", new String[] {"x", "rho_liquid", "rho_gas", "mu_liquid", "mu_gas", "mass_flux", "diameter", "g"},
            values, stdDevs, correlation, true);
    }

    /**
     * Propagates the uncertainty of the inputs through {@code gronnerud_gradient} with independent inputs.
     * The inputs are in the order of the plain method; a phases value is its four properties.
     *
     * @param x the measured input {@code x}
     * @param rhoLiquid the measured input {@code rho_liquid}
     * @param rhoGas the measured input {@code rho_gas}
     * @param muLiquid the measured input {@code mu_liquid}
     * @param muGas the measured input {@code mu_gas}
     * @param dpLiquidOnly the measured input {@code dp_liquid_only}
     * @param massFlux the measured input {@code mass_flux}
     * @param diameter the measured input {@code diameter}
     * @param g the measured input {@code g}
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws FluidTwophaseException when the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult gronnerudGradient(Measured x, Measured rhoLiquid, Measured rhoGas, Measured muLiquid, Measured muGas, Measured dpLiquidOnly, Measured massFlux, Measured diameter, Measured g) {
        return Propagation.propagate("gronnerud_gradient", new String[] {"x", "rho_liquid", "rho_gas", "mu_liquid", "mu_gas", "dp_liquid_only", "mass_flux", "diameter", "g"},
            new Measured[] {x, rhoLiquid, rhoGas, muLiquid, muGas, dpLiquidOnly, massFlux, diameter, g}, true);
    }

    /**
     * Propagates the uncertainty of the inputs through {@code gronnerud_gradient}.
     *
     * @param values the nominal inputs in the order of the plain method
     * @param stdDevs the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws FluidTwophaseException when the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult gronnerudGradientPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Propagation.propagate("gronnerud_gradient", new String[] {"x", "rho_liquid", "rho_gas", "mu_liquid", "mu_gas", "dp_liquid_only", "mass_flux", "diameter", "g"},
            values, stdDevs, correlation, true);
    }

    /**
     * Propagates the uncertainty of the inputs through {@code acceleration_pressure_change} with independent inputs.
     * The inputs are in the order of the plain method; a phases value is its four properties.
     *
     * @param massFlux the measured input {@code mass_flux}
     * @param xIn the measured input {@code x_in}
     * @param alphaIn the measured input {@code alpha_in}
     * @param rhoLiquidIn the measured input {@code rho_liquid_in}
     * @param rhoGasIn the measured input {@code rho_gas_in}
     * @param muLiquidIn the measured input {@code mu_liquid_in}
     * @param muGasIn the measured input {@code mu_gas_in}
     * @param xOut the measured input {@code x_out}
     * @param alphaOut the measured input {@code alpha_out}
     * @param rhoLiquidOut the measured input {@code rho_liquid_out}
     * @param rhoGasOut the measured input {@code rho_gas_out}
     * @param muLiquidOut the measured input {@code mu_liquid_out}
     * @param muGasOut the measured input {@code mu_gas_out}
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws FluidTwophaseException when the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult accelerationPressureChange(Measured massFlux, Measured xIn, Measured alphaIn, Measured rhoLiquidIn, Measured rhoGasIn, Measured muLiquidIn, Measured muGasIn, Measured xOut, Measured alphaOut, Measured rhoLiquidOut, Measured rhoGasOut, Measured muLiquidOut, Measured muGasOut) {
        return Propagation.propagate("acceleration_pressure_change", new String[] {"mass_flux", "x_in", "alpha_in", "rho_liquid_in", "rho_gas_in", "mu_liquid_in", "mu_gas_in", "x_out", "alpha_out", "rho_liquid_out", "rho_gas_out", "mu_liquid_out", "mu_gas_out"},
            new Measured[] {massFlux, xIn, alphaIn, rhoLiquidIn, rhoGasIn, muLiquidIn, muGasIn, xOut, alphaOut, rhoLiquidOut, rhoGasOut, muLiquidOut, muGasOut}, true);
    }

    /**
     * Propagates the uncertainty of the inputs through {@code acceleration_pressure_change}.
     *
     * @param values the nominal inputs in the order of the plain method
     * @param stdDevs the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws FluidTwophaseException when the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult accelerationPressureChangePropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Propagation.propagate("acceleration_pressure_change", new String[] {"mass_flux", "x_in", "alpha_in", "rho_liquid_in", "rho_gas_in", "mu_liquid_in", "mu_gas_in", "x_out", "alpha_out", "rho_liquid_out", "rho_gas_out", "mu_liquid_out", "mu_gas_out"},
            values, stdDevs, correlation, true);
    }

    /**
     * Propagates the uncertainty of the inputs through {@code homogeneous_acceleration_pressure_change} with independent inputs.
     * The inputs are in the order of the plain method; a phases value is its four properties.
     *
     * @param massFlux the measured input {@code mass_flux}
     * @param xIn the measured input {@code x_in}
     * @param rhoLiquidIn the measured input {@code rho_liquid_in}
     * @param rhoGasIn the measured input {@code rho_gas_in}
     * @param muLiquidIn the measured input {@code mu_liquid_in}
     * @param muGasIn the measured input {@code mu_gas_in}
     * @param xOut the measured input {@code x_out}
     * @param rhoLiquidOut the measured input {@code rho_liquid_out}
     * @param rhoGasOut the measured input {@code rho_gas_out}
     * @param muLiquidOut the measured input {@code mu_liquid_out}
     * @param muGasOut the measured input {@code mu_gas_out}
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws FluidTwophaseException when the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult homogeneousAccelerationPressureChange(Measured massFlux, Measured xIn, Measured rhoLiquidIn, Measured rhoGasIn, Measured muLiquidIn, Measured muGasIn, Measured xOut, Measured rhoLiquidOut, Measured rhoGasOut, Measured muLiquidOut, Measured muGasOut) {
        return Propagation.propagate("homogeneous_acceleration_pressure_change", new String[] {"mass_flux", "x_in", "rho_liquid_in", "rho_gas_in", "mu_liquid_in", "mu_gas_in", "x_out", "rho_liquid_out", "rho_gas_out", "mu_liquid_out", "mu_gas_out"},
            new Measured[] {massFlux, xIn, rhoLiquidIn, rhoGasIn, muLiquidIn, muGasIn, xOut, rhoLiquidOut, rhoGasOut, muLiquidOut, muGasOut}, true);
    }

    /**
     * Propagates the uncertainty of the inputs through {@code homogeneous_acceleration_pressure_change}.
     *
     * @param values the nominal inputs in the order of the plain method
     * @param stdDevs the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws FluidTwophaseException when the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult homogeneousAccelerationPressureChangePropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Propagation.propagate("homogeneous_acceleration_pressure_change", new String[] {"mass_flux", "x_in", "rho_liquid_in", "rho_gas_in", "mu_liquid_in", "mu_gas_in", "x_out", "rho_liquid_out", "rho_gas_out", "mu_liquid_out", "mu_gas_out"},
            values, stdDevs, correlation, true);
    }

    /**
     * Propagates the uncertainty of the inputs through {@code gregory_scott_void_fraction} with independent inputs.
     * The inputs are in the order of the plain method; a phases value is its four properties.
     *
     * @param x the measured input {@code x}
     * @param rhoLiquid the measured input {@code rho_liquid}
     * @param rhoGas the measured input {@code rho_gas}
     * @param muLiquid the measured input {@code mu_liquid}
     * @param muGas the measured input {@code mu_gas}
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws FluidTwophaseException when the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult gregoryScottVoidFraction(Measured x, Measured rhoLiquid, Measured rhoGas, Measured muLiquid, Measured muGas) {
        return Propagation.propagate("gregory_scott_void_fraction", new String[] {"x", "rho_liquid", "rho_gas", "mu_liquid", "mu_gas"},
            new Measured[] {x, rhoLiquid, rhoGas, muLiquid, muGas}, true);
    }

    /**
     * Propagates the uncertainty of the inputs through {@code gregory_scott_void_fraction}.
     *
     * @param values the nominal inputs in the order of the plain method
     * @param stdDevs the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws FluidTwophaseException when the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult gregoryScottVoidFractionPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Propagation.propagate("gregory_scott_void_fraction", new String[] {"x", "rho_liquid", "rho_gas", "mu_liquid", "mu_gas"},
            values, stdDevs, correlation, true);
    }

    /**
     * Propagates the uncertainty of the inputs through {@code nicklin_wilkes_davidson_void_fraction} with independent inputs.
     * The inputs are in the order of the plain method; a phases value is its four properties.
     *
     * @param x the measured input {@code x}
     * @param rhoLiquid the measured input {@code rho_liquid}
     * @param rhoGas the measured input {@code rho_gas}
     * @param muLiquid the measured input {@code mu_liquid}
     * @param muGas the measured input {@code mu_gas}
     * @param massFlux the measured input {@code mass_flux}
     * @param diameter the measured input {@code diameter}
     * @param g the measured input {@code g}
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws FluidTwophaseException when the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult nicklinWilkesDavidsonVoidFraction(Measured x, Measured rhoLiquid, Measured rhoGas, Measured muLiquid, Measured muGas, Measured massFlux, Measured diameter, Measured g) {
        return Propagation.propagate("nicklin_wilkes_davidson_void_fraction", new String[] {"x", "rho_liquid", "rho_gas", "mu_liquid", "mu_gas", "mass_flux", "diameter", "g"},
            new Measured[] {x, rhoLiquid, rhoGas, muLiquid, muGas, massFlux, diameter, g}, true);
    }

    /**
     * Propagates the uncertainty of the inputs through {@code nicklin_wilkes_davidson_void_fraction}.
     *
     * @param values the nominal inputs in the order of the plain method
     * @param stdDevs the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws FluidTwophaseException when the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult nicklinWilkesDavidsonVoidFractionPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Propagation.propagate("nicklin_wilkes_davidson_void_fraction", new String[] {"x", "rho_liquid", "rho_gas", "mu_liquid", "mu_gas", "mass_flux", "diameter", "g"},
            values, stdDevs, correlation, true);
    }

    /**
     * Propagates the uncertainty of the inputs through {@code dix_void_fraction} with independent inputs.
     * The inputs are in the order of the plain method; a phases value is its four properties.
     *
     * @param x the measured input {@code x}
     * @param rhoLiquid the measured input {@code rho_liquid}
     * @param rhoGas the measured input {@code rho_gas}
     * @param muLiquid the measured input {@code mu_liquid}
     * @param muGas the measured input {@code mu_gas}
     * @param sigma the measured input {@code sigma}
     * @param massFlux the measured input {@code mass_flux}
     * @param g the measured input {@code g}
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws FluidTwophaseException when the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult dixVoidFraction(Measured x, Measured rhoLiquid, Measured rhoGas, Measured muLiquid, Measured muGas, Measured sigma, Measured massFlux, Measured g) {
        return Propagation.propagate("dix_void_fraction", new String[] {"x", "rho_liquid", "rho_gas", "mu_liquid", "mu_gas", "sigma", "mass_flux", "g"},
            new Measured[] {x, rhoLiquid, rhoGas, muLiquid, muGas, sigma, massFlux, g}, true);
    }

    /**
     * Propagates the uncertainty of the inputs through {@code dix_void_fraction}.
     *
     * @param values the nominal inputs in the order of the plain method
     * @param stdDevs the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws FluidTwophaseException when the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult dixVoidFractionPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Propagation.propagate("dix_void_fraction", new String[] {"x", "rho_liquid", "rho_gas", "mu_liquid", "mu_gas", "sigma", "mass_flux", "g"},
            values, stdDevs, correlation, true);
    }

    /**
     * Propagates the uncertainty of the inputs through {@code rouhani_axelsson_2_void_fraction} with independent inputs.
     * The inputs are in the order of the plain method; a phases value is its four properties.
     *
     * @param x the measured input {@code x}
     * @param rhoLiquid the measured input {@code rho_liquid}
     * @param rhoGas the measured input {@code rho_gas}
     * @param muLiquid the measured input {@code mu_liquid}
     * @param muGas the measured input {@code mu_gas}
     * @param sigma the measured input {@code sigma}
     * @param massFlux the measured input {@code mass_flux}
     * @param diameter the measured input {@code diameter}
     * @param g the measured input {@code g}
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws FluidTwophaseException when the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult rouhaniAxelsson2VoidFraction(Measured x, Measured rhoLiquid, Measured rhoGas, Measured muLiquid, Measured muGas, Measured sigma, Measured massFlux, Measured diameter, Measured g) {
        return Propagation.propagate("rouhani_axelsson_2_void_fraction", new String[] {"x", "rho_liquid", "rho_gas", "mu_liquid", "mu_gas", "sigma", "mass_flux", "diameter", "g"},
            new Measured[] {x, rhoLiquid, rhoGas, muLiquid, muGas, sigma, massFlux, diameter, g}, true);
    }

    /**
     * Propagates the uncertainty of the inputs through {@code rouhani_axelsson_2_void_fraction}.
     *
     * @param values the nominal inputs in the order of the plain method
     * @param stdDevs the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws FluidTwophaseException when the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult rouhaniAxelsson2VoidFractionPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Propagation.propagate("rouhani_axelsson_2_void_fraction", new String[] {"x", "rho_liquid", "rho_gas", "mu_liquid", "mu_gas", "sigma", "mass_flux", "diameter", "g"},
            values, stdDevs, correlation, true);
    }

    /**
     * Propagates the uncertainty of the inputs through {@code fauske_void_fraction} with independent inputs.
     * The inputs are in the order of the plain method; a phases value is its four properties.
     *
     * @param x the measured input {@code x}
     * @param rhoLiquid the measured input {@code rho_liquid}
     * @param rhoGas the measured input {@code rho_gas}
     * @param muLiquid the measured input {@code mu_liquid}
     * @param muGas the measured input {@code mu_gas}
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws FluidTwophaseException when the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult fauskeVoidFraction(Measured x, Measured rhoLiquid, Measured rhoGas, Measured muLiquid, Measured muGas) {
        return Propagation.propagate("fauske_void_fraction", new String[] {"x", "rho_liquid", "rho_gas", "mu_liquid", "mu_gas"},
            new Measured[] {x, rhoLiquid, rhoGas, muLiquid, muGas}, true);
    }

    /**
     * Propagates the uncertainty of the inputs through {@code fauske_void_fraction}.
     *
     * @param values the nominal inputs in the order of the plain method
     * @param stdDevs the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws FluidTwophaseException when the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult fauskeVoidFractionPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Propagation.propagate("fauske_void_fraction", new String[] {"x", "rho_liquid", "rho_gas", "mu_liquid", "mu_gas"},
            values, stdDevs, correlation, true);
    }

    /**
     * Propagates the uncertainty of the inputs through {@code huq_loth_void_fraction} with independent inputs.
     * The inputs are in the order of the plain method; a phases value is its four properties.
     *
     * @param x the measured input {@code x}
     * @param rhoLiquid the measured input {@code rho_liquid}
     * @param rhoGas the measured input {@code rho_gas}
     * @param muLiquid the measured input {@code mu_liquid}
     * @param muGas the measured input {@code mu_gas}
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws FluidTwophaseException when the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult huqLothVoidFraction(Measured x, Measured rhoLiquid, Measured rhoGas, Measured muLiquid, Measured muGas) {
        return Propagation.propagate("huq_loth_void_fraction", new String[] {"x", "rho_liquid", "rho_gas", "mu_liquid", "mu_gas"},
            new Measured[] {x, rhoLiquid, rhoGas, muLiquid, muGas}, true);
    }

    /**
     * Propagates the uncertainty of the inputs through {@code huq_loth_void_fraction}.
     *
     * @param values the nominal inputs in the order of the plain method
     * @param stdDevs the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws FluidTwophaseException when the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult huqLothVoidFractionPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Propagation.propagate("huq_loth_void_fraction", new String[] {"x", "rho_liquid", "rho_gas", "mu_liquid", "mu_gas"},
            values, stdDevs, correlation, true);
    }

    /**
     * Propagates the uncertainty of the inputs through {@code baroczy_void_fraction} with independent inputs.
     * The inputs are in the order of the plain method; a phases value is its four properties.
     *
     * @param x the measured input {@code x}
     * @param rhoLiquid the measured input {@code rho_liquid}
     * @param rhoGas the measured input {@code rho_gas}
     * @param muLiquid the measured input {@code mu_liquid}
     * @param muGas the measured input {@code mu_gas}
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws FluidTwophaseException when the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult baroczyVoidFraction(Measured x, Measured rhoLiquid, Measured rhoGas, Measured muLiquid, Measured muGas) {
        return Propagation.propagate("baroczy_void_fraction", new String[] {"x", "rho_liquid", "rho_gas", "mu_liquid", "mu_gas"},
            new Measured[] {x, rhoLiquid, rhoGas, muLiquid, muGas}, true);
    }

    /**
     * Propagates the uncertainty of the inputs through {@code baroczy_void_fraction}.
     *
     * @param values the nominal inputs in the order of the plain method
     * @param stdDevs the standard deviation of each input
     * @param correlation the correlation matrix, or null for independent inputs
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws FluidTwophaseException when the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult baroczyVoidFractionPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        return Propagation.propagate("baroczy_void_fraction", new String[] {"x", "rho_liquid", "rho_gas", "mu_liquid", "mu_gas"},
            values, stdDevs, correlation, true);
    }
    // END GENERATED UNCERTAIN OVERLOADS
}
