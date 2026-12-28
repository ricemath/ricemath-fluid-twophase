// DO NOT EDIT. Written by python3 -I tools/gen_swift.py from the C headers.
import CRiceMathFluidTwophase

/// Calls `rm_fluidtwophase_phases_new`.
public func phasesNew(rhoLiquid: Double, rhoGas: Double, muLiquid: Double, muGas: Double) throws -> Phases {
    var out = rm_fluidtwophase_phases()
    var detail = rm_fluidtwophase_error_detail()
    try check(rm_fluidtwophase_phases_new(rhoLiquid, rhoGas, muLiquid, muGas, &out, &detail), detail)
    return Phases(out)
}

/// Calls `rm_fluidtwophase_phases_new_f32`.
public func phasesNew(rhoLiquid: Float, rhoGas: Float, muLiquid: Float, muGas: Float) throws -> PhasesF32 {
    var out = rm_fluidtwophase_phases_f32()
    var detail = rm_fluidtwophase_error_detail()
    try check(rm_fluidtwophase_phases_new_f32(rhoLiquid, rhoGas, muLiquid, muGas, &out, &detail), detail)
    return PhasesF32(out)
}

/// Calls `rm_fluidtwophase_homogeneous_void_fraction`.
public func homogeneousVoidFraction(x: Double, phases: Phases) throws -> Double {
    var out: Double = 0
    var detail = rm_fluidtwophase_error_detail()
    var phasesC = phases.c
    try check(rm_fluidtwophase_homogeneous_void_fraction(x, &phasesC, &out, &detail), detail)
    return out
}

/// Calls `rm_fluidtwophase_homogeneous_void_fraction_f32`.
public func homogeneousVoidFraction(x: Float, phases: PhasesF32) throws -> Float {
    var out: Float = 0
    var detail = rm_fluidtwophase_error_detail()
    var phasesC = phases.c
    try check(rm_fluidtwophase_homogeneous_void_fraction_f32(x, &phasesC, &out, &detail), detail)
    return out
}

/// Calls `rm_fluidtwophase_homogeneous_density`.
public func homogeneousDensity(x: Double, phases: Phases) throws -> Double {
    var out: Double = 0
    var detail = rm_fluidtwophase_error_detail()
    var phasesC = phases.c
    try check(rm_fluidtwophase_homogeneous_density(x, &phasesC, &out, &detail), detail)
    return out
}

/// Calls `rm_fluidtwophase_homogeneous_density_f32`.
public func homogeneousDensity(x: Float, phases: PhasesF32) throws -> Float {
    var out: Float = 0
    var detail = rm_fluidtwophase_error_detail()
    var phasesC = phases.c
    try check(rm_fluidtwophase_homogeneous_density_f32(x, &phasesC, &out, &detail), detail)
    return out
}

/// Calls `rm_fluidtwophase_mcadams_viscosity`.
public func mcadamsViscosity(x: Double, phases: Phases) throws -> Double {
    var out: Double = 0
    var detail = rm_fluidtwophase_error_detail()
    var phasesC = phases.c
    try check(rm_fluidtwophase_mcadams_viscosity(x, &phasesC, &out, &detail), detail)
    return out
}

/// Calls `rm_fluidtwophase_mcadams_viscosity_f32`.
public func mcadamsViscosity(x: Float, phases: PhasesF32) throws -> Float {
    var out: Float = 0
    var detail = rm_fluidtwophase_error_detail()
    var phasesC = phases.c
    try check(rm_fluidtwophase_mcadams_viscosity_f32(x, &phasesC, &out, &detail), detail)
    return out
}

/// Calls `rm_fluidtwophase_lockhart_martinelli_xtt`.
public func lockhartMartinelliXtt(x: Double, phases: Phases) throws -> Double {
    var out: Double = 0
    var detail = rm_fluidtwophase_error_detail()
    var phasesC = phases.c
    try check(rm_fluidtwophase_lockhart_martinelli_xtt(x, &phasesC, &out, &detail), detail)
    return out
}

/// Calls `rm_fluidtwophase_lockhart_martinelli_xtt_f32`.
public func lockhartMartinelliXtt(x: Float, phases: PhasesF32) throws -> Float {
    var out: Float = 0
    var detail = rm_fluidtwophase_error_detail()
    var phasesC = phases.c
    try check(rm_fluidtwophase_lockhart_martinelli_xtt_f32(x, &phasesC, &out, &detail), detail)
    return out
}

/// Calls `rm_fluidtwophase_slip_void_fraction`.
public func slipVoidFraction(x: Double, phases: Phases, slip: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_fluidtwophase_error_detail()
    var phasesC = phases.c
    try check(rm_fluidtwophase_slip_void_fraction(x, &phasesC, slip, &out, &detail), detail)
    return out
}

/// Calls `rm_fluidtwophase_slip_void_fraction_f32`.
public func slipVoidFraction(x: Float, phases: PhasesF32, slip: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_fluidtwophase_error_detail()
    var phasesC = phases.c
    try check(rm_fluidtwophase_slip_void_fraction_f32(x, &phasesC, slip, &out, &detail), detail)
    return out
}

/// Calls `rm_fluidtwophase_zivi_void_fraction`.
public func ziviVoidFraction(x: Double, phases: Phases) throws -> Double {
    var out: Double = 0
    var detail = rm_fluidtwophase_error_detail()
    var phasesC = phases.c
    try check(rm_fluidtwophase_zivi_void_fraction(x, &phasesC, &out, &detail), detail)
    return out
}

/// Calls `rm_fluidtwophase_zivi_void_fraction_f32`.
public func ziviVoidFraction(x: Float, phases: PhasesF32) throws -> Float {
    var out: Float = 0
    var detail = rm_fluidtwophase_error_detail()
    var phasesC = phases.c
    try check(rm_fluidtwophase_zivi_void_fraction_f32(x, &phasesC, &out, &detail), detail)
    return out
}

