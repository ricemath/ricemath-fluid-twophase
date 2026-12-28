// DO NOT EDIT. Written by python3 -I tools/gen_swift.py from the C headers.
import CRiceMathFluidTwophase

/// Calls `rm_fluid_twophase_homogeneous_void_fraction_u`.
public func homogeneousVoidFraction(x: Measured, phases: MeasuredPhases) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_fluidtwophase_error_detail()
    var phasesC = phases.c
    try check(rm_fluid_twophase_homogeneous_void_fraction_u(x.c, &phasesC, &out, &detail), detail)
    return MeasuredResult(out)
}

/// Calls `rm_fluid_twophase_homogeneous_void_fraction_f32_u`.
public func homogeneousVoidFraction(x: MeasuredF32, phases: MeasuredPhasesF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_fluidtwophase_error_detail()
    var phasesC = phases.c
    try check(rm_fluid_twophase_homogeneous_void_fraction_f32_u(x.c, &phasesC, &out, &detail), detail)
    return MeasuredResultF32(out)
}

/// Calls `rm_fluid_twophase_homogeneous_density_u`.
public func homogeneousDensity(x: Measured, phases: MeasuredPhases) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_fluidtwophase_error_detail()
    var phasesC = phases.c
    try check(rm_fluid_twophase_homogeneous_density_u(x.c, &phasesC, &out, &detail), detail)
    return MeasuredResult(out)
}

/// Calls `rm_fluid_twophase_homogeneous_density_f32_u`.
public func homogeneousDensity(x: MeasuredF32, phases: MeasuredPhasesF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_fluidtwophase_error_detail()
    var phasesC = phases.c
    try check(rm_fluid_twophase_homogeneous_density_f32_u(x.c, &phasesC, &out, &detail), detail)
    return MeasuredResultF32(out)
}

/// Calls `rm_fluid_twophase_mcadams_viscosity_u`.
public func mcadamsViscosity(x: Measured, phases: MeasuredPhases) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_fluidtwophase_error_detail()
    var phasesC = phases.c
    try check(rm_fluid_twophase_mcadams_viscosity_u(x.c, &phasesC, &out, &detail), detail)
    return MeasuredResult(out)
}

/// Calls `rm_fluid_twophase_mcadams_viscosity_f32_u`.
public func mcadamsViscosity(x: MeasuredF32, phases: MeasuredPhasesF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_fluidtwophase_error_detail()
    var phasesC = phases.c
    try check(rm_fluid_twophase_mcadams_viscosity_f32_u(x.c, &phasesC, &out, &detail), detail)
    return MeasuredResultF32(out)
}

/// Calls `rm_fluid_twophase_lockhart_martinelli_xtt_u`.
public func lockhartMartinelliXtt(x: Measured, phases: MeasuredPhases) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_fluidtwophase_error_detail()
    var phasesC = phases.c
    try check(rm_fluid_twophase_lockhart_martinelli_xtt_u(x.c, &phasesC, &out, &detail), detail)
    return MeasuredResult(out)
}

/// Calls `rm_fluid_twophase_lockhart_martinelli_xtt_f32_u`.
public func lockhartMartinelliXtt(x: MeasuredF32, phases: MeasuredPhasesF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_fluidtwophase_error_detail()
    var phasesC = phases.c
    try check(rm_fluid_twophase_lockhart_martinelli_xtt_f32_u(x.c, &phasesC, &out, &detail), detail)
    return MeasuredResultF32(out)
}

/// Calls `rm_fluid_twophase_slip_void_fraction_u`.
public func slipVoidFraction(x: Measured, phases: MeasuredPhases, slip: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_fluidtwophase_error_detail()
    var phasesC = phases.c
    try check(rm_fluid_twophase_slip_void_fraction_u(x.c, &phasesC, slip.c, &out, &detail), detail)
    return MeasuredResult(out)
}

/// Calls `rm_fluid_twophase_slip_void_fraction_f32_u`.
public func slipVoidFraction(x: MeasuredF32, phases: MeasuredPhasesF32, slip: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_fluidtwophase_error_detail()
    var phasesC = phases.c
    try check(rm_fluid_twophase_slip_void_fraction_f32_u(x.c, &phasesC, slip.c, &out, &detail), detail)
    return MeasuredResultF32(out)
}

/// Calls `rm_fluid_twophase_zivi_void_fraction_u`.
public func ziviVoidFraction(x: Measured, phases: MeasuredPhases) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_fluidtwophase_error_detail()
    var phasesC = phases.c
    try check(rm_fluid_twophase_zivi_void_fraction_u(x.c, &phasesC, &out, &detail), detail)
    return MeasuredResult(out)
}

/// Calls `rm_fluid_twophase_zivi_void_fraction_f32_u`.
public func ziviVoidFraction(x: MeasuredF32, phases: MeasuredPhasesF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_fluidtwophase_error_detail()
    var phasesC = phases.c
    try check(rm_fluid_twophase_zivi_void_fraction_f32_u(x.c, &phasesC, &out, &detail), detail)
    return MeasuredResultF32(out)
}

/// Calls `rm_fluid_twophase_chisholm_void_fraction_u`.
public func chisholmVoidFraction(x: Measured, phases: MeasuredPhases) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_fluidtwophase_error_detail()
    var phasesC = phases.c
    try check(rm_fluid_twophase_chisholm_void_fraction_u(x.c, &phasesC, &out, &detail), detail)
    return MeasuredResult(out)
}

/// Calls `rm_fluid_twophase_chisholm_void_fraction_f32_u`.
public func chisholmVoidFraction(x: MeasuredF32, phases: MeasuredPhasesF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_fluidtwophase_error_detail()
    var phasesC = phases.c
    try check(rm_fluid_twophase_chisholm_void_fraction_f32_u(x.c, &phasesC, &out, &detail), detail)
    return MeasuredResultF32(out)
}

/// Calls `rm_fluid_twophase_smith_void_fraction_u`.
public func smithVoidFraction(x: Measured, phases: MeasuredPhases) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_fluidtwophase_error_detail()
    var phasesC = phases.c
    try check(rm_fluid_twophase_smith_void_fraction_u(x.c, &phasesC, &out, &detail), detail)
    return MeasuredResult(out)
}

/// Calls `rm_fluid_twophase_smith_void_fraction_f32_u`.
public func smithVoidFraction(x: MeasuredF32, phases: MeasuredPhasesF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_fluidtwophase_error_detail()
    var phasesC = phases.c
    try check(rm_fluid_twophase_smith_void_fraction_f32_u(x.c, &phasesC, &out, &detail), detail)
    return MeasuredResultF32(out)
}

/// Calls `rm_fluid_twophase_armand_void_fraction_u`.
public func armandVoidFraction(x: Measured, phases: MeasuredPhases) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_fluidtwophase_error_detail()
    var phasesC = phases.c
    try check(rm_fluid_twophase_armand_void_fraction_u(x.c, &phasesC, &out, &detail), detail)
    return MeasuredResult(out)
}

/// Calls `rm_fluid_twophase_armand_void_fraction_f32_u`.
public func armandVoidFraction(x: MeasuredF32, phases: MeasuredPhasesF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_fluidtwophase_error_detail()
    var phasesC = phases.c
    try check(rm_fluid_twophase_armand_void_fraction_f32_u(x.c, &phasesC, &out, &detail), detail)
    return MeasuredResultF32(out)
}

/// Calls `rm_fluid_twophase_lockhart_martinelli_void_fraction_u`.
public func lockhartMartinelliVoidFraction(x: Measured, phases: MeasuredPhases) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_fluidtwophase_error_detail()
    var phasesC = phases.c
    try check(rm_fluid_twophase_lockhart_martinelli_void_fraction_u(x.c, &phasesC, &out, &detail), detail)
    return MeasuredResult(out)
}

/// Calls `rm_fluid_twophase_lockhart_martinelli_void_fraction_f32_u`.
public func lockhartMartinelliVoidFraction(x: MeasuredF32, phases: MeasuredPhasesF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_fluidtwophase_error_detail()
    var phasesC = phases.c
    try check(rm_fluid_twophase_lockhart_martinelli_void_fraction_f32_u(x.c, &phasesC, &out, &detail), detail)
    return MeasuredResultF32(out)
}

/// Calls `rm_fluid_twophase_martinelli_parameter_u`.
public func martinelliParameter(dpLiquid: Measured, dpGas: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_fluidtwophase_error_detail()
    try check(rm_fluid_twophase_martinelli_parameter_u(dpLiquid.c, dpGas.c, &out, &detail), detail)
    return MeasuredResult(out)
}

/// Calls `rm_fluid_twophase_martinelli_parameter_f32_u`.
public func martinelliParameter(dpLiquid: MeasuredF32, dpGas: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_fluidtwophase_error_detail()
    try check(rm_fluid_twophase_martinelli_parameter_f32_u(dpLiquid.c, dpGas.c, &out, &detail), detail)
    return MeasuredResultF32(out)
}

/// Calls `rm_fluid_twophase_chisholm_liquid_multiplier_u`.
public func chisholmLiquidMultiplier(martinelli: Measured, c: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_fluidtwophase_error_detail()
    try check(rm_fluid_twophase_chisholm_liquid_multiplier_u(martinelli.c, c.c, &out, &detail), detail)
    return MeasuredResult(out)
}

/// Calls `rm_fluid_twophase_chisholm_liquid_multiplier_f32_u`.
public func chisholmLiquidMultiplier(martinelli: MeasuredF32, c: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_fluidtwophase_error_detail()
    try check(rm_fluid_twophase_chisholm_liquid_multiplier_f32_u(martinelli.c, c.c, &out, &detail), detail)
    return MeasuredResultF32(out)
}

/// Calls `rm_fluid_twophase_chisholm_gas_multiplier_u`.
public func chisholmGasMultiplier(martinelli: Measured, c: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_fluidtwophase_error_detail()
    try check(rm_fluid_twophase_chisholm_gas_multiplier_u(martinelli.c, c.c, &out, &detail), detail)
    return MeasuredResult(out)
}

/// Calls `rm_fluid_twophase_chisholm_gas_multiplier_f32_u`.
public func chisholmGasMultiplier(martinelli: MeasuredF32, c: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_fluidtwophase_error_detail()
    try check(rm_fluid_twophase_chisholm_gas_multiplier_f32_u(martinelli.c, c.c, &out, &detail), detail)
    return MeasuredResultF32(out)
}

/// Calls `rm_fluid_twophase_lockhart_martinelli_gradient_u`.
public func lockhartMartinelliGradient(dpLiquid: Measured, dpGas: Measured, c: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_fluidtwophase_error_detail()
    try check(rm_fluid_twophase_lockhart_martinelli_gradient_u(dpLiquid.c, dpGas.c, c.c, &out, &detail), detail)
    return MeasuredResult(out)
}

/// Calls `rm_fluid_twophase_lockhart_martinelli_gradient_f32_u`.
public func lockhartMartinelliGradient(dpLiquid: MeasuredF32, dpGas: MeasuredF32, c: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_fluidtwophase_error_detail()
    try check(rm_fluid_twophase_lockhart_martinelli_gradient_f32_u(dpLiquid.c, dpGas.c, c.c, &out, &detail), detail)
    return MeasuredResultF32(out)
}

/// Calls `rm_fluid_twophase_equilibrium_quality_u`.
public func equilibriumQuality(enthalpy: Measured, hLiquid: Measured, hGas: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_fluidtwophase_error_detail()
    try check(rm_fluid_twophase_equilibrium_quality_u(enthalpy.c, hLiquid.c, hGas.c, &out, &detail), detail)
    return MeasuredResult(out)
}

/// Calls `rm_fluid_twophase_equilibrium_quality_f32_u`.
public func equilibriumQuality(enthalpy: MeasuredF32, hLiquid: MeasuredF32, hGas: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_fluidtwophase_error_detail()
    try check(rm_fluid_twophase_equilibrium_quality_f32_u(enthalpy.c, hLiquid.c, hGas.c, &out, &detail), detail)
    return MeasuredResultF32(out)
}

/// Calls `rm_fluid_twophase_two_phase_froude_number_u`.
public func twoPhaseFroudeNumber(massFlux: Measured, density: Measured, diameter: Measured, g: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_fluidtwophase_error_detail()
    try check(rm_fluid_twophase_two_phase_froude_number_u(massFlux.c, density.c, diameter.c, g.c, &out, &detail), detail)
    return MeasuredResult(out)
}

/// Calls `rm_fluid_twophase_two_phase_froude_number_f32_u`.
public func twoPhaseFroudeNumber(massFlux: MeasuredF32, density: MeasuredF32, diameter: MeasuredF32, g: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_fluidtwophase_error_detail()
    try check(rm_fluid_twophase_two_phase_froude_number_f32_u(massFlux.c, density.c, diameter.c, g.c, &out, &detail), detail)
    return MeasuredResultF32(out)
}

/// Calls `rm_fluid_twophase_two_phase_weber_number_u`.
public func twoPhaseWeberNumber(massFlux: Measured, density: Measured, diameter: Measured, sigma: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_fluidtwophase_error_detail()
    try check(rm_fluid_twophase_two_phase_weber_number_u(massFlux.c, density.c, diameter.c, sigma.c, &out, &detail), detail)
    return MeasuredResult(out)
}