/// Calls `rm_fluidtwophase_chisholm_void_fraction`.
public func chisholmVoidFraction(x: Double, phases: Phases) throws -> Double {
    var out: Double = 0
    var detail = rm_fluidtwophase_error_detail()
    var phasesC = phases.c
    try check(rm_fluidtwophase_chisholm_void_fraction(x, &phasesC, &out, &detail), detail)
    return out
}

/// Calls `rm_fluidtwophase_chisholm_void_fraction_f32`.
public func chisholmVoidFraction(x: Float, phases: PhasesF32) throws -> Float {
    var out: Float = 0
    var detail = rm_fluidtwophase_error_detail()
    var phasesC = phases.c
    try check(rm_fluidtwophase_chisholm_void_fraction_f32(x, &phasesC, &out, &detail), detail)
    return out
}

/// Calls `rm_fluidtwophase_smith_void_fraction`.
public func smithVoidFraction(x: Double, phases: Phases) throws -> Double {
    var out: Double = 0
    var detail = rm_fluidtwophase_error_detail()
    var phasesC = phases.c
    try check(rm_fluidtwophase_smith_void_fraction(x, &phasesC, &out, &detail), detail)
    return out
}

/// Calls `rm_fluidtwophase_smith_void_fraction_f32`.
public func smithVoidFraction(x: Float, phases: PhasesF32) throws -> Float {
    var out: Float = 0
    var detail = rm_fluidtwophase_error_detail()
    var phasesC = phases.c
    try check(rm_fluidtwophase_smith_void_fraction_f32(x, &phasesC, &out, &detail), detail)
    return out
}

/// Calls `rm_fluidtwophase_armand_void_fraction`.
public func armandVoidFraction(x: Double, phases: Phases) throws -> Double {
    var out: Double = 0
    var detail = rm_fluidtwophase_error_detail()
    var phasesC = phases.c
    try check(rm_fluidtwophase_armand_void_fraction(x, &phasesC, &out, &detail), detail)
    return out
}

/// Calls `rm_fluidtwophase_armand_void_fraction_f32`.
public func armandVoidFraction(x: Float, phases: PhasesF32) throws -> Float {
    var out: Float = 0
    var detail = rm_fluidtwophase_error_detail()
    var phasesC = phases.c
    try check(rm_fluidtwophase_armand_void_fraction_f32(x, &phasesC, &out, &detail), detail)
    return out
}

/// Calls `rm_fluidtwophase_lockhart_martinelli_void_fraction`.
public func lockhartMartinelliVoidFraction(x: Double, phases: Phases) throws -> Double {
    var out: Double = 0
    var detail = rm_fluidtwophase_error_detail()
    var phasesC = phases.c
    try check(rm_fluidtwophase_lockhart_martinelli_void_fraction(x, &phasesC, &out, &detail), detail)
    return out
}

/// Calls `rm_fluidtwophase_lockhart_martinelli_void_fraction_f32`.
public func lockhartMartinelliVoidFraction(x: Float, phases: PhasesF32) throws -> Float {
    var out: Float = 0
    var detail = rm_fluidtwophase_error_detail()
    var phasesC = phases.c
    try check(rm_fluidtwophase_lockhart_martinelli_void_fraction_f32(x, &phasesC, &out, &detail), detail)
    return out
}

/// Calls `rm_fluidtwophase_martinelli_parameter`.
public func martinelliParameter(dpLiquid: Double, dpGas: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_fluidtwophase_error_detail()
    try check(rm_fluidtwophase_martinelli_parameter(dpLiquid, dpGas, &out, &detail), detail)
    return out
}

/// Calls `rm_fluidtwophase_martinelli_parameter_f32`.
public func martinelliParameter(dpLiquid: Float, dpGas: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_fluidtwophase_error_detail()
    try check(rm_fluidtwophase_martinelli_parameter_f32(dpLiquid, dpGas, &out, &detail), detail)
    return out
}

/// Calls `rm_fluidtwophase_chisholm_liquid_multiplier`.
public func chisholmLiquidMultiplier(martinelli: Double, c: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_fluidtwophase_error_detail()
    try check(rm_fluidtwophase_chisholm_liquid_multiplier(martinelli, c, &out, &detail), detail)
    return out
}

/// Calls `rm_fluidtwophase_chisholm_liquid_multiplier_f32`.
public func chisholmLiquidMultiplier(martinelli: Float, c: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_fluidtwophase_error_detail()
    try check(rm_fluidtwophase_chisholm_liquid_multiplier_f32(martinelli, c, &out, &detail), detail)
    return out
}

/// Calls `rm_fluidtwophase_chisholm_gas_multiplier`.
public func chisholmGasMultiplier(martinelli: Double, c: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_fluidtwophase_error_detail()
    try check(rm_fluidtwophase_chisholm_gas_multiplier(martinelli, c, &out, &detail), detail)
    return out
}

/// Calls `rm_fluidtwophase_chisholm_gas_multiplier_f32`.
public func chisholmGasMultiplier(martinelli: Float, c: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_fluidtwophase_error_detail()
    try check(rm_fluidtwophase_chisholm_gas_multiplier_f32(martinelli, c, &out, &detail), detail)
    return out
}

/// Calls `rm_fluidtwophase_lockhart_martinelli_gradient`.
public func lockhartMartinelliGradient(dpLiquid: Double, dpGas: Double, c: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_fluidtwophase_error_detail()
    try check(rm_fluidtwophase_lockhart_martinelli_gradient(dpLiquid, dpGas, c, &out, &detail), detail)
    return out
}

/// Calls `rm_fluidtwophase_lockhart_martinelli_gradient_f32`.
public func lockhartMartinelliGradient(dpLiquid: Float, dpGas: Float, c: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_fluidtwophase_error_detail()
    try check(rm_fluidtwophase_lockhart_martinelli_gradient_f32(dpLiquid, dpGas, c, &out, &detail), detail)
    return out
}

/// Calls `rm_fluidtwophase_equilibrium_quality`.
public func equilibriumQuality(enthalpy: Double, hLiquid: Double, hGas: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_fluidtwophase_error_detail()
    try check(rm_fluidtwophase_equilibrium_quality(enthalpy, hLiquid, hGas, &out, &detail), detail)
    return out
}