/// Calls `rm_fluid_twophase_two_phase_weber_number_f32_u`.
public func twoPhaseWeberNumber(massFlux: MeasuredF32, density: MeasuredF32, diameter: MeasuredF32, sigma: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_fluidtwophase_error_detail()
    try check(rm_fluid_twophase_two_phase_weber_number_f32_u(massFlux.c, density.c, diameter.c, sigma.c, &out, &detail), detail)
    return MeasuredResultF32(out)
}

/// Calls `rm_fluid_twophase_friction_gradient_u`.
public func frictionGradient(darcyF: Measured, massFlux: Measured, diameter: Measured, density: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_fluidtwophase_error_detail()
    try check(rm_fluid_twophase_friction_gradient_u(darcyF.c, massFlux.c, diameter.c, density.c, &out, &detail), detail)
    return MeasuredResult(out)
}

/// Calls `rm_fluid_twophase_friction_gradient_f32_u`.
public func frictionGradient(darcyF: MeasuredF32, massFlux: MeasuredF32, diameter: MeasuredF32, density: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_fluidtwophase_error_detail()
    try check(rm_fluid_twophase_friction_gradient_f32_u(darcyF.c, massFlux.c, diameter.c, density.c, &out, &detail), detail)
    return MeasuredResultF32(out)
}

/// Calls `rm_fluid_twophase_muller_steinhagen_heck_gradient_u`.
public func mullerSteinhagenHeckGradient(x: Measured, dpLiquidOnly: Measured, dpGasOnly: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_fluidtwophase_error_detail()
    try check(rm_fluid_twophase_muller_steinhagen_heck_gradient_u(x.c, dpLiquidOnly.c, dpGasOnly.c, &out, &detail), detail)
    return MeasuredResult(out)
}

/// Calls `rm_fluid_twophase_muller_steinhagen_heck_gradient_f32_u`.
public func mullerSteinhagenHeckGradient(x: MeasuredF32, dpLiquidOnly: MeasuredF32, dpGasOnly: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_fluidtwophase_error_detail()
    try check(rm_fluid_twophase_muller_steinhagen_heck_gradient_f32_u(x.c, dpLiquidOnly.c, dpGasOnly.c, &out, &detail), detail)
    return MeasuredResultF32(out)
}

/// Calls `rm_fluid_twophase_superficial_gas_velocity_u`.
public func superficialGasVelocity(x: Measured, phases: MeasuredPhases, massFlux: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_fluidtwophase_error_detail()
    var phasesC = phases.c
    try check(rm_fluid_twophase_superficial_gas_velocity_u(x.c, &phasesC, massFlux.c, &out, &detail), detail)
    return MeasuredResult(out)
}

/// Calls `rm_fluid_twophase_superficial_gas_velocity_f32_u`.
public func superficialGasVelocity(x: MeasuredF32, phases: MeasuredPhasesF32, massFlux: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_fluidtwophase_error_detail()
    var phasesC = phases.c
    try check(rm_fluid_twophase_superficial_gas_velocity_f32_u(x.c, &phasesC, massFlux.c, &out, &detail), detail)
    return MeasuredResultF32(out)
}

/// Calls `rm_fluid_twophase_superficial_liquid_velocity_u`.
public func superficialLiquidVelocity(x: Measured, phases: MeasuredPhases, massFlux: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_fluidtwophase_error_detail()
    var phasesC = phases.c
    try check(rm_fluid_twophase_superficial_liquid_velocity_u(x.c, &phasesC, massFlux.c, &out, &detail), detail)
    return MeasuredResult(out)
}

/// Calls `rm_fluid_twophase_superficial_liquid_velocity_f32_u`.
public func superficialLiquidVelocity(x: MeasuredF32, phases: MeasuredPhasesF32, massFlux: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_fluidtwophase_error_detail()
    var phasesC = phases.c
    try check(rm_fluid_twophase_superficial_liquid_velocity_f32_u(x.c, &phasesC, massFlux.c, &out, &detail), detail)
    return MeasuredResultF32(out)
}

/// Calls `rm_fluid_twophase_slip_quality_u`.
public func slipQuality(alpha: Measured, phases: MeasuredPhases, slip: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_fluidtwophase_error_detail()
    var phasesC = phases.c
    try check(rm_fluid_twophase_slip_quality_u(alpha.c, &phasesC, slip.c, &out, &detail), detail)
    return MeasuredResult(out)
}

/// Calls `rm_fluid_twophase_slip_quality_f32_u`.
public func slipQuality(alpha: MeasuredF32, phases: MeasuredPhasesF32, slip: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_fluidtwophase_error_detail()
    var phasesC = phases.c
    try check(rm_fluid_twophase_slip_quality_f32_u(alpha.c, &phasesC, slip.c, &out, &detail), detail)
    return MeasuredResultF32(out)
}

/// Calls `rm_fluid_twophase_slip_ratio_u`.
public func slipRatio(x: Measured, alpha: Measured, phases: MeasuredPhases) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_fluidtwophase_error_detail()
    var phasesC = phases.c
    try check(rm_fluid_twophase_slip_ratio_u(x.c, alpha.c, &phasesC, &out, &detail), detail)
    return MeasuredResult(out)
}

/// Calls `rm_fluid_twophase_slip_ratio_f32_u`.
public func slipRatio(x: MeasuredF32, alpha: MeasuredF32, phases: MeasuredPhasesF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_fluidtwophase_error_detail()
    var phasesC = phases.c
    try check(rm_fluid_twophase_slip_ratio_f32_u(x.c, alpha.c, &phasesC, &out, &detail), detail)
    return MeasuredResultF32(out)
}

/// Calls `rm_fluid_twophase_friedel_multiplier_u`.
public func friedelMultiplier(x: Measured, phases: MeasuredPhases, sigma: Measured, massFlux: Measured, diameter: Measured, fLiquidOnly: Measured, fGasOnly: Measured, g: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_fluidtwophase_error_detail()
    var phasesC = phases.c
    try check(rm_fluid_twophase_friedel_multiplier_u(x.c, &phasesC, sigma.c, massFlux.c, diameter.c, fLiquidOnly.c, fGasOnly.c, g.c, &out, &detail), detail)
    return MeasuredResult(out)
}

/// Calls `rm_fluid_twophase_friedel_multiplier_f32_u`.
public func friedelMultiplier(x: MeasuredF32, phases: MeasuredPhasesF32, sigma: MeasuredF32, massFlux: MeasuredF32, diameter: MeasuredF32, fLiquidOnly: MeasuredF32, fGasOnly: MeasuredF32, g: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_fluidtwophase_error_detail()
    var phasesC = phases.c
    try check(rm_fluid_twophase_friedel_multiplier_f32_u(x.c, &phasesC, sigma.c, massFlux.c, diameter.c, fLiquidOnly.c, fGasOnly.c, g.c, &out, &detail), detail)
    return MeasuredResultF32(out)
}