/// Calls `rm_fluidtwophase_equilibrium_quality_f32`.
public func equilibriumQuality(enthalpy: Float, hLiquid: Float, hGas: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_fluidtwophase_error_detail()
    try check(rm_fluidtwophase_equilibrium_quality_f32(enthalpy, hLiquid, hGas, &out, &detail), detail)
    return out
}

/// Calls `rm_fluidtwophase_two_phase_froude_number`.
public func twoPhaseFroudeNumber(massFlux: Double, density: Double, diameter: Double, g: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_fluidtwophase_error_detail()
    try check(rm_fluidtwophase_two_phase_froude_number(massFlux, density, diameter, g, &out, &detail), detail)
    return out
}

/// Calls `rm_fluidtwophase_two_phase_froude_number_f32`.
public func twoPhaseFroudeNumber(massFlux: Float, density: Float, diameter: Float, g: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_fluidtwophase_error_detail()
    try check(rm_fluidtwophase_two_phase_froude_number_f32(massFlux, density, diameter, g, &out, &detail), detail)
    return out
}

/// Calls `rm_fluidtwophase_two_phase_weber_number`.
public func twoPhaseWeberNumber(massFlux: Double, density: Double, diameter: Double, sigma: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_fluidtwophase_error_detail()
    try check(rm_fluidtwophase_two_phase_weber_number(massFlux, density, diameter, sigma, &out, &detail), detail)
    return out
}

/// Calls `rm_fluidtwophase_two_phase_weber_number_f32`.
public func twoPhaseWeberNumber(massFlux: Float, density: Float, diameter: Float, sigma: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_fluidtwophase_error_detail()
    try check(rm_fluidtwophase_two_phase_weber_number_f32(massFlux, density, diameter, sigma, &out, &detail), detail)
    return out
}

/// Calls `rm_fluidtwophase_friction_gradient`.
public func frictionGradient(darcyF: Double, massFlux: Double, diameter: Double, density: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_fluidtwophase_error_detail()
    try check(rm_fluidtwophase_friction_gradient(darcyF, massFlux, diameter, density, &out, &detail), detail)
    return out
}

/// Calls `rm_fluidtwophase_friction_gradient_f32`.
public func frictionGradient(darcyF: Float, massFlux: Float, diameter: Float, density: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_fluidtwophase_error_detail()
    try check(rm_fluidtwophase_friction_gradient_f32(darcyF, massFlux, diameter, density, &out, &detail), detail)
    return out
}

/// Calls `rm_fluidtwophase_muller_steinhagen_heck_gradient`.
public func mullerSteinhagenHeckGradient(x: Double, dpLiquidOnly: Double, dpGasOnly: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_fluidtwophase_error_detail()
    try check(rm_fluidtwophase_muller_steinhagen_heck_gradient(x, dpLiquidOnly, dpGasOnly, &out, &detail), detail)
    return out
}

/// Calls `rm_fluidtwophase_muller_steinhagen_heck_gradient_f32`.
public func mullerSteinhagenHeckGradient(x: Float, dpLiquidOnly: Float, dpGasOnly: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_fluidtwophase_error_detail()
    try check(rm_fluidtwophase_muller_steinhagen_heck_gradient_f32(x, dpLiquidOnly, dpGasOnly, &out, &detail), detail)
    return out
}

/// Calls `rm_fluidtwophase_superficial_gas_velocity`.
public func superficialGasVelocity(x: Double, phases: Phases, massFlux: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_fluidtwophase_error_detail()
    var phasesC = phases.c
    try check(rm_fluidtwophase_superficial_gas_velocity(x, &phasesC, massFlux, &out, &detail), detail)
    return out
}

/// Calls `rm_fluidtwophase_superficial_gas_velocity_f32`.
public func superficialGasVelocity(x: Float, phases: PhasesF32, massFlux: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_fluidtwophase_error_detail()
    var phasesC = phases.c
    try check(rm_fluidtwophase_superficial_gas_velocity_f32(x, &phasesC, massFlux, &out, &detail), detail)
    return out
}

/// Calls `rm_fluidtwophase_superficial_liquid_velocity`.
public func superficialLiquidVelocity(x: Double, phases: Phases, massFlux: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_fluidtwophase_error_detail()
    var phasesC = phases.c
    try check(rm_fluidtwophase_superficial_liquid_velocity(x, &phasesC, massFlux, &out, &detail), detail)
    return out
}

/// Calls `rm_fluidtwophase_superficial_liquid_velocity_f32`.
public func superficialLiquidVelocity(x: Float, phases: PhasesF32, massFlux: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_fluidtwophase_error_detail()
    var phasesC = phases.c
    try check(rm_fluidtwophase_superficial_liquid_velocity_f32(x, &phasesC, massFlux, &out, &detail), detail)
    return out
}

/// Calls `rm_fluidtwophase_slip_quality`.
public func slipQuality(alpha: Double, phases: Phases, slip: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_fluidtwophase_error_detail()
    var phasesC = phases.c
    try check(rm_fluidtwophase_slip_quality(alpha, &phasesC, slip, &out, &detail), detail)
    return out
}

/// Calls `rm_fluidtwophase_slip_quality_f32`.
public func slipQuality(alpha: Float, phases: PhasesF32, slip: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_fluidtwophase_error_detail()
    var phasesC = phases.c
    try check(rm_fluidtwophase_slip_quality_f32(alpha, &phasesC, slip, &out, &detail), detail)
    return out
}

/// Calls `rm_fluidtwophase_slip_ratio`.
public func slipRatio(x: Double, alpha: Double, phases: Phases) throws -> Double {
    var out: Double = 0
    var detail = rm_fluidtwophase_error_detail()
    var phasesC = phases.c
    try check(rm_fluidtwophase_slip_ratio(x, alpha, &phasesC, &out, &detail), detail)
    return out
}

/// Calls `rm_fluidtwophase_slip_ratio_f32`.
public func slipRatio(x: Float, alpha: Float, phases: PhasesF32) throws -> Float {
    var out: Float = 0
    var detail = rm_fluidtwophase_error_detail()
    var phasesC = phases.c
    try check(rm_fluidtwophase_slip_ratio_f32(x, alpha, &phasesC, &out, &detail), detail)
    return out
}