/// Calls `rm_fluid_twophase_void_weighted_density_u`.
public func voidWeightedDensity(alpha: Measured, phases: MeasuredPhases) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_fluidtwophase_error_detail()
    var phasesC = phases.c
    try check(rm_fluid_twophase_void_weighted_density_u(alpha.c, &phasesC, &out, &detail), detail)
    return MeasuredResult(out)
}

/// Calls `rm_fluid_twophase_void_weighted_density_f32_u`.
public func voidWeightedDensity(alpha: MeasuredF32, phases: MeasuredPhasesF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_fluidtwophase_error_detail()
    var phasesC = phases.c
    try check(rm_fluid_twophase_void_weighted_density_f32_u(alpha.c, &phasesC, &out, &detail), detail)
    return MeasuredResultF32(out)
}

/// Calls `rm_fluid_twophase_momentum_density_u`.
public func momentumDensity(x: Measured, alpha: Measured, phases: MeasuredPhases) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_fluidtwophase_error_detail()
    var phasesC = phases.c
    try check(rm_fluid_twophase_momentum_density_u(x.c, alpha.c, &phasesC, &out, &detail), detail)
    return MeasuredResult(out)
}

/// Calls `rm_fluid_twophase_momentum_density_f32_u`.
public func momentumDensity(x: MeasuredF32, alpha: MeasuredF32, phases: MeasuredPhasesF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_fluidtwophase_error_detail()
    var phasesC = phases.c
    try check(rm_fluid_twophase_momentum_density_f32_u(x.c, alpha.c, &phasesC, &out, &detail), detail)
    return MeasuredResultF32(out)
}

/// Calls `rm_fluid_twophase_hydrostatic_gradient_u`.
public func hydrostaticGradient(alpha: Measured, phases: MeasuredPhases, g: Measured, sinAngle: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_fluidtwophase_error_detail()
    var phasesC = phases.c
    try check(rm_fluid_twophase_hydrostatic_gradient_u(alpha.c, &phasesC, g.c, sinAngle.c, &out, &detail), detail)
    return MeasuredResult(out)
}

/// Calls `rm_fluid_twophase_hydrostatic_gradient_f32_u`.
public func hydrostaticGradient(alpha: MeasuredF32, phases: MeasuredPhasesF32, g: MeasuredF32, sinAngle: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_fluidtwophase_error_detail()
    var phasesC = phases.c
    try check(rm_fluid_twophase_hydrostatic_gradient_f32_u(alpha.c, &phasesC, g.c, sinAngle.c, &out, &detail), detail)
    return MeasuredResultF32(out)
}

/// Calls `rm_fluid_twophase_gas_velocity_u`.
public func gasVelocity(x: Measured, alpha: Measured, phases: MeasuredPhases, massFlux: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_fluidtwophase_error_detail()
    var phasesC = phases.c
    try check(rm_fluid_twophase_gas_velocity_u(x.c, alpha.c, &phasesC, massFlux.c, &out, &detail), detail)
    return MeasuredResult(out)
}

/// Calls `rm_fluid_twophase_gas_velocity_f32_u`.
public func gasVelocity(x: MeasuredF32, alpha: MeasuredF32, phases: MeasuredPhasesF32, massFlux: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_fluidtwophase_error_detail()
    var phasesC = phases.c
    try check(rm_fluid_twophase_gas_velocity_f32_u(x.c, alpha.c, &phasesC, massFlux.c, &out, &detail), detail)
    return MeasuredResultF32(out)
}

/// Calls `rm_fluid_twophase_liquid_velocity_u`.
public func liquidVelocity(x: Measured, alpha: Measured, phases: MeasuredPhases, massFlux: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_fluidtwophase_error_detail()
    var phasesC = phases.c
    try check(rm_fluid_twophase_liquid_velocity_u(x.c, alpha.c, &phasesC, massFlux.c, &out, &detail), detail)
    return MeasuredResult(out)
}

/// Calls `rm_fluid_twophase_liquid_velocity_f32_u`.
public func liquidVelocity(x: MeasuredF32, alpha: MeasuredF32, phases: MeasuredPhasesF32, massFlux: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_fluidtwophase_error_detail()
    var phasesC = phases.c
    try check(rm_fluid_twophase_liquid_velocity_f32_u(x.c, alpha.c, &phasesC, massFlux.c, &out, &detail), detail)
    return MeasuredResultF32(out)
}

/// Calls `rm_fluid_twophase_drift_flux_void_fraction_u`.
public func driftFluxVoidFraction(x: Measured, phases: MeasuredPhases, massFlux: Measured, c0: Measured, driftVelocity: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_fluidtwophase_error_detail()
    var phasesC = phases.c
    try check(rm_fluid_twophase_drift_flux_void_fraction_u(x.c, &phasesC, massFlux.c, c0.c, driftVelocity.c, &out, &detail), detail)
    return MeasuredResult(out)
}

/// Calls `rm_fluid_twophase_drift_flux_void_fraction_f32_u`.
public func driftFluxVoidFraction(x: MeasuredF32, phases: MeasuredPhasesF32, massFlux: MeasuredF32, c0: MeasuredF32, driftVelocity: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_fluidtwophase_error_detail()
    var phasesC = phases.c
    try check(rm_fluid_twophase_drift_flux_void_fraction_f32_u(x.c, &phasesC, massFlux.c, c0.c, driftVelocity.c, &out, &detail), detail)
    return MeasuredResultF32(out)
}

/// Calls `rm_fluid_twophase_rouhani_axelsson_void_fraction_u`.
public func rouhaniAxelssonVoidFraction(x: Measured, phases: MeasuredPhases, sigma: Measured, massFlux: Measured, g: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_fluidtwophase_error_detail()
    var phasesC = phases.c
    try check(rm_fluid_twophase_rouhani_axelsson_void_fraction_u(x.c, &phasesC, sigma.c, massFlux.c, g.c, &out, &detail), detail)
    return MeasuredResult(out)
}

/// Calls `rm_fluid_twophase_rouhani_axelsson_void_fraction_f32_u`.
public func rouhaniAxelssonVoidFraction(x: MeasuredF32, phases: MeasuredPhasesF32, sigma: MeasuredF32, massFlux: MeasuredF32, g: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_fluidtwophase_error_detail()
    var phasesC = phases.c
    try check(rm_fluid_twophase_rouhani_axelsson_void_fraction_f32_u(x.c, &phasesC, sigma.c, massFlux.c, g.c, &out, &detail), detail)
    return MeasuredResultF32(out)
}