/// Calls `rm_fluidtwophase_friedel_multiplier`.
public func friedelMultiplier(x: Double, phases: Phases, sigma: Double, massFlux: Double, diameter: Double, fLiquidOnly: Double, fGasOnly: Double, g: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_fluidtwophase_error_detail()
    var phasesC = phases.c
    try check(rm_fluidtwophase_friedel_multiplier(x, &phasesC, sigma, massFlux, diameter, fLiquidOnly, fGasOnly, g, &out, &detail), detail)
    return out
}

/// Calls `rm_fluidtwophase_friedel_multiplier_f32`.
public func friedelMultiplier(x: Float, phases: PhasesF32, sigma: Float, massFlux: Float, diameter: Float, fLiquidOnly: Float, fGasOnly: Float, g: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_fluidtwophase_error_detail()
    var phasesC = phases.c
    try check(rm_fluidtwophase_friedel_multiplier_f32(x, &phasesC, sigma, massFlux, diameter, fLiquidOnly, fGasOnly, g, &out, &detail), detail)
    return out
}

/// Calls `rm_fluidtwophase_void_weighted_density`.
public func voidWeightedDensity(alpha: Double, phases: Phases) throws -> Double {
    var out: Double = 0
    var detail = rm_fluidtwophase_error_detail()
    var phasesC = phases.c
    try check(rm_fluidtwophase_void_weighted_density(alpha, &phasesC, &out, &detail), detail)
    return out
}

/// Calls `rm_fluidtwophase_void_weighted_density_f32`.
public func voidWeightedDensity(alpha: Float, phases: PhasesF32) throws -> Float {
    var out: Float = 0
    var detail = rm_fluidtwophase_error_detail()
    var phasesC = phases.c
    try check(rm_fluidtwophase_void_weighted_density_f32(alpha, &phasesC, &out, &detail), detail)
    return out
}

/// Calls `rm_fluidtwophase_momentum_density`.
public func momentumDensity(x: Double, alpha: Double, phases: Phases) throws -> Double {
    var out: Double = 0
    var detail = rm_fluidtwophase_error_detail()
    var phasesC = phases.c
    try check(rm_fluidtwophase_momentum_density(x, alpha, &phasesC, &out, &detail), detail)
    return out
}

/// Calls `rm_fluidtwophase_momentum_density_f32`.
public func momentumDensity(x: Float, alpha: Float, phases: PhasesF32) throws -> Float {
    var out: Float = 0
    var detail = rm_fluidtwophase_error_detail()
    var phasesC = phases.c
    try check(rm_fluidtwophase_momentum_density_f32(x, alpha, &phasesC, &out, &detail), detail)
    return out
}

/// Calls `rm_fluidtwophase_hydrostatic_gradient`.
public func hydrostaticGradient(alpha: Double, phases: Phases, g: Double, sinAngle: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_fluidtwophase_error_detail()
    var phasesC = phases.c
    try check(rm_fluidtwophase_hydrostatic_gradient(alpha, &phasesC, g, sinAngle, &out, &detail), detail)
    return out
}

/// Calls `rm_fluidtwophase_hydrostatic_gradient_f32`.
public func hydrostaticGradient(alpha: Float, phases: PhasesF32, g: Float, sinAngle: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_fluidtwophase_error_detail()
    var phasesC = phases.c
    try check(rm_fluidtwophase_hydrostatic_gradient_f32(alpha, &phasesC, g, sinAngle, &out, &detail), detail)
    return out
}

/// Calls `rm_fluidtwophase_gas_velocity`.
public func gasVelocity(x: Double, alpha: Double, phases: Phases, massFlux: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_fluidtwophase_error_detail()
    var phasesC = phases.c
    try check(rm_fluidtwophase_gas_velocity(x, alpha, &phasesC, massFlux, &out, &detail), detail)
    return out
}

/// Calls `rm_fluidtwophase_gas_velocity_f32`.
public func gasVelocity(x: Float, alpha: Float, phases: PhasesF32, massFlux: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_fluidtwophase_error_detail()
    var phasesC = phases.c
    try check(rm_fluidtwophase_gas_velocity_f32(x, alpha, &phasesC, massFlux, &out, &detail), detail)
    return out
}

/// Calls `rm_fluidtwophase_liquid_velocity`.
public func liquidVelocity(x: Double, alpha: Double, phases: Phases, massFlux: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_fluidtwophase_error_detail()
    var phasesC = phases.c
    try check(rm_fluidtwophase_liquid_velocity(x, alpha, &phasesC, massFlux, &out, &detail), detail)
    return out
}

/// Calls `rm_fluidtwophase_liquid_velocity_f32`.
public func liquidVelocity(x: Float, alpha: Float, phases: PhasesF32, massFlux: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_fluidtwophase_error_detail()
    var phasesC = phases.c
    try check(rm_fluidtwophase_liquid_velocity_f32(x, alpha, &phasesC, massFlux, &out, &detail), detail)
    return out
}

/// Calls `rm_fluidtwophase_drift_flux_void_fraction`.
public func driftFluxVoidFraction(x: Double, phases: Phases, massFlux: Double, c0: Double, driftVelocity: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_fluidtwophase_error_detail()
    var phasesC = phases.c
    try check(rm_fluidtwophase_drift_flux_void_fraction(x, &phasesC, massFlux, c0, driftVelocity, &out, &detail), detail)
    return out
}

/// Calls `rm_fluidtwophase_drift_flux_void_fraction_f32`.
public func driftFluxVoidFraction(x: Float, phases: PhasesF32, massFlux: Float, c0: Float, driftVelocity: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_fluidtwophase_error_detail()
    var phasesC = phases.c
    try check(rm_fluidtwophase_drift_flux_void_fraction_f32(x, &phasesC, massFlux, c0, driftVelocity, &out, &detail), detail)
    return out
}