/// Calls `rm_fluid_twophase_chisholm_b_coefficient_u`.
public func chisholmBCoefficient(gamma: Measured, massFlux: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_fluidtwophase_error_detail()
    try check(rm_fluid_twophase_chisholm_b_coefficient_u(gamma.c, massFlux.c, &out, &detail), detail)
    return MeasuredResult(out)
}

/// Calls `rm_fluid_twophase_chisholm_b_coefficient_f32_u`.
public func chisholmBCoefficient(gamma: MeasuredF32, massFlux: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_fluidtwophase_error_detail()
    try check(rm_fluid_twophase_chisholm_b_coefficient_f32_u(gamma.c, massFlux.c, &out, &detail), detail)
    return MeasuredResultF32(out)
}

/// Calls `rm_fluid_twophase_chisholm_b_multiplier_u`.
public func chisholmBMultiplier(x: Measured, dpLiquidOnly: Measured, dpGasOnly: Measured, massFlux: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_fluidtwophase_error_detail()
    try check(rm_fluid_twophase_chisholm_b_multiplier_u(x.c, dpLiquidOnly.c, dpGasOnly.c, massFlux.c, &out, &detail), detail)
    return MeasuredResult(out)
}

/// Calls `rm_fluid_twophase_chisholm_b_multiplier_f32_u`.
public func chisholmBMultiplier(x: MeasuredF32, dpLiquidOnly: MeasuredF32, dpGasOnly: MeasuredF32, massFlux: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_fluidtwophase_error_detail()
    try check(rm_fluid_twophase_chisholm_b_multiplier_f32_u(x.c, dpLiquidOnly.c, dpGasOnly.c, massFlux.c, &out, &detail), detail)
    return MeasuredResultF32(out)
}

/// Calls `rm_fluid_twophase_chisholm_b_gradient_u`.
public func chisholmBGradient(x: Measured, dpLiquidOnly: Measured, dpGasOnly: Measured, massFlux: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_fluidtwophase_error_detail()
    try check(rm_fluid_twophase_chisholm_b_gradient_u(x.c, dpLiquidOnly.c, dpGasOnly.c, massFlux.c, &out, &detail), detail)
    return MeasuredResult(out)
}

/// Calls `rm_fluid_twophase_chisholm_b_gradient_f32_u`.
public func chisholmBGradient(x: MeasuredF32, dpLiquidOnly: MeasuredF32, dpGasOnly: MeasuredF32, massFlux: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_fluidtwophase_error_detail()
    try check(rm_fluid_twophase_chisholm_b_gradient_f32_u(x.c, dpLiquidOnly.c, dpGasOnly.c, massFlux.c, &out, &detail), detail)
    return MeasuredResultF32(out)
}

/// Calls `rm_fluid_twophase_drift_flux_quality_u`.
public func driftFluxQuality(alpha: Measured, phases: MeasuredPhases, massFlux: Measured, c0: Measured, driftVelocity: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_fluidtwophase_error_detail()
    var phasesC = phases.c
    try check(rm_fluid_twophase_drift_flux_quality_u(alpha.c, &phasesC, massFlux.c, c0.c, driftVelocity.c, &out, &detail), detail)
    return MeasuredResult(out)
}

/// Calls `rm_fluid_twophase_drift_flux_quality_f32_u`.
public func driftFluxQuality(alpha: MeasuredF32, phases: MeasuredPhasesF32, massFlux: MeasuredF32, c0: MeasuredF32, driftVelocity: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_fluidtwophase_error_detail()
    var phasesC = phases.c
    try check(rm_fluid_twophase_drift_flux_quality_f32_u(alpha.c, &phasesC, massFlux.c, c0.c, driftVelocity.c, &out, &detail), detail)
    return MeasuredResultF32(out)
}

/// Calls `rm_fluid_twophase_total_superficial_velocity_u`.
public func totalSuperficialVelocity(x: Measured, phases: MeasuredPhases, massFlux: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_fluidtwophase_error_detail()
    var phasesC = phases.c
    try check(rm_fluid_twophase_total_superficial_velocity_u(x.c, &phasesC, massFlux.c, &out, &detail), detail)
    return MeasuredResult(out)
}

/// Calls `rm_fluid_twophase_total_superficial_velocity_f32_u`.
public func totalSuperficialVelocity(x: MeasuredF32, phases: MeasuredPhasesF32, massFlux: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_fluidtwophase_error_detail()
    var phasesC = phases.c
    try check(rm_fluid_twophase_total_superficial_velocity_f32_u(x.c, &phasesC, massFlux.c, &out, &detail), detail)
    return MeasuredResultF32(out)
}

/// Calls `rm_fluid_twophase_thom_void_fraction_u`.
public func thomVoidFraction(x: Measured, gamma: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_fluidtwophase_error_detail()
    try check(rm_fluid_twophase_thom_void_fraction_u(x.c, gamma.c, &out, &detail), detail)
    return MeasuredResult(out)
}

/// Calls `rm_fluid_twophase_thom_void_fraction_f32_u`.
public func thomVoidFraction(x: MeasuredF32, gamma: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_fluidtwophase_error_detail()
    try check(rm_fluid_twophase_thom_void_fraction_f32_u(x.c, gamma.c, &out, &detail), detail)
    return MeasuredResultF32(out)
}

/// Calls `rm_fluid_twophase_thom_boiling_superheat_u`.
public func thomBoilingSuperheat(heatFlux: Measured, pressure: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_fluidtwophase_error_detail()
    try check(rm_fluid_twophase_thom_boiling_superheat_u(heatFlux.c, pressure.c, &out, &detail), detail)
    return MeasuredResult(out)
}

/// Calls `rm_fluid_twophase_thom_boiling_superheat_f32_u`.
public func thomBoilingSuperheat(heatFlux: MeasuredF32, pressure: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_fluidtwophase_error_detail()
    try check(rm_fluid_twophase_thom_boiling_superheat_f32_u(heatFlux.c, pressure.c, &out, &detail), detail)
    return MeasuredResultF32(out)
}

/// Calls `rm_fluid_twophase_cooper_pool_boiling_htc_u`.
public func cooperPoolBoilingHtc(pR: Measured, roughnessUm: Measured, molarMass: Measured, heatFlux: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_fluidtwophase_error_detail()
    try check(rm_fluid_twophase_cooper_pool_boiling_htc_u(pR.c, roughnessUm.c, molarMass.c, heatFlux.c, &out, &detail), detail)
    return MeasuredResult(out)
}

/// Calls `rm_fluid_twophase_cooper_pool_boiling_htc_f32_u`.
public func cooperPoolBoilingHtc(pR: MeasuredF32, roughnessUm: MeasuredF32, molarMass: MeasuredF32, heatFlux: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_fluidtwophase_error_detail()
    try check(rm_fluid_twophase_cooper_pool_boiling_htc_f32_u(pR.c, roughnessUm.c, molarMass.c, heatFlux.c, &out, &detail), detail)
    return MeasuredResultF32(out)
}

/// Calls `rm_fluid_twophase_chen_enhancement_factor_u`.
public func chenEnhancementFactor(xTt: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_fluidtwophase_error_detail()
    try check(rm_fluid_twophase_chen_enhancement_factor_u(xTt.c, &out, &detail), detail)
    return MeasuredResult(out)
}

/// Calls `rm_fluid_twophase_chen_enhancement_factor_f32_u`.
public func chenEnhancementFactor(xTt: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_fluidtwophase_error_detail()
    try check(rm_fluid_twophase_chen_enhancement_factor_f32_u(xTt.c, &out, &detail), detail)
    return MeasuredResultF32(out)
}

/// Calls `rm_fluid_twophase_chen_suppression_factor_u`.
public func chenSuppressionFactor(reTp: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_fluidtwophase_error_detail()
    try check(rm_fluid_twophase_chen_suppression_factor_u(reTp.c, &out, &detail), detail)
    return MeasuredResult(out)
}

/// Calls `rm_fluid_twophase_chen_suppression_factor_f32_u`.
public func chenSuppressionFactor(reTp: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_fluidtwophase_error_detail()
    try check(rm_fluid_twophase_chen_suppression_factor_f32_u(reTp.c, &out, &detail), detail)
    return MeasuredResultF32(out)
}

/// Calls `rm_fluid_twophase_nusselt_vertical_condensation_htc_u`.
public func nusseltVerticalCondensationHtc(rhoLiquid: Measured, rhoGas: Measured, muLiquid: Measured, kLiquid: Measured, hFg: Measured, g: Measured, length: Measured, deltaT: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_fluidtwophase_error_detail()
    try check(rm_fluid_twophase_nusselt_vertical_condensation_htc_u(rhoLiquid.c, rhoGas.c, muLiquid.c, kLiquid.c, hFg.c, g.c, length.c, deltaT.c, &out, &detail), detail)
    return MeasuredResult(out)
}

/// Calls `rm_fluid_twophase_nusselt_vertical_condensation_htc_f32_u`.
public func nusseltVerticalCondensationHtc(rhoLiquid: MeasuredF32, rhoGas: MeasuredF32, muLiquid: MeasuredF32, kLiquid: MeasuredF32, hFg: MeasuredF32, g: MeasuredF32, length: MeasuredF32, deltaT: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_fluidtwophase_error_detail()
    try check(rm_fluid_twophase_nusselt_vertical_condensation_htc_f32_u(rhoLiquid.c, rhoGas.c, muLiquid.c, kLiquid.c, hFg.c, g.c, length.c, deltaT.c, &out, &detail), detail)
    return MeasuredResultF32(out)
}

/// Calls `rm_fluid_twophase_shah_condensation_htc_u`.
public func shahCondensationHtc(hLiquid: Measured, x: Measured, pR: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_fluidtwophase_error_detail()
    try check(rm_fluid_twophase_shah_condensation_htc_u(hLiquid.c, x.c, pR.c, &out, &detail), detail)
    return MeasuredResult(out)
}

/// Calls `rm_fluid_twophase_shah_condensation_htc_f32_u`.
public func shahCondensationHtc(hLiquid: MeasuredF32, x: MeasuredF32, pR: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_fluidtwophase_error_detail()
    try check(rm_fluid_twophase_shah_condensation_htc_f32_u(hLiquid.c, x.c, pR.c, &out, &detail), detail)
    return MeasuredResultF32(out)
}

/// Calls `rm_fluid_twophase_critical_pressure_ratio_leung_u`.
public func criticalPressureRatioLeung(w: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_fluidtwophase_error_detail()
    try check(rm_fluid_twophase_critical_pressure_ratio_leung_u(w.c, &out, &detail), detail)
    return MeasuredResult(out)
}

/// Calls `rm_fluid_twophase_critical_pressure_ratio_leung_f32_u`.
public func criticalPressureRatioLeung(w: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_fluidtwophase_error_detail()
    try check(rm_fluid_twophase_critical_pressure_ratio_leung_f32_u(w.c, &out, &detail), detail)
    return MeasuredResultF32(out)
}

/// Calls `rm_fluid_twophase_critical_mass_flux_leung_u`.
public func criticalMassFluxLeung(w: Measured, p0: Measured, rho0: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_fluidtwophase_error_detail()
    try check(rm_fluid_twophase_critical_mass_flux_leung_u(w.c, p0.c, rho0.c, &out, &detail), detail)
    return MeasuredResult(out)
}

/// Calls `rm_fluid_twophase_critical_mass_flux_leung_f32_u`.
public func criticalMassFluxLeung(w: MeasuredF32, p0: MeasuredF32, rho0: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_fluidtwophase_error_detail()
    try check(rm_fluid_twophase_critical_mass_flux_leung_f32_u(w.c, p0.c, rho0.c, &out, &detail), detail)
    return MeasuredResultF32(out)
}

/// Calls `rm_fluid_twophase_critical_slip_ratio_fauske_u`.
public func criticalSlipRatioFauske(rhoLiquid: Measured, rhoGas: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_fluidtwophase_error_detail()
    try check(rm_fluid_twophase_critical_slip_ratio_fauske_u(rhoLiquid.c, rhoGas.c, &out, &detail), detail)
    return MeasuredResult(out)
}

/// Calls `rm_fluid_twophase_critical_slip_ratio_fauske_f32_u`.
public func criticalSlipRatioFauske(rhoLiquid: MeasuredF32, rhoGas: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_fluidtwophase_error_detail()
    try check(rm_fluid_twophase_critical_slip_ratio_fauske_f32_u(rhoLiquid.c, rhoGas.c, &out, &detail), detail)
    return MeasuredResultF32(out)
}

/// Calls `rm_fluid_twophase_critical_slip_ratio_moody_u`.
public func criticalSlipRatioMoody(rhoLiquid: Measured, rhoGas: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_fluidtwophase_error_detail()
    try check(rm_fluid_twophase_critical_slip_ratio_moody_u(rhoLiquid.c, rhoGas.c, &out, &detail), detail)
    return MeasuredResult(out)
}

/// Calls `rm_fluid_twophase_critical_slip_ratio_moody_f32_u`.
public func criticalSlipRatioMoody(rhoLiquid: MeasuredF32, rhoGas: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_fluidtwophase_error_detail()
    try check(rm_fluid_twophase_critical_slip_ratio_moody_f32_u(rhoLiquid.c, rhoGas.c, &out, &detail), detail)
    return MeasuredResultF32(out)
}