/// Calls `rm_fluidtwophase_rouhani_axelsson_void_fraction`.
public func rouhaniAxelssonVoidFraction(x: Double, phases: Phases, sigma: Double, massFlux: Double, g: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_fluidtwophase_error_detail()
    var phasesC = phases.c
    try check(rm_fluidtwophase_rouhani_axelsson_void_fraction(x, &phasesC, sigma, massFlux, g, &out, &detail), detail)
    return out
}

/// Calls `rm_fluidtwophase_rouhani_axelsson_void_fraction_f32`.
public func rouhaniAxelssonVoidFraction(x: Float, phases: PhasesF32, sigma: Float, massFlux: Float, g: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_fluidtwophase_error_detail()
    var phasesC = phases.c
    try check(rm_fluidtwophase_rouhani_axelsson_void_fraction_f32(x, &phasesC, sigma, massFlux, g, &out, &detail), detail)
    return out
}

/// Calls `rm_fluidtwophase_chisholm_b_coefficient`.
public func chisholmBCoefficient(gamma: Double, massFlux: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_fluidtwophase_error_detail()
    try check(rm_fluidtwophase_chisholm_b_coefficient(gamma, massFlux, &out, &detail), detail)
    return out
}

/// Calls `rm_fluidtwophase_chisholm_b_coefficient_f32`.
public func chisholmBCoefficient(gamma: Float, massFlux: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_fluidtwophase_error_detail()
    try check(rm_fluidtwophase_chisholm_b_coefficient_f32(gamma, massFlux, &out, &detail), detail)
    return out
}

/// Calls `rm_fluidtwophase_chisholm_b_multiplier`.
public func chisholmBMultiplier(x: Double, dpLiquidOnly: Double, dpGasOnly: Double, massFlux: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_fluidtwophase_error_detail()
    try check(rm_fluidtwophase_chisholm_b_multiplier(x, dpLiquidOnly, dpGasOnly, massFlux, &out, &detail), detail)
    return out
}

/// Calls `rm_fluidtwophase_chisholm_b_multiplier_f32`.
public func chisholmBMultiplier(x: Float, dpLiquidOnly: Float, dpGasOnly: Float, massFlux: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_fluidtwophase_error_detail()
    try check(rm_fluidtwophase_chisholm_b_multiplier_f32(x, dpLiquidOnly, dpGasOnly, massFlux, &out, &detail), detail)
    return out
}

/// Calls `rm_fluidtwophase_chisholm_b_gradient`.
public func chisholmBGradient(x: Double, dpLiquidOnly: Double, dpGasOnly: Double, massFlux: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_fluidtwophase_error_detail()
    try check(rm_fluidtwophase_chisholm_b_gradient(x, dpLiquidOnly, dpGasOnly, massFlux, &out, &detail), detail)
    return out
}

/// Calls `rm_fluidtwophase_chisholm_b_gradient_f32`.
public func chisholmBGradient(x: Float, dpLiquidOnly: Float, dpGasOnly: Float, massFlux: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_fluidtwophase_error_detail()
    try check(rm_fluidtwophase_chisholm_b_gradient_f32(x, dpLiquidOnly, dpGasOnly, massFlux, &out, &detail), detail)
    return out
}

/// Calls `rm_fluidtwophase_drift_flux_quality`.
public func driftFluxQuality(alpha: Double, phases: Phases, massFlux: Double, c0: Double, driftVelocity: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_fluidtwophase_error_detail()
    var phasesC = phases.c
    try check(rm_fluidtwophase_drift_flux_quality(alpha, &phasesC, massFlux, c0, driftVelocity, &out, &detail), detail)
    return out
}

/// Calls `rm_fluidtwophase_drift_flux_quality_f32`.
public func driftFluxQuality(alpha: Float, phases: PhasesF32, massFlux: Float, c0: Float, driftVelocity: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_fluidtwophase_error_detail()
    var phasesC = phases.c
    try check(rm_fluidtwophase_drift_flux_quality_f32(alpha, &phasesC, massFlux, c0, driftVelocity, &out, &detail), detail)
    return out
}

/// Calls `rm_fluidtwophase_total_superficial_velocity`.
public func totalSuperficialVelocity(x: Double, phases: Phases, massFlux: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_fluidtwophase_error_detail()
    var phasesC = phases.c
    try check(rm_fluidtwophase_total_superficial_velocity(x, &phasesC, massFlux, &out, &detail), detail)
    return out
}

/// Calls `rm_fluidtwophase_total_superficial_velocity_f32`.
public func totalSuperficialVelocity(x: Float, phases: PhasesF32, massFlux: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_fluidtwophase_error_detail()
    var phasesC = phases.c
    try check(rm_fluidtwophase_total_superficial_velocity_f32(x, &phasesC, massFlux, &out, &detail), detail)
    return out
}

/// Calls `rm_fluidtwophase_thom_void_fraction`.
public func thomVoidFraction(x: Double, gamma: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_fluidtwophase_error_detail()
    try check(rm_fluidtwophase_thom_void_fraction(x, gamma, &out, &detail), detail)
    return out
}

/// Calls `rm_fluidtwophase_thom_void_fraction_f32`.
public func thomVoidFraction(x: Float, gamma: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_fluidtwophase_error_detail()
    try check(rm_fluidtwophase_thom_void_fraction_f32(x, gamma, &out, &detail), detail)
    return out
}

/// Calls `rm_fluidtwophase_thom_boiling_superheat`.
public func thomBoilingSuperheat(heatFlux: Double, pressure: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_fluidtwophase_error_detail()
    try check(rm_fluidtwophase_thom_boiling_superheat(heatFlux, pressure, &out, &detail), detail)
    return out
}

/// Calls `rm_fluidtwophase_thom_boiling_superheat_f32`.
public func thomBoilingSuperheat(heatFlux: Float, pressure: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_fluidtwophase_error_detail()
    try check(rm_fluidtwophase_thom_boiling_superheat_f32(heatFlux, pressure, &out, &detail), detail)
    return out
}

/// Calls `rm_fluidtwophase_cooper_pool_boiling_htc`.
public func cooperPoolBoilingHtc(pR: Double, roughnessUm: Double, molarMass: Double, heatFlux: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_fluidtwophase_error_detail()
    try check(rm_fluidtwophase_cooper_pool_boiling_htc(pR, roughnessUm, molarMass, heatFlux, &out, &detail), detail)
    return out
}

/// Calls `rm_fluidtwophase_cooper_pool_boiling_htc_f32`.
public func cooperPoolBoilingHtc(pR: Float, roughnessUm: Float, molarMass: Float, heatFlux: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_fluidtwophase_error_detail()
    try check(rm_fluidtwophase_cooper_pool_boiling_htc_f32(pR, roughnessUm, molarMass, heatFlux, &out, &detail), detail)
    return out
}

/// Calls `rm_fluidtwophase_chen_enhancement_factor`.
public func chenEnhancementFactor(xTt: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_fluidtwophase_error_detail()
    try check(rm_fluidtwophase_chen_enhancement_factor(xTt, &out, &detail), detail)
    return out
}

/// Calls `rm_fluidtwophase_chen_enhancement_factor_f32`.
public func chenEnhancementFactor(xTt: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_fluidtwophase_error_detail()
    try check(rm_fluidtwophase_chen_enhancement_factor_f32(xTt, &out, &detail), detail)
    return out
}

/// Calls `rm_fluidtwophase_chen_suppression_factor`.
public func chenSuppressionFactor(reTp: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_fluidtwophase_error_detail()
    try check(rm_fluidtwophase_chen_suppression_factor(reTp, &out, &detail), detail)
    return out
}

/// Calls `rm_fluidtwophase_chen_suppression_factor_f32`.
public func chenSuppressionFactor(reTp: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_fluidtwophase_error_detail()
    try check(rm_fluidtwophase_chen_suppression_factor_f32(reTp, &out, &detail), detail)
    return out
}

/// Calls `rm_fluidtwophase_nusselt_vertical_condensation_htc`.
public func nusseltVerticalCondensationHtc(rhoLiquid: Double, rhoGas: Double, muLiquid: Double, kLiquid: Double, hFg: Double, g: Double, length: Double, deltaT: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_fluidtwophase_error_detail()
    try check(rm_fluidtwophase_nusselt_vertical_condensation_htc(rhoLiquid, rhoGas, muLiquid, kLiquid, hFg, g, length, deltaT, &out, &detail), detail)
    return out
}

/// Calls `rm_fluidtwophase_nusselt_vertical_condensation_htc_f32`.
public func nusseltVerticalCondensationHtc(rhoLiquid: Float, rhoGas: Float, muLiquid: Float, kLiquid: Float, hFg: Float, g: Float, length: Float, deltaT: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_fluidtwophase_error_detail()
    try check(rm_fluidtwophase_nusselt_vertical_condensation_htc_f32(rhoLiquid, rhoGas, muLiquid, kLiquid, hFg, g, length, deltaT, &out, &detail), detail)
    return out
}

/// Calls `rm_fluidtwophase_shah_condensation_htc`.
public func shahCondensationHtc(hLiquid: Double, x: Double, pR: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_fluidtwophase_error_detail()
    try check(rm_fluidtwophase_shah_condensation_htc(hLiquid, x, pR, &out, &detail), detail)
    return out
}

/// Calls `rm_fluidtwophase_shah_condensation_htc_f32`.
public func shahCondensationHtc(hLiquid: Float, x: Float, pR: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_fluidtwophase_error_detail()
    try check(rm_fluidtwophase_shah_condensation_htc_f32(hLiquid, x, pR, &out, &detail), detail)
    return out
}

/// Calls `rm_fluidtwophase_critical_pressure_ratio_leung`.
public func criticalPressureRatioLeung(w: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_fluidtwophase_error_detail()
    try check(rm_fluidtwophase_critical_pressure_ratio_leung(w, &out, &detail), detail)
    return out
}

/// Calls `rm_fluidtwophase_critical_pressure_ratio_leung_f32`.
public func criticalPressureRatioLeung(w: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_fluidtwophase_error_detail()
    try check(rm_fluidtwophase_critical_pressure_ratio_leung_f32(w, &out, &detail), detail)
    return out
}

/// Calls `rm_fluidtwophase_critical_mass_flux_leung`.
public func criticalMassFluxLeung(w: Double, p0: Double, rho0: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_fluidtwophase_error_detail()
    try check(rm_fluidtwophase_critical_mass_flux_leung(w, p0, rho0, &out, &detail), detail)
    return out
}

/// Calls `rm_fluidtwophase_critical_mass_flux_leung_f32`.
public func criticalMassFluxLeung(w: Float, p0: Float, rho0: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_fluidtwophase_error_detail()
    try check(rm_fluidtwophase_critical_mass_flux_leung_f32(w, p0, rho0, &out, &detail), detail)
    return out
}

/// Calls `rm_fluidtwophase_critical_slip_ratio_fauske`.
public func criticalSlipRatioFauske(rhoLiquid: Double, rhoGas: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_fluidtwophase_error_detail()
    try check(rm_fluidtwophase_critical_slip_ratio_fauske(rhoLiquid, rhoGas, &out, &detail), detail)
    return out
}

/// Calls `rm_fluidtwophase_critical_slip_ratio_fauske_f32`.
public func criticalSlipRatioFauske(rhoLiquid: Float, rhoGas: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_fluidtwophase_error_detail()
    try check(rm_fluidtwophase_critical_slip_ratio_fauske_f32(rhoLiquid, rhoGas, &out, &detail), detail)
    return out
}

/// Calls `rm_fluidtwophase_critical_slip_ratio_moody`.
public func criticalSlipRatioMoody(rhoLiquid: Double, rhoGas: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_fluidtwophase_error_detail()
    try check(rm_fluidtwophase_critical_slip_ratio_moody(rhoLiquid, rhoGas, &out, &detail), detail)
    return out
}