/// Calls `rm_fluid_twophase_fitting_multiplier_homogeneous_u`.
public func fittingMultiplierHomogeneous(x: Measured, rhoLiquid: Measured, rhoGas: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_fluidtwophase_error_detail()
    try check(rm_fluid_twophase_fitting_multiplier_homogeneous_u(x.c, rhoLiquid.c, rhoGas.c, &out, &detail), detail)
    return MeasuredResult(out)
}

/// Calls `rm_fluid_twophase_fitting_multiplier_homogeneous_f32_u`.
public func fittingMultiplierHomogeneous(x: MeasuredF32, rhoLiquid: MeasuredF32, rhoGas: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_fluidtwophase_error_detail()
    try check(rm_fluid_twophase_fitting_multiplier_homogeneous_f32_u(x.c, rhoLiquid.c, rhoGas.c, &out, &detail), detail)
    return MeasuredResultF32(out)
}

/// Calls `rm_fluid_twophase_fitting_multiplier_chisholm_u`.
public func fittingMultiplierChisholm(x: Measured, rhoLiquid: Measured, rhoGas: Measured, b: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_fluidtwophase_error_detail()
    try check(rm_fluid_twophase_fitting_multiplier_chisholm_u(x.c, rhoLiquid.c, rhoGas.c, b.c, &out, &detail), detail)
    return MeasuredResult(out)
}

/// Calls `rm_fluid_twophase_fitting_multiplier_chisholm_f32_u`.
public func fittingMultiplierChisholm(x: MeasuredF32, rhoLiquid: MeasuredF32, rhoGas: MeasuredF32, b: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_fluidtwophase_error_detail()
    try check(rm_fluid_twophase_fitting_multiplier_chisholm_f32_u(x.c, rhoLiquid.c, rhoGas.c, b.c, &out, &detail), detail)
    return MeasuredResultF32(out)
}

/// Calls `rm_fluid_twophase_gronnerud_multiplier_u`.
public func gronnerudMultiplier(x: Measured, phases: MeasuredPhases, massFlux: Measured, diameter: Measured, g: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_fluidtwophase_error_detail()
    var phasesC = phases.c
    try check(rm_fluid_twophase_gronnerud_multiplier_u(x.c, &phasesC, massFlux.c, diameter.c, g.c, &out, &detail), detail)
    return MeasuredResult(out)
}

/// Calls `rm_fluid_twophase_gronnerud_multiplier_f32_u`.
public func gronnerudMultiplier(x: MeasuredF32, phases: MeasuredPhasesF32, massFlux: MeasuredF32, diameter: MeasuredF32, g: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_fluidtwophase_error_detail()
    var phasesC = phases.c
    try check(rm_fluid_twophase_gronnerud_multiplier_f32_u(x.c, &phasesC, massFlux.c, diameter.c, g.c, &out, &detail), detail)
    return MeasuredResultF32(out)
}

/// Calls `rm_fluid_twophase_gronnerud_gradient_u`.
public func gronnerudGradient(x: Measured, phases: MeasuredPhases, dpLiquidOnly: Measured, massFlux: Measured, diameter: Measured, g: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_fluidtwophase_error_detail()
    var phasesC = phases.c
    try check(rm_fluid_twophase_gronnerud_gradient_u(x.c, &phasesC, dpLiquidOnly.c, massFlux.c, diameter.c, g.c, &out, &detail), detail)
    return MeasuredResult(out)
}

/// Calls `rm_fluid_twophase_gronnerud_gradient_f32_u`.
public func gronnerudGradient(x: MeasuredF32, phases: MeasuredPhasesF32, dpLiquidOnly: MeasuredF32, massFlux: MeasuredF32, diameter: MeasuredF32, g: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_fluidtwophase_error_detail()
    var phasesC = phases.c
    try check(rm_fluid_twophase_gronnerud_gradient_f32_u(x.c, &phasesC, dpLiquidOnly.c, massFlux.c, diameter.c, g.c, &out, &detail), detail)
    return MeasuredResultF32(out)
}

/// Calls `rm_fluid_twophase_acceleration_pressure_change_u`.
public func accelerationPressureChange(massFlux: Measured, xIn: Measured, alphaIn: Measured, phasesIn: MeasuredPhases, xOut: Measured, alphaOut: Measured, phasesOut: MeasuredPhases) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_fluidtwophase_error_detail()
    var phasesInC = phasesIn.c
    var phasesOutC = phasesOut.c
    try check(rm_fluid_twophase_acceleration_pressure_change_u(massFlux.c, xIn.c, alphaIn.c, &phasesInC, xOut.c, alphaOut.c, &phasesOutC, &out, &detail), detail)
    return MeasuredResult(out)
}

/// Calls `rm_fluid_twophase_acceleration_pressure_change_f32_u`.
public func accelerationPressureChange(massFlux: MeasuredF32, xIn: MeasuredF32, alphaIn: MeasuredF32, phasesIn: MeasuredPhasesF32, xOut: MeasuredF32, alphaOut: MeasuredF32, phasesOut: MeasuredPhasesF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_fluidtwophase_error_detail()
    var phasesInC = phasesIn.c
    var phasesOutC = phasesOut.c
    try check(rm_fluid_twophase_acceleration_pressure_change_f32_u(massFlux.c, xIn.c, alphaIn.c, &phasesInC, xOut.c, alphaOut.c, &phasesOutC, &out, &detail), detail)
    return MeasuredResultF32(out)
}

/// Calls `rm_fluid_twophase_homogeneous_acceleration_pressure_change_u`.
public func homogeneousAccelerationPressureChange(massFlux: Measured, xIn: Measured, phasesIn: MeasuredPhases, xOut: Measured, phasesOut: MeasuredPhases) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_fluidtwophase_error_detail()
    var phasesInC = phasesIn.c
    var phasesOutC = phasesOut.c
    try check(rm_fluid_twophase_homogeneous_acceleration_pressure_change_u(massFlux.c, xIn.c, &phasesInC, xOut.c, &phasesOutC, &out, &detail), detail)
    return MeasuredResult(out)
}

/// Calls `rm_fluid_twophase_homogeneous_acceleration_pressure_change_f32_u`.
public func homogeneousAccelerationPressureChange(massFlux: MeasuredF32, xIn: MeasuredF32, phasesIn: MeasuredPhasesF32, xOut: MeasuredF32, phasesOut: MeasuredPhasesF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_fluidtwophase_error_detail()
    var phasesInC = phasesIn.c
    var phasesOutC = phasesOut.c
    try check(rm_fluid_twophase_homogeneous_acceleration_pressure_change_f32_u(massFlux.c, xIn.c, &phasesInC, xOut.c, &phasesOutC, &out, &detail), detail)
    return MeasuredResultF32(out)
}