/// Calls `rm_fluidtwophase_critical_slip_ratio_moody_f32`.
public func criticalSlipRatioMoody(rhoLiquid: Float, rhoGas: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_fluidtwophase_error_detail()
    try check(rm_fluidtwophase_critical_slip_ratio_moody_f32(rhoLiquid, rhoGas, &out, &detail), detail)
    return out
}

/// Calls `rm_fluidtwophase_fitting_multiplier_homogeneous`.
public func fittingMultiplierHomogeneous(x: Double, rhoLiquid: Double, rhoGas: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_fluidtwophase_error_detail()
    try check(rm_fluidtwophase_fitting_multiplier_homogeneous(x, rhoLiquid, rhoGas, &out, &detail), detail)
    return out
}

/// Calls `rm_fluidtwophase_fitting_multiplier_homogeneous_f32`.
public func fittingMultiplierHomogeneous(x: Float, rhoLiquid: Float, rhoGas: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_fluidtwophase_error_detail()
    try check(rm_fluidtwophase_fitting_multiplier_homogeneous_f32(x, rhoLiquid, rhoGas, &out, &detail), detail)
    return out
}

/// Calls `rm_fluidtwophase_fitting_multiplier_chisholm`.
public func fittingMultiplierChisholm(x: Double, rhoLiquid: Double, rhoGas: Double, b: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_fluidtwophase_error_detail()
    try check(rm_fluidtwophase_fitting_multiplier_chisholm(x, rhoLiquid, rhoGas, b, &out, &detail), detail)
    return out
}

/// Calls `rm_fluidtwophase_fitting_multiplier_chisholm_f32`.
public func fittingMultiplierChisholm(x: Float, rhoLiquid: Float, rhoGas: Float, b: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_fluidtwophase_error_detail()
    try check(rm_fluidtwophase_fitting_multiplier_chisholm_f32(x, rhoLiquid, rhoGas, b, &out, &detail), detail)
    return out
}

/// Calls `rm_fluidtwophase_gronnerud_multiplier`.
public func gronnerudMultiplier(x: Double, phases: Phases, massFlux: Double, diameter: Double, g: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_fluidtwophase_error_detail()
    var phasesC = phases.c
    try check(rm_fluidtwophase_gronnerud_multiplier(x, &phasesC, massFlux, diameter, g, &out, &detail), detail)
    return out
}

/// Calls `rm_fluidtwophase_gronnerud_multiplier_f32`.
public func gronnerudMultiplier(x: Float, phases: PhasesF32, massFlux: Float, diameter: Float, g: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_fluidtwophase_error_detail()
    var phasesC = phases.c
    try check(rm_fluidtwophase_gronnerud_multiplier_f32(x, &phasesC, massFlux, diameter, g, &out, &detail), detail)
    return out
}

/// Calls `rm_fluidtwophase_gronnerud_gradient`.
public func gronnerudGradient(x: Double, phases: Phases, dpLiquidOnly: Double, massFlux: Double, diameter: Double, g: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_fluidtwophase_error_detail()
    var phasesC = phases.c
    try check(rm_fluidtwophase_gronnerud_gradient(x, &phasesC, dpLiquidOnly, massFlux, diameter, g, &out, &detail), detail)
    return out
}

/// Calls `rm_fluidtwophase_gronnerud_gradient_f32`.
public func gronnerudGradient(x: Float, phases: PhasesF32, dpLiquidOnly: Float, massFlux: Float, diameter: Float, g: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_fluidtwophase_error_detail()
    var phasesC = phases.c
    try check(rm_fluidtwophase_gronnerud_gradient_f32(x, &phasesC, dpLiquidOnly, massFlux, diameter, g, &out, &detail), detail)
    return out
}

/// Calls `rm_fluidtwophase_acceleration_pressure_change`.
public func accelerationPressureChange(massFlux: Double, xIn: Double, alphaIn: Double, phasesIn: Phases, xOut: Double, alphaOut: Double, phasesOut: Phases) throws -> Double {
    var out: Double = 0
    var detail = rm_fluidtwophase_error_detail()
    var phasesInC = phasesIn.c
    var phasesOutC = phasesOut.c
    try check(rm_fluidtwophase_acceleration_pressure_change(massFlux, xIn, alphaIn, &phasesInC, xOut, alphaOut, &phasesOutC, &out, &detail), detail)
    return out
}

/// Calls `rm_fluidtwophase_acceleration_pressure_change_f32`.
public func accelerationPressureChange(massFlux: Float, xIn: Float, alphaIn: Float, phasesIn: PhasesF32, xOut: Float, alphaOut: Float, phasesOut: PhasesF32) throws -> Float {
    var out: Float = 0
    var detail = rm_fluidtwophase_error_detail()
    var phasesInC = phasesIn.c
    var phasesOutC = phasesOut.c
    try check(rm_fluidtwophase_acceleration_pressure_change_f32(massFlux, xIn, alphaIn, &phasesInC, xOut, alphaOut, &phasesOutC, &out, &detail), detail)
    return out
}

/// Calls `rm_fluidtwophase_homogeneous_acceleration_pressure_change`.
public func homogeneousAccelerationPressureChange(massFlux: Double, xIn: Double, phasesIn: Phases, xOut: Double, phasesOut: Phases) throws -> Double {
    var out: Double = 0
    var detail = rm_fluidtwophase_error_detail()
    var phasesInC = phasesIn.c
    var phasesOutC = phasesOut.c
    try check(rm_fluidtwophase_homogeneous_acceleration_pressure_change(massFlux, xIn, &phasesInC, xOut, &phasesOutC, &out, &detail), detail)
    return out
}

/// Calls `rm_fluidtwophase_homogeneous_acceleration_pressure_change_f32`.
public func homogeneousAccelerationPressureChange(massFlux: Float, xIn: Float, phasesIn: PhasesF32, xOut: Float, phasesOut: PhasesF32) throws -> Float {
    var out: Float = 0
    var detail = rm_fluidtwophase_error_detail()
    var phasesInC = phasesIn.c
    var phasesOutC = phasesOut.c
    try check(rm_fluidtwophase_homogeneous_acceleration_pressure_change_f32(massFlux, xIn, &phasesInC, xOut, &phasesOutC, &out, &detail), detail)
    return out
}

/// Calls `rm_fluidtwophase_gregory_scott_void_fraction`.
public func gregoryScottVoidFraction(x: Double, phases: Phases) throws -> Double {
    var out: Double = 0
    var detail = rm_fluidtwophase_error_detail()
    var phasesC = phases.c
    try check(rm_fluidtwophase_gregory_scott_void_fraction(x, &phasesC, &out, &detail), detail)
    return out
}

/// Calls `rm_fluidtwophase_gregory_scott_void_fraction_f32`.
public func gregoryScottVoidFraction(x: Float, phases: PhasesF32) throws -> Float {
    var out: Float = 0
    var detail = rm_fluidtwophase_error_detail()
    var phasesC = phases.c
    try check(rm_fluidtwophase_gregory_scott_void_fraction_f32(x, &phasesC, &out, &detail), detail)
    return out
}

/// Calls `rm_fluidtwophase_nicklin_wilkes_davidson_void_fraction`.
public func nicklinWilkesDavidsonVoidFraction(x: Double, phases: Phases, massFlux: Double, diameter: Double, g: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_fluidtwophase_error_detail()
    var phasesC = phases.c
    try check(rm_fluidtwophase_nicklin_wilkes_davidson_void_fraction(x, &phasesC, massFlux, diameter, g, &out, &detail), detail)
    return out
}

/// Calls `rm_fluidtwophase_nicklin_wilkes_davidson_void_fraction_f32`.
public func nicklinWilkesDavidsonVoidFraction(x: Float, phases: PhasesF32, massFlux: Float, diameter: Float, g: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_fluidtwophase_error_detail()
    var phasesC = phases.c
    try check(rm_fluidtwophase_nicklin_wilkes_davidson_void_fraction_f32(x, &phasesC, massFlux, diameter, g, &out, &detail), detail)
    return out
}

/// Calls `rm_fluidtwophase_dix_void_fraction`.
public func dixVoidFraction(x: Double, phases: Phases, sigma: Double, massFlux: Double, g: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_fluidtwophase_error_detail()
    var phasesC = phases.c
    try check(rm_fluidtwophase_dix_void_fraction(x, &phasesC, sigma, massFlux, g, &out, &detail), detail)
    return out
}

/// Calls `rm_fluidtwophase_dix_void_fraction_f32`.
public func dixVoidFraction(x: Float, phases: PhasesF32, sigma: Float, massFlux: Float, g: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_fluidtwophase_error_detail()
    var phasesC = phases.c
    try check(rm_fluidtwophase_dix_void_fraction_f32(x, &phasesC, sigma, massFlux, g, &out, &detail), detail)
    return out
}

/// Calls `rm_fluidtwophase_rouhani_axelsson_2_void_fraction`.
public func rouhaniAxelsson2VoidFraction(x: Double, phases: Phases, sigma: Double, massFlux: Double, diameter: Double, g: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_fluidtwophase_error_detail()
    var phasesC = phases.c
    try check(rm_fluidtwophase_rouhani_axelsson_2_void_fraction(x, &phasesC, sigma, massFlux, diameter, g, &out, &detail), detail)
    return out
}

/// Calls `rm_fluidtwophase_rouhani_axelsson_2_void_fraction_f32`.
public func rouhaniAxelsson2VoidFraction(x: Float, phases: PhasesF32, sigma: Float, massFlux: Float, diameter: Float, g: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_fluidtwophase_error_detail()
    var phasesC = phases.c
    try check(rm_fluidtwophase_rouhani_axelsson_2_void_fraction_f32(x, &phasesC, sigma, massFlux, diameter, g, &out, &detail), detail)
    return out
}

/// Calls `rm_fluidtwophase_fauske_void_fraction`.
public func fauskeVoidFraction(x: Double, phases: Phases) throws -> Double {
    var out: Double = 0
    var detail = rm_fluidtwophase_error_detail()
    var phasesC = phases.c
    try check(rm_fluidtwophase_fauske_void_fraction(x, &phasesC, &out, &detail), detail)
    return out
}

/// Calls `rm_fluidtwophase_fauske_void_fraction_f32`.
public func fauskeVoidFraction(x: Float, phases: PhasesF32) throws -> Float {
    var out: Float = 0
    var detail = rm_fluidtwophase_error_detail()
    var phasesC = phases.c
    try check(rm_fluidtwophase_fauske_void_fraction_f32(x, &phasesC, &out, &detail), detail)
    return out
}

/// Calls `rm_fluidtwophase_huq_loth_void_fraction`.
public func huqLothVoidFraction(x: Double, phases: Phases) throws -> Double {
    var out: Double = 0
    var detail = rm_fluidtwophase_error_detail()
    var phasesC = phases.c
    try check(rm_fluidtwophase_huq_loth_void_fraction(x, &phasesC, &out, &detail), detail)
    return out
}

/// Calls `rm_fluidtwophase_huq_loth_void_fraction_f32`.
public func huqLothVoidFraction(x: Float, phases: PhasesF32) throws -> Float {
    var out: Float = 0
    var detail = rm_fluidtwophase_error_detail()
    var phasesC = phases.c
    try check(rm_fluidtwophase_huq_loth_void_fraction_f32(x, &phasesC, &out, &detail), detail)
    return out
}

/// Calls `rm_fluidtwophase_baroczy_void_fraction`.
public func baroczyVoidFraction(x: Double, phases: Phases) throws -> Double {
    var out: Double = 0
    var detail = rm_fluidtwophase_error_detail()
    var phasesC = phases.c
    try check(rm_fluidtwophase_baroczy_void_fraction(x, &phasesC, &out, &detail), detail)
    return out
}

/// Calls `rm_fluidtwophase_baroczy_void_fraction_f32`.
public func baroczyVoidFraction(x: Float, phases: PhasesF32) throws -> Float {
    var out: Float = 0
    var detail = rm_fluidtwophase_error_detail()
    var phasesC = phases.c
    try check(rm_fluidtwophase_baroczy_void_fraction_f32(x, &phasesC, &out, &detail), detail)
    return out
}