/// Calls `rm_fluid_twophase_gregory_scott_void_fraction_u`.
public func gregoryScottVoidFraction(x: Measured, phases: MeasuredPhases) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_fluidtwophase_error_detail()
    var phasesC = phases.c
    try check(rm_fluid_twophase_gregory_scott_void_fraction_u(x.c, &phasesC, &out, &detail), detail)
    return MeasuredResult(out)
}

/// Calls `rm_fluid_twophase_gregory_scott_void_fraction_f32_u`.
public func gregoryScottVoidFraction(x: MeasuredF32, phases: MeasuredPhasesF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_fluidtwophase_error_detail()
    var phasesC = phases.c
    try check(rm_fluid_twophase_gregory_scott_void_fraction_f32_u(x.c, &phasesC, &out, &detail), detail)
    return MeasuredResultF32(out)
}

/// Calls `rm_fluid_twophase_nicklin_wilkes_davidson_void_fraction_u`.
public func nicklinWilkesDavidsonVoidFraction(x: Measured, phases: MeasuredPhases, massFlux: Measured, diameter: Measured, g: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_fluidtwophase_error_detail()
    var phasesC = phases.c
    try check(rm_fluid_twophase_nicklin_wilkes_davidson_void_fraction_u(x.c, &phasesC, massFlux.c, diameter.c, g.c, &out, &detail), detail)
    return MeasuredResult(out)
}

/// Calls `rm_fluid_twophase_nicklin_wilkes_davidson_void_fraction_f32_u`.
public func nicklinWilkesDavidsonVoidFraction(x: MeasuredF32, phases: MeasuredPhasesF32, massFlux: MeasuredF32, diameter: MeasuredF32, g: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_fluidtwophase_error_detail()
    var phasesC = phases.c
    try check(rm_fluid_twophase_nicklin_wilkes_davidson_void_fraction_f32_u(x.c, &phasesC, massFlux.c, diameter.c, g.c, &out, &detail), detail)
    return MeasuredResultF32(out)
}

/// Calls `rm_fluid_twophase_dix_void_fraction_u`.
public func dixVoidFraction(x: Measured, phases: MeasuredPhases, sigma: Measured, massFlux: Measured, g: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_fluidtwophase_error_detail()
    var phasesC = phases.c
    try check(rm_fluid_twophase_dix_void_fraction_u(x.c, &phasesC, sigma.c, massFlux.c, g.c, &out, &detail), detail)
    return MeasuredResult(out)
}

/// Calls `rm_fluid_twophase_dix_void_fraction_f32_u`.
public func dixVoidFraction(x: MeasuredF32, phases: MeasuredPhasesF32, sigma: MeasuredF32, massFlux: MeasuredF32, g: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_fluidtwophase_error_detail()
    var phasesC = phases.c
    try check(rm_fluid_twophase_dix_void_fraction_f32_u(x.c, &phasesC, sigma.c, massFlux.c, g.c, &out, &detail), detail)
    return MeasuredResultF32(out)
}

/// Calls `rm_fluid_twophase_rouhani_axelsson_2_void_fraction_u`.
public func rouhaniAxelsson2VoidFraction(x: Measured, phases: MeasuredPhases, sigma: Measured, massFlux: Measured, diameter: Measured, g: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_fluidtwophase_error_detail()
    var phasesC = phases.c
    try check(rm_fluid_twophase_rouhani_axelsson_2_void_fraction_u(x.c, &phasesC, sigma.c, massFlux.c, diameter.c, g.c, &out, &detail), detail)
    return MeasuredResult(out)
}

/// Calls `rm_fluid_twophase_rouhani_axelsson_2_void_fraction_f32_u`.
public func rouhaniAxelsson2VoidFraction(x: MeasuredF32, phases: MeasuredPhasesF32, sigma: MeasuredF32, massFlux: MeasuredF32, diameter: MeasuredF32, g: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_fluidtwophase_error_detail()
    var phasesC = phases.c
    try check(rm_fluid_twophase_rouhani_axelsson_2_void_fraction_f32_u(x.c, &phasesC, sigma.c, massFlux.c, diameter.c, g.c, &out, &detail), detail)
    return MeasuredResultF32(out)
}

/// Calls `rm_fluid_twophase_fauske_void_fraction_u`.
public func fauskeVoidFraction(x: Measured, phases: MeasuredPhases) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_fluidtwophase_error_detail()
    var phasesC = phases.c
    try check(rm_fluid_twophase_fauske_void_fraction_u(x.c, &phasesC, &out, &detail), detail)
    return MeasuredResult(out)
}

/// Calls `rm_fluid_twophase_fauske_void_fraction_f32_u`.
public func fauskeVoidFraction(x: MeasuredF32, phases: MeasuredPhasesF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_fluidtwophase_error_detail()
    var phasesC = phases.c
    try check(rm_fluid_twophase_fauske_void_fraction_f32_u(x.c, &phasesC, &out, &detail), detail)
    return MeasuredResultF32(out)
}

/// Calls `rm_fluid_twophase_huq_loth_void_fraction_u`.
public func huqLothVoidFraction(x: Measured, phases: MeasuredPhases) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_fluidtwophase_error_detail()
    var phasesC = phases.c
    try check(rm_fluid_twophase_huq_loth_void_fraction_u(x.c, &phasesC, &out, &detail), detail)
    return MeasuredResult(out)
}

/// Calls `rm_fluid_twophase_huq_loth_void_fraction_f32_u`.
public func huqLothVoidFraction(x: MeasuredF32, phases: MeasuredPhasesF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_fluidtwophase_error_detail()
    var phasesC = phases.c
    try check(rm_fluid_twophase_huq_loth_void_fraction_f32_u(x.c, &phasesC, &out, &detail), detail)
    return MeasuredResultF32(out)
}

/// Calls `rm_fluid_twophase_baroczy_void_fraction_u`.
public func baroczyVoidFraction(x: Measured, phases: MeasuredPhases) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_fluidtwophase_error_detail()
    var phasesC = phases.c
    try check(rm_fluid_twophase_baroczy_void_fraction_u(x.c, &phasesC, &out, &detail), detail)
    return MeasuredResult(out)
}

/// Calls `rm_fluid_twophase_baroczy_void_fraction_f32_u`.
public func baroczyVoidFraction(x: MeasuredF32, phases: MeasuredPhasesF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_fluidtwophase_error_detail()
    var phasesC = phases.c
    try check(rm_fluid_twophase_baroczy_void_fraction_f32_u(x.c, &phasesC, &out, &detail), detail)
    return MeasuredResultF32(out)
}
