// DO NOT EDIT. Written by python3 -I tools/gen_swift.py from the C headers.
import CRiceMathFluidTwophase

/// Calls `rm_fluidtwophase_homogeneous_void_fraction_propagate` with 5 inputs.
public func homogeneousVoidFractionPropagate(values: [Double], stdDevs: [Double],
    corr: [Double]? = nil, gradient: Bool = false) throws
    -> Propagated<Double> {
    try propagateCall(values, stdDevs, corr, 5, gradient) {
        rm_fluidtwophase_homogeneous_void_fraction_propagate($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Calls `rm_fluidtwophase_homogeneous_void_fraction_propagate_f32` with 5 inputs.
public func homogeneousVoidFractionPropagate(values: [Float], stdDevs: [Float],
    corr: [Float]? = nil, gradient: Bool = false) throws
    -> Propagated<Float> {
    try propagateCall(values, stdDevs, corr, 5, gradient) {
        rm_fluidtwophase_homogeneous_void_fraction_propagate_f32($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Calls `rm_fluidtwophase_homogeneous_density_propagate` with 5 inputs.
public func homogeneousDensityPropagate(values: [Double], stdDevs: [Double],
    corr: [Double]? = nil, gradient: Bool = false) throws
    -> Propagated<Double> {
    try propagateCall(values, stdDevs, corr, 5, gradient) {
        rm_fluidtwophase_homogeneous_density_propagate($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Calls `rm_fluidtwophase_homogeneous_density_propagate_f32` with 5 inputs.
public func homogeneousDensityPropagate(values: [Float], stdDevs: [Float],
    corr: [Float]? = nil, gradient: Bool = false) throws
    -> Propagated<Float> {
    try propagateCall(values, stdDevs, corr, 5, gradient) {
        rm_fluidtwophase_homogeneous_density_propagate_f32($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Calls `rm_fluidtwophase_mcadams_viscosity_propagate` with 5 inputs.
public func mcadamsViscosityPropagate(values: [Double], stdDevs: [Double],
    corr: [Double]? = nil, gradient: Bool = false) throws
    -> Propagated<Double> {
    try propagateCall(values, stdDevs, corr, 5, gradient) {
        rm_fluidtwophase_mcadams_viscosity_propagate($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Calls `rm_fluidtwophase_mcadams_viscosity_propagate_f32` with 5 inputs.
public func mcadamsViscosityPropagate(values: [Float], stdDevs: [Float],
    corr: [Float]? = nil, gradient: Bool = false) throws
    -> Propagated<Float> {
    try propagateCall(values, stdDevs, corr, 5, gradient) {
        rm_fluidtwophase_mcadams_viscosity_propagate_f32($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Calls `rm_fluidtwophase_lockhart_martinelli_xtt_propagate` with 5 inputs.
public func lockhartMartinelliXttPropagate(values: [Double], stdDevs: [Double],
    corr: [Double]? = nil, gradient: Bool = false) throws
    -> Propagated<Double> {
    try propagateCall(values, stdDevs, corr, 5, gradient) {
        rm_fluidtwophase_lockhart_martinelli_xtt_propagate($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Calls `rm_fluidtwophase_lockhart_martinelli_xtt_propagate_f32` with 5 inputs.
public func lockhartMartinelliXttPropagate(values: [Float], stdDevs: [Float],
    corr: [Float]? = nil, gradient: Bool = false) throws
    -> Propagated<Float> {
    try propagateCall(values, stdDevs, corr, 5, gradient) {
        rm_fluidtwophase_lockhart_martinelli_xtt_propagate_f32($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Calls `rm_fluidtwophase_slip_void_fraction_propagate` with 6 inputs.
public func slipVoidFractionPropagate(values: [Double], stdDevs: [Double],
    corr: [Double]? = nil, gradient: Bool = false) throws
    -> Propagated<Double> {
    try propagateCall(values, stdDevs, corr, 6, gradient) {
        rm_fluidtwophase_slip_void_fraction_propagate($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Calls `rm_fluidtwophase_slip_void_fraction_propagate_f32` with 6 inputs.
public func slipVoidFractionPropagate(values: [Float], stdDevs: [Float],
    corr: [Float]? = nil, gradient: Bool = false) throws
    -> Propagated<Float> {
    try propagateCall(values, stdDevs, corr, 6, gradient) {
        rm_fluidtwophase_slip_void_fraction_propagate_f32($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Calls `rm_fluidtwophase_zivi_void_fraction_propagate` with 5 inputs.
public func ziviVoidFractionPropagate(values: [Double], stdDevs: [Double],
    corr: [Double]? = nil, gradient: Bool = false) throws
    -> Propagated<Double> {
    try propagateCall(values, stdDevs, corr, 5, gradient) {
        rm_fluidtwophase_zivi_void_fraction_propagate($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Calls `rm_fluidtwophase_zivi_void_fraction_propagate_f32` with 5 inputs.
public func ziviVoidFractionPropagate(values: [Float], stdDevs: [Float],
    corr: [Float]? = nil, gradient: Bool = false) throws
    -> Propagated<Float> {
    try propagateCall(values, stdDevs, corr, 5, gradient) {
        rm_fluidtwophase_zivi_void_fraction_propagate_f32($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Calls `rm_fluidtwophase_chisholm_void_fraction_propagate` with 5 inputs.
public func chisholmVoidFractionPropagate(values: [Double], stdDevs: [Double],
    corr: [Double]? = nil, gradient: Bool = false) throws
    -> Propagated<Double> {
    try propagateCall(values, stdDevs, corr, 5, gradient) {
        rm_fluidtwophase_chisholm_void_fraction_propagate($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Calls `rm_fluidtwophase_chisholm_void_fraction_propagate_f32` with 5 inputs.
public func chisholmVoidFractionPropagate(values: [Float], stdDevs: [Float],
    corr: [Float]? = nil, gradient: Bool = false) throws
    -> Propagated<Float> {
    try propagateCall(values, stdDevs, corr, 5, gradient) {
        rm_fluidtwophase_chisholm_void_fraction_propagate_f32($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Calls `rm_fluidtwophase_smith_void_fraction_propagate` with 5 inputs.
public func smithVoidFractionPropagate(values: [Double], stdDevs: [Double],
    corr: [Double]? = nil, gradient: Bool = false) throws
    -> Propagated<Double> {
    try propagateCall(values, stdDevs, corr, 5, gradient) {
        rm_fluidtwophase_smith_void_fraction_propagate($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Calls `rm_fluidtwophase_smith_void_fraction_propagate_f32` with 5 inputs.
public func smithVoidFractionPropagate(values: [Float], stdDevs: [Float],
    corr: [Float]? = nil, gradient: Bool = false) throws
    -> Propagated<Float> {
    try propagateCall(values, stdDevs, corr, 5, gradient) {
        rm_fluidtwophase_smith_void_fraction_propagate_f32($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Calls `rm_fluidtwophase_armand_void_fraction_propagate` with 5 inputs.
public func armandVoidFractionPropagate(values: [Double], stdDevs: [Double],
    corr: [Double]? = nil, gradient: Bool = false) throws
    -> Propagated<Double> {
    try propagateCall(values, stdDevs, corr, 5, gradient) {
        rm_fluidtwophase_armand_void_fraction_propagate($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Calls `rm_fluidtwophase_armand_void_fraction_propagate_f32` with 5 inputs.
public func armandVoidFractionPropagate(values: [Float], stdDevs: [Float],
    corr: [Float]? = nil, gradient: Bool = false) throws
    -> Propagated<Float> {
    try propagateCall(values, stdDevs, corr, 5, gradient) {
        rm_fluidtwophase_armand_void_fraction_propagate_f32($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Calls `rm_fluidtwophase_lockhart_martinelli_void_fraction_propagate` with 5 inputs.
public func lockhartMartinelliVoidFractionPropagate(values: [Double], stdDevs: [Double],
    corr: [Double]? = nil, gradient: Bool = false) throws
    -> Propagated<Double> {
    try propagateCall(values, stdDevs, corr, 5, gradient) {
        rm_fluidtwophase_lockhart_martinelli_void_fraction_propagate($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Calls `rm_fluidtwophase_lockhart_martinelli_void_fraction_propagate_f32` with 5 inputs.
public func lockhartMartinelliVoidFractionPropagate(values: [Float], stdDevs: [Float],
    corr: [Float]? = nil, gradient: Bool = false) throws
    -> Propagated<Float> {
    try propagateCall(values, stdDevs, corr, 5, gradient) {
        rm_fluidtwophase_lockhart_martinelli_void_fraction_propagate_f32($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Calls `rm_fluidtwophase_martinelli_parameter_propagate` with 2 inputs.
public func martinelliParameterPropagate(values: [Double], stdDevs: [Double],
    corr: [Double]? = nil, gradient: Bool = false) throws
    -> Propagated<Double> {
    try propagateCall(values, stdDevs, corr, 2, gradient) {
        rm_fluidtwophase_martinelli_parameter_propagate($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Calls `rm_fluidtwophase_martinelli_parameter_propagate_f32` with 2 inputs.
public func martinelliParameterPropagate(values: [Float], stdDevs: [Float],
    corr: [Float]? = nil, gradient: Bool = false) throws
    -> Propagated<Float> {
    try propagateCall(values, stdDevs, corr, 2, gradient) {
        rm_fluidtwophase_martinelli_parameter_propagate_f32($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Calls `rm_fluidtwophase_chisholm_liquid_multiplier_propagate` with 2 inputs.
public func chisholmLiquidMultiplierPropagate(values: [Double], stdDevs: [Double],
    corr: [Double]? = nil, gradient: Bool = false) throws
    -> Propagated<Double> {
    try propagateCall(values, stdDevs, corr, 2, gradient) {
        rm_fluidtwophase_chisholm_liquid_multiplier_propagate($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Calls `rm_fluidtwophase_chisholm_liquid_multiplier_propagate_f32` with 2 inputs.
public func chisholmLiquidMultiplierPropagate(values: [Float], stdDevs: [Float],
    corr: [Float]? = nil, gradient: Bool = false) throws
    -> Propagated<Float> {
    try propagateCall(values, stdDevs, corr, 2, gradient) {
        rm_fluidtwophase_chisholm_liquid_multiplier_propagate_f32($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Calls `rm_fluidtwophase_chisholm_gas_multiplier_propagate` with 2 inputs.
public func chisholmGasMultiplierPropagate(values: [Double], stdDevs: [Double],
    corr: [Double]? = nil, gradient: Bool = false) throws
    -> Propagated<Double> {
    try propagateCall(values, stdDevs, corr, 2, gradient) {
        rm_fluidtwophase_chisholm_gas_multiplier_propagate($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Calls `rm_fluidtwophase_chisholm_gas_multiplier_propagate_f32` with 2 inputs.
public func chisholmGasMultiplierPropagate(values: [Float], stdDevs: [Float],
    corr: [Float]? = nil, gradient: Bool = false) throws
    -> Propagated<Float> {
    try propagateCall(values, stdDevs, corr, 2, gradient) {
        rm_fluidtwophase_chisholm_gas_multiplier_propagate_f32($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Calls `rm_fluidtwophase_lockhart_martinelli_gradient_propagate` with 3 inputs.
public func lockhartMartinelliGradientPropagate(values: [Double], stdDevs: [Double],
    corr: [Double]? = nil, gradient: Bool = false) throws
    -> Propagated<Double> {
    try propagateCall(values, stdDevs, corr, 3, gradient) {
        rm_fluidtwophase_lockhart_martinelli_gradient_propagate($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Calls `rm_fluidtwophase_lockhart_martinelli_gradient_propagate_f32` with 3 inputs.
public func lockhartMartinelliGradientPropagate(values: [Float], stdDevs: [Float],
    corr: [Float]? = nil, gradient: Bool = false) throws
    -> Propagated<Float> {
    try propagateCall(values, stdDevs, corr, 3, gradient) {
        rm_fluidtwophase_lockhart_martinelli_gradient_propagate_f32($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Calls `rm_fluidtwophase_equilibrium_quality_propagate` with 3 inputs.
public func equilibriumQualityPropagate(values: [Double], stdDevs: [Double],
    corr: [Double]? = nil, gradient: Bool = false) throws
    -> Propagated<Double> {
    try propagateCall(values, stdDevs, corr, 3, gradient) {
        rm_fluidtwophase_equilibrium_quality_propagate($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Calls `rm_fluidtwophase_equilibrium_quality_propagate_f32` with 3 inputs.
public func equilibriumQualityPropagate(values: [Float], stdDevs: [Float],
    corr: [Float]? = nil, gradient: Bool = false) throws
    -> Propagated<Float> {
    try propagateCall(values, stdDevs, corr, 3, gradient) {
        rm_fluidtwophase_equilibrium_quality_propagate_f32($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Calls `rm_fluidtwophase_two_phase_froude_number_propagate` with 4 inputs.
public func twoPhaseFroudeNumberPropagate(values: [Double], stdDevs: [Double],
    corr: [Double]? = nil, gradient: Bool = false) throws
    -> Propagated<Double> {
    try propagateCall(values, stdDevs, corr, 4, gradient) {
        rm_fluidtwophase_two_phase_froude_number_propagate($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Calls `rm_fluidtwophase_two_phase_froude_number_propagate_f32` with 4 inputs.
public func twoPhaseFroudeNumberPropagate(values: [Float], stdDevs: [Float],
    corr: [Float]? = nil, gradient: Bool = false) throws
    -> Propagated<Float> {
    try propagateCall(values, stdDevs, corr, 4, gradient) {
        rm_fluidtwophase_two_phase_froude_number_propagate_f32($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Calls `rm_fluidtwophase_two_phase_weber_number_propagate` with 4 inputs.
public func twoPhaseWeberNumberPropagate(values: [Double], stdDevs: [Double],
    corr: [Double]? = nil, gradient: Bool = false) throws
    -> Propagated<Double> {
    try propagateCall(values, stdDevs, corr, 4, gradient) {
        rm_fluidtwophase_two_phase_weber_number_propagate($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Calls `rm_fluidtwophase_two_phase_weber_number_propagate_f32` with 4 inputs.
public func twoPhaseWeberNumberPropagate(values: [Float], stdDevs: [Float],
    corr: [Float]? = nil, gradient: Bool = false) throws
    -> Propagated<Float> {
    try propagateCall(values, stdDevs, corr, 4, gradient) {
        rm_fluidtwophase_two_phase_weber_number_propagate_f32($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Calls `rm_fluidtwophase_friction_gradient_propagate` with 4 inputs.
public func frictionGradientPropagate(values: [Double], stdDevs: [Double],
    corr: [Double]? = nil, gradient: Bool = false) throws
    -> Propagated<Double> {
    try propagateCall(values, stdDevs, corr, 4, gradient) {
        rm_fluidtwophase_friction_gradient_propagate($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Calls `rm_fluidtwophase_friction_gradient_propagate_f32` with 4 inputs.
public func frictionGradientPropagate(values: [Float], stdDevs: [Float],
    corr: [Float]? = nil, gradient: Bool = false) throws
    -> Propagated<Float> {
    try propagateCall(values, stdDevs, corr, 4, gradient) {
        rm_fluidtwophase_friction_gradient_propagate_f32($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Calls `rm_fluidtwophase_muller_steinhagen_heck_gradient_propagate` with 3 inputs.
public func mullerSteinhagenHeckGradientPropagate(values: [Double], stdDevs: [Double],
    corr: [Double]? = nil, gradient: Bool = false) throws
    -> Propagated<Double> {
    try propagateCall(values, stdDevs, corr, 3, gradient) {
        rm_fluidtwophase_muller_steinhagen_heck_gradient_propagate($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Calls `rm_fluidtwophase_muller_steinhagen_heck_gradient_propagate_f32` with 3 inputs.
public func mullerSteinhagenHeckGradientPropagate(values: [Float], stdDevs: [Float],
    corr: [Float]? = nil, gradient: Bool = false) throws
    -> Propagated<Float> {
    try propagateCall(values, stdDevs, corr, 3, gradient) {
        rm_fluidtwophase_muller_steinhagen_heck_gradient_propagate_f32($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Calls `rm_fluidtwophase_superficial_gas_velocity_propagate` with 6 inputs.
public func superficialGasVelocityPropagate(values: [Double], stdDevs: [Double],
    corr: [Double]? = nil, gradient: Bool = false) throws
    -> Propagated<Double> {
    try propagateCall(values, stdDevs, corr, 6, gradient) {
        rm_fluidtwophase_superficial_gas_velocity_propagate($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Calls `rm_fluidtwophase_superficial_gas_velocity_propagate_f32` with 6 inputs.
public func superficialGasVelocityPropagate(values: [Float], stdDevs: [Float],
    corr: [Float]? = nil, gradient: Bool = false) throws
    -> Propagated<Float> {
    try propagateCall(values, stdDevs, corr, 6, gradient) {
        rm_fluidtwophase_superficial_gas_velocity_propagate_f32($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Calls `rm_fluidtwophase_superficial_liquid_velocity_propagate` with 6 inputs.
public func superficialLiquidVelocityPropagate(values: [Double], stdDevs: [Double],
    corr: [Double]? = nil, gradient: Bool = false) throws
    -> Propagated<Double> {
    try propagateCall(values, stdDevs, corr, 6, gradient) {
        rm_fluidtwophase_superficial_liquid_velocity_propagate($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Calls `rm_fluidtwophase_superficial_liquid_velocity_propagate_f32` with 6 inputs.
public func superficialLiquidVelocityPropagate(values: [Float], stdDevs: [Float],
    corr: [Float]? = nil, gradient: Bool = false) throws
    -> Propagated<Float> {
    try propagateCall(values, stdDevs, corr, 6, gradient) {
        rm_fluidtwophase_superficial_liquid_velocity_propagate_f32($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Calls `rm_fluidtwophase_slip_quality_propagate` with 6 inputs.
public func slipQualityPropagate(values: [Double], stdDevs: [Double],
    corr: [Double]? = nil, gradient: Bool = false) throws
    -> Propagated<Double> {
    try propagateCall(values, stdDevs, corr, 6, gradient) {
        rm_fluidtwophase_slip_quality_propagate($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Calls `rm_fluidtwophase_slip_quality_propagate_f32` with 6 inputs.
public func slipQualityPropagate(values: [Float], stdDevs: [Float],
    corr: [Float]? = nil, gradient: Bool = false) throws
    -> Propagated<Float> {
    try propagateCall(values, stdDevs, corr, 6, gradient) {
        rm_fluidtwophase_slip_quality_propagate_f32($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Calls `rm_fluidtwophase_slip_ratio_propagate` with 6 inputs.
public func slipRatioPropagate(values: [Double], stdDevs: [Double],
    corr: [Double]? = nil, gradient: Bool = false) throws
    -> Propagated<Double> {
    try propagateCall(values, stdDevs, corr, 6, gradient) {
        rm_fluidtwophase_slip_ratio_propagate($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Calls `rm_fluidtwophase_slip_ratio_propagate_f32` with 6 inputs.
public func slipRatioPropagate(values: [Float], stdDevs: [Float],
    corr: [Float]? = nil, gradient: Bool = false) throws
    -> Propagated<Float> {
    try propagateCall(values, stdDevs, corr, 6, gradient) {
        rm_fluidtwophase_slip_ratio_propagate_f32($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Calls `rm_fluidtwophase_friedel_multiplier_propagate` with 11 inputs.
public func friedelMultiplierPropagate(values: [Double], stdDevs: [Double],
    corr: [Double]? = nil, gradient: Bool = false) throws
    -> Propagated<Double> {
    try propagateCall(values, stdDevs, corr, 11, gradient) {
        rm_fluidtwophase_friedel_multiplier_propagate($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Calls `rm_fluidtwophase_friedel_multiplier_propagate_f32` with 11 inputs.
public func friedelMultiplierPropagate(values: [Float], stdDevs: [Float],
    corr: [Float]? = nil, gradient: Bool = false) throws
    -> Propagated<Float> {
    try propagateCall(values, stdDevs, corr, 11, gradient) {
        rm_fluidtwophase_friedel_multiplier_propagate_f32($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Calls `rm_fluidtwophase_void_weighted_density_propagate` with 5 inputs.
public func voidWeightedDensityPropagate(values: [Double], stdDevs: [Double],
    corr: [Double]? = nil, gradient: Bool = false) throws
    -> Propagated<Double> {
    try propagateCall(values, stdDevs, corr, 5, gradient) {
        rm_fluidtwophase_void_weighted_density_propagate($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Calls `rm_fluidtwophase_void_weighted_density_propagate_f32` with 5 inputs.
public func voidWeightedDensityPropagate(values: [Float], stdDevs: [Float],
    corr: [Float]? = nil, gradient: Bool = false) throws
    -> Propagated<Float> {
    try propagateCall(values, stdDevs, corr, 5, gradient) {
        rm_fluidtwophase_void_weighted_density_propagate_f32($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Calls `rm_fluidtwophase_momentum_density_propagate` with 6 inputs.
public func momentumDensityPropagate(values: [Double], stdDevs: [Double],
    corr: [Double]? = nil, gradient: Bool = false) throws
    -> Propagated<Double> {
    try propagateCall(values, stdDevs, corr, 6, gradient) {
        rm_fluidtwophase_momentum_density_propagate($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Calls `rm_fluidtwophase_momentum_density_propagate_f32` with 6 inputs.
public func momentumDensityPropagate(values: [Float], stdDevs: [Float],
    corr: [Float]? = nil, gradient: Bool = false) throws
    -> Propagated<Float> {
    try propagateCall(values, stdDevs, corr, 6, gradient) {
        rm_fluidtwophase_momentum_density_propagate_f32($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Calls `rm_fluidtwophase_hydrostatic_gradient_propagate` with 7 inputs.
public func hydrostaticGradientPropagate(values: [Double], stdDevs: [Double],
    corr: [Double]? = nil, gradient: Bool = false) throws
    -> Propagated<Double> {
    try propagateCall(values, stdDevs, corr, 7, gradient) {
        rm_fluidtwophase_hydrostatic_gradient_propagate($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Calls `rm_fluidtwophase_hydrostatic_gradient_propagate_f32` with 7 inputs.
public func hydrostaticGradientPropagate(values: [Float], stdDevs: [Float],
    corr: [Float]? = nil, gradient: Bool = false) throws
    -> Propagated<Float> {
    try propagateCall(values, stdDevs, corr, 7, gradient) {
        rm_fluidtwophase_hydrostatic_gradient_propagate_f32($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Calls `rm_fluidtwophase_gas_velocity_propagate` with 7 inputs.
public func gasVelocityPropagate(values: [Double], stdDevs: [Double],
    corr: [Double]? = nil, gradient: Bool = false) throws
    -> Propagated<Double> {
    try propagateCall(values, stdDevs, corr, 7, gradient) {
        rm_fluidtwophase_gas_velocity_propagate($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Calls `rm_fluidtwophase_gas_velocity_propagate_f32` with 7 inputs.
public func gasVelocityPropagate(values: [Float], stdDevs: [Float],
    corr: [Float]? = nil, gradient: Bool = false) throws
    -> Propagated<Float> {
    try propagateCall(values, stdDevs, corr, 7, gradient) {
        rm_fluidtwophase_gas_velocity_propagate_f32($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Calls `rm_fluidtwophase_liquid_velocity_propagate` with 7 inputs.
public func liquidVelocityPropagate(values: [Double], stdDevs: [Double],
    corr: [Double]? = nil, gradient: Bool = false) throws
    -> Propagated<Double> {
    try propagateCall(values, stdDevs, corr, 7, gradient) {
        rm_fluidtwophase_liquid_velocity_propagate($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Calls `rm_fluidtwophase_liquid_velocity_propagate_f32` with 7 inputs.
public func liquidVelocityPropagate(values: [Float], stdDevs: [Float],
    corr: [Float]? = nil, gradient: Bool = false) throws
    -> Propagated<Float> {
    try propagateCall(values, stdDevs, corr, 7, gradient) {
        rm_fluidtwophase_liquid_velocity_propagate_f32($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Calls `rm_fluidtwophase_drift_flux_void_fraction_propagate` with 8 inputs.
public func driftFluxVoidFractionPropagate(values: [Double], stdDevs: [Double],
    corr: [Double]? = nil, gradient: Bool = false) throws
    -> Propagated<Double> {
    try propagateCall(values, stdDevs, corr, 8, gradient) {
        rm_fluidtwophase_drift_flux_void_fraction_propagate($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Calls `rm_fluidtwophase_drift_flux_void_fraction_propagate_f32` with 8 inputs.
public func driftFluxVoidFractionPropagate(values: [Float], stdDevs: [Float],
    corr: [Float]? = nil, gradient: Bool = false) throws
    -> Propagated<Float> {
    try propagateCall(values, stdDevs, corr, 8, gradient) {
        rm_fluidtwophase_drift_flux_void_fraction_propagate_f32($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Calls `rm_fluidtwophase_rouhani_axelsson_void_fraction_propagate` with 8 inputs.
public func rouhaniAxelssonVoidFractionPropagate(values: [Double], stdDevs: [Double],
    corr: [Double]? = nil, gradient: Bool = false) throws
    -> Propagated<Double> {
    try propagateCall(values, stdDevs, corr, 8, gradient) {
        rm_fluidtwophase_rouhani_axelsson_void_fraction_propagate($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Calls `rm_fluidtwophase_rouhani_axelsson_void_fraction_propagate_f32` with 8 inputs.
public func rouhaniAxelssonVoidFractionPropagate(values: [Float], stdDevs: [Float],
    corr: [Float]? = nil, gradient: Bool = false) throws
    -> Propagated<Float> {
    try propagateCall(values, stdDevs, corr, 8, gradient) {
        rm_fluidtwophase_rouhani_axelsson_void_fraction_propagate_f32($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Calls `rm_fluidtwophase_chisholm_b_coefficient_propagate` with 2 inputs.
public func chisholmBCoefficientPropagate(values: [Double], stdDevs: [Double],
    corr: [Double]? = nil, gradient: Bool = false) throws
    -> Propagated<Double> {
    try propagateCall(values, stdDevs, corr, 2, gradient) {
        rm_fluidtwophase_chisholm_b_coefficient_propagate($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Calls `rm_fluidtwophase_chisholm_b_coefficient_propagate_f32` with 2 inputs.
public func chisholmBCoefficientPropagate(values: [Float], stdDevs: [Float],
    corr: [Float]? = nil, gradient: Bool = false) throws
    -> Propagated<Float> {
    try propagateCall(values, stdDevs, corr, 2, gradient) {
        rm_fluidtwophase_chisholm_b_coefficient_propagate_f32($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Calls `rm_fluidtwophase_chisholm_b_multiplier_propagate` with 4 inputs.
public func chisholmBMultiplierPropagate(values: [Double], stdDevs: [Double],
    corr: [Double]? = nil, gradient: Bool = false) throws
    -> Propagated<Double> {
    try propagateCall(values, stdDevs, corr, 4, gradient) {
        rm_fluidtwophase_chisholm_b_multiplier_propagate($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Calls `rm_fluidtwophase_chisholm_b_multiplier_propagate_f32` with 4 inputs.
public func chisholmBMultiplierPropagate(values: [Float], stdDevs: [Float],
    corr: [Float]? = nil, gradient: Bool = false) throws
    -> Propagated<Float> {
    try propagateCall(values, stdDevs, corr, 4, gradient) {
        rm_fluidtwophase_chisholm_b_multiplier_propagate_f32($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Calls `rm_fluidtwophase_chisholm_b_gradient_propagate` with 4 inputs.
public func chisholmBGradientPropagate(values: [Double], stdDevs: [Double],
    corr: [Double]? = nil, gradient: Bool = false) throws
    -> Propagated<Double> {
    try propagateCall(values, stdDevs, corr, 4, gradient) {
        rm_fluidtwophase_chisholm_b_gradient_propagate($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Calls `rm_fluidtwophase_chisholm_b_gradient_propagate_f32` with 4 inputs.
public func chisholmBGradientPropagate(values: [Float], stdDevs: [Float],
    corr: [Float]? = nil, gradient: Bool = false) throws
    -> Propagated<Float> {
    try propagateCall(values, stdDevs, corr, 4, gradient) {
        rm_fluidtwophase_chisholm_b_gradient_propagate_f32($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Calls `rm_fluidtwophase_drift_flux_quality_propagate` with 8 inputs.
public func driftFluxQualityPropagate(values: [Double], stdDevs: [Double],
    corr: [Double]? = nil, gradient: Bool = false) throws
    -> Propagated<Double> {
    try propagateCall(values, stdDevs, corr, 8, gradient) {
        rm_fluidtwophase_drift_flux_quality_propagate($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Calls `rm_fluidtwophase_drift_flux_quality_propagate_f32` with 8 inputs.
public func driftFluxQualityPropagate(values: [Float], stdDevs: [Float],
    corr: [Float]? = nil, gradient: Bool = false) throws
    -> Propagated<Float> {
    try propagateCall(values, stdDevs, corr, 8, gradient) {
        rm_fluidtwophase_drift_flux_quality_propagate_f32($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Calls `rm_fluidtwophase_total_superficial_velocity_propagate` with 6 inputs.
public func totalSuperficialVelocityPropagate(values: [Double], stdDevs: [Double],
    corr: [Double]? = nil, gradient: Bool = false) throws
    -> Propagated<Double> {
    try propagateCall(values, stdDevs, corr, 6, gradient) {
        rm_fluidtwophase_total_superficial_velocity_propagate($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Calls `rm_fluidtwophase_total_superficial_velocity_propagate_f32` with 6 inputs.
public func totalSuperficialVelocityPropagate(values: [Float], stdDevs: [Float],
    corr: [Float]? = nil, gradient: Bool = false) throws
    -> Propagated<Float> {
    try propagateCall(values, stdDevs, corr, 6, gradient) {
        rm_fluidtwophase_total_superficial_velocity_propagate_f32($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Calls `rm_fluidtwophase_thom_void_fraction_propagate` with 2 inputs.
public func thomVoidFractionPropagate(values: [Double], stdDevs: [Double],
    corr: [Double]? = nil, gradient: Bool = false) throws
    -> Propagated<Double> {
    try propagateCall(values, stdDevs, corr, 2, gradient) {
        rm_fluidtwophase_thom_void_fraction_propagate($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Calls `rm_fluidtwophase_thom_void_fraction_propagate_f32` with 2 inputs.
public func thomVoidFractionPropagate(values: [Float], stdDevs: [Float],
    corr: [Float]? = nil, gradient: Bool = false) throws
    -> Propagated<Float> {
    try propagateCall(values, stdDevs, corr, 2, gradient) {
        rm_fluidtwophase_thom_void_fraction_propagate_f32($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Calls `rm_fluidtwophase_thom_boiling_superheat_propagate` with 2 inputs.
public func thomBoilingSuperheatPropagate(values: [Double], stdDevs: [Double],
    corr: [Double]? = nil, gradient: Bool = false) throws
    -> Propagated<Double> {
    try propagateCall(values, stdDevs, corr, 2, gradient) {
        rm_fluidtwophase_thom_boiling_superheat_propagate($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Calls `rm_fluidtwophase_thom_boiling_superheat_propagate_f32` with 2 inputs.
public func thomBoilingSuperheatPropagate(values: [Float], stdDevs: [Float],
    corr: [Float]? = nil, gradient: Bool = false) throws
    -> Propagated<Float> {
    try propagateCall(values, stdDevs, corr, 2, gradient) {
        rm_fluidtwophase_thom_boiling_superheat_propagate_f32($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Calls `rm_fluidtwophase_cooper_pool_boiling_htc_propagate` with 4 inputs.
public func cooperPoolBoilingHtcPropagate(values: [Double], stdDevs: [Double],
    corr: [Double]? = nil, gradient: Bool = false) throws
    -> Propagated<Double> {
    try propagateCall(values, stdDevs, corr, 4, gradient) {
        rm_fluidtwophase_cooper_pool_boiling_htc_propagate($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Calls `rm_fluidtwophase_cooper_pool_boiling_htc_propagate_f32` with 4 inputs.
public func cooperPoolBoilingHtcPropagate(values: [Float], stdDevs: [Float],
    corr: [Float]? = nil, gradient: Bool = false) throws
    -> Propagated<Float> {
    try propagateCall(values, stdDevs, corr, 4, gradient) {
        rm_fluidtwophase_cooper_pool_boiling_htc_propagate_f32($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Calls `rm_fluidtwophase_chen_enhancement_factor_propagate` with 1 inputs.
public func chenEnhancementFactorPropagate(values: [Double], stdDevs: [Double],
    corr: [Double]? = nil, gradient: Bool = false) throws
    -> Propagated<Double> {
    try propagateCall(values, stdDevs, corr, 1, gradient) {
        rm_fluidtwophase_chen_enhancement_factor_propagate($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Calls `rm_fluidtwophase_chen_enhancement_factor_propagate_f32` with 1 inputs.
public func chenEnhancementFactorPropagate(values: [Float], stdDevs: [Float],
    corr: [Float]? = nil, gradient: Bool = false) throws
    -> Propagated<Float> {
    try propagateCall(values, stdDevs, corr, 1, gradient) {
        rm_fluidtwophase_chen_enhancement_factor_propagate_f32($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Calls `rm_fluidtwophase_chen_suppression_factor_propagate` with 1 inputs.
public func chenSuppressionFactorPropagate(values: [Double], stdDevs: [Double],
    corr: [Double]? = nil, gradient: Bool = false) throws
    -> Propagated<Double> {
    try propagateCall(values, stdDevs, corr, 1, gradient) {
        rm_fluidtwophase_chen_suppression_factor_propagate($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Calls `rm_fluidtwophase_chen_suppression_factor_propagate_f32` with 1 inputs.
public func chenSuppressionFactorPropagate(values: [Float], stdDevs: [Float],
    corr: [Float]? = nil, gradient: Bool = false) throws
    -> Propagated<Float> {
    try propagateCall(values, stdDevs, corr, 1, gradient) {
        rm_fluidtwophase_chen_suppression_factor_propagate_f32($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Calls `rm_fluidtwophase_nusselt_vertical_condensation_htc_propagate` with 8 inputs.
public func nusseltVerticalCondensationHtcPropagate(values: [Double], stdDevs: [Double],
    corr: [Double]? = nil, gradient: Bool = false) throws
    -> Propagated<Double> {
    try propagateCall(values, stdDevs, corr, 8, gradient) {
        rm_fluidtwophase_nusselt_vertical_condensation_htc_propagate($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Calls `rm_fluidtwophase_nusselt_vertical_condensation_htc_propagate_f32` with 8 inputs.
public func nusseltVerticalCondensationHtcPropagate(values: [Float], stdDevs: [Float],
    corr: [Float]? = nil, gradient: Bool = false) throws
    -> Propagated<Float> {
    try propagateCall(values, stdDevs, corr, 8, gradient) {
        rm_fluidtwophase_nusselt_vertical_condensation_htc_propagate_f32($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Calls `rm_fluidtwophase_shah_condensation_htc_propagate` with 3 inputs.
public func shahCondensationHtcPropagate(values: [Double], stdDevs: [Double],
    corr: [Double]? = nil, gradient: Bool = false) throws
    -> Propagated<Double> {
    try propagateCall(values, stdDevs, corr, 3, gradient) {
        rm_fluidtwophase_shah_condensation_htc_propagate($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Calls `rm_fluidtwophase_shah_condensation_htc_propagate_f32` with 3 inputs.
public func shahCondensationHtcPropagate(values: [Float], stdDevs: [Float],
    corr: [Float]? = nil, gradient: Bool = false) throws
    -> Propagated<Float> {
    try propagateCall(values, stdDevs, corr, 3, gradient) {
        rm_fluidtwophase_shah_condensation_htc_propagate_f32($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Calls `rm_fluidtwophase_critical_pressure_ratio_leung_propagate` with 1 inputs.
public func criticalPressureRatioLeungPropagate(values: [Double], stdDevs: [Double],
    corr: [Double]? = nil, gradient: Bool = false) throws
    -> Propagated<Double> {
    try propagateCall(values, stdDevs, corr, 1, gradient) {
        rm_fluidtwophase_critical_pressure_ratio_leung_propagate($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Calls `rm_fluidtwophase_critical_pressure_ratio_leung_propagate_f32` with 1 inputs.
public func criticalPressureRatioLeungPropagate(values: [Float], stdDevs: [Float],
    corr: [Float]? = nil, gradient: Bool = false) throws
    -> Propagated<Float> {
    try propagateCall(values, stdDevs, corr, 1, gradient) {
        rm_fluidtwophase_critical_pressure_ratio_leung_propagate_f32($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Calls `rm_fluidtwophase_critical_mass_flux_leung_propagate` with 3 inputs.
public func criticalMassFluxLeungPropagate(values: [Double], stdDevs: [Double],
    corr: [Double]? = nil, gradient: Bool = false) throws
    -> Propagated<Double> {
    try propagateCall(values, stdDevs, corr, 3, gradient) {
        rm_fluidtwophase_critical_mass_flux_leung_propagate($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Calls `rm_fluidtwophase_critical_mass_flux_leung_propagate_f32` with 3 inputs.
public func criticalMassFluxLeungPropagate(values: [Float], stdDevs: [Float],
    corr: [Float]? = nil, gradient: Bool = false) throws
    -> Propagated<Float> {
    try propagateCall(values, stdDevs, corr, 3, gradient) {
        rm_fluidtwophase_critical_mass_flux_leung_propagate_f32($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Calls `rm_fluidtwophase_critical_slip_ratio_fauske_propagate` with 2 inputs.
public func criticalSlipRatioFauskePropagate(values: [Double], stdDevs: [Double],
    corr: [Double]? = nil, gradient: Bool = false) throws
    -> Propagated<Double> {
    try propagateCall(values, stdDevs, corr, 2, gradient) {
        rm_fluidtwophase_critical_slip_ratio_fauske_propagate($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Calls `rm_fluidtwophase_critical_slip_ratio_fauske_propagate_f32` with 2 inputs.
public func criticalSlipRatioFauskePropagate(values: [Float], stdDevs: [Float],
    corr: [Float]? = nil, gradient: Bool = false) throws
    -> Propagated<Float> {
    try propagateCall(values, stdDevs, corr, 2, gradient) {
        rm_fluidtwophase_critical_slip_ratio_fauske_propagate_f32($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Calls `rm_fluidtwophase_critical_slip_ratio_moody_propagate` with 2 inputs.
public func criticalSlipRatioMoodyPropagate(values: [Double], stdDevs: [Double],
    corr: [Double]? = nil, gradient: Bool = false) throws
    -> Propagated<Double> {
    try propagateCall(values, stdDevs, corr, 2, gradient) {
        rm_fluidtwophase_critical_slip_ratio_moody_propagate($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Calls `rm_fluidtwophase_critical_slip_ratio_moody_propagate_f32` with 2 inputs.
public func criticalSlipRatioMoodyPropagate(values: [Float], stdDevs: [Float],
    corr: [Float]? = nil, gradient: Bool = false) throws
    -> Propagated<Float> {
    try propagateCall(values, stdDevs, corr, 2, gradient) {
        rm_fluidtwophase_critical_slip_ratio_moody_propagate_f32($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Calls `rm_fluidtwophase_fitting_multiplier_homogeneous_propagate` with 3 inputs.
public func fittingMultiplierHomogeneousPropagate(values: [Double], stdDevs: [Double],
    corr: [Double]? = nil, gradient: Bool = false) throws
    -> Propagated<Double> {
    try propagateCall(values, stdDevs, corr, 3, gradient) {
        rm_fluidtwophase_fitting_multiplier_homogeneous_propagate($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Calls `rm_fluidtwophase_fitting_multiplier_homogeneous_propagate_f32` with 3 inputs.
public func fittingMultiplierHomogeneousPropagate(values: [Float], stdDevs: [Float],
    corr: [Float]? = nil, gradient: Bool = false) throws
    -> Propagated<Float> {
    try propagateCall(values, stdDevs, corr, 3, gradient) {
        rm_fluidtwophase_fitting_multiplier_homogeneous_propagate_f32($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Calls `rm_fluidtwophase_fitting_multiplier_chisholm_propagate` with 4 inputs.
public func fittingMultiplierChisholmPropagate(values: [Double], stdDevs: [Double],
    corr: [Double]? = nil, gradient: Bool = false) throws
    -> Propagated<Double> {
    try propagateCall(values, stdDevs, corr, 4, gradient) {
        rm_fluidtwophase_fitting_multiplier_chisholm_propagate($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Calls `rm_fluidtwophase_fitting_multiplier_chisholm_propagate_f32` with 4 inputs.
public func fittingMultiplierChisholmPropagate(values: [Float], stdDevs: [Float],
    corr: [Float]? = nil, gradient: Bool = false) throws
    -> Propagated<Float> {
    try propagateCall(values, stdDevs, corr, 4, gradient) {
        rm_fluidtwophase_fitting_multiplier_chisholm_propagate_f32($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Calls `rm_fluidtwophase_gronnerud_multiplier_propagate` with 8 inputs.
public func gronnerudMultiplierPropagate(values: [Double], stdDevs: [Double],
    corr: [Double]? = nil, gradient: Bool = false) throws
    -> Propagated<Double> {
    try propagateCall(values, stdDevs, corr, 8, gradient) {
        rm_fluidtwophase_gronnerud_multiplier_propagate($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Calls `rm_fluidtwophase_gronnerud_multiplier_propagate_f32` with 8 inputs.
public func gronnerudMultiplierPropagate(values: [Float], stdDevs: [Float],
    corr: [Float]? = nil, gradient: Bool = false) throws
    -> Propagated<Float> {
    try propagateCall(values, stdDevs, corr, 8, gradient) {
        rm_fluidtwophase_gronnerud_multiplier_propagate_f32($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Calls `rm_fluidtwophase_gronnerud_gradient_propagate` with 9 inputs.
public func gronnerudGradientPropagate(values: [Double], stdDevs: [Double],
    corr: [Double]? = nil, gradient: Bool = false) throws
    -> Propagated<Double> {
    try propagateCall(values, stdDevs, corr, 9, gradient) {
        rm_fluidtwophase_gronnerud_gradient_propagate($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Calls `rm_fluidtwophase_gronnerud_gradient_propagate_f32` with 9 inputs.
public func gronnerudGradientPropagate(values: [Float], stdDevs: [Float],
    corr: [Float]? = nil, gradient: Bool = false) throws
    -> Propagated<Float> {
    try propagateCall(values, stdDevs, corr, 9, gradient) {
        rm_fluidtwophase_gronnerud_gradient_propagate_f32($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Calls `rm_fluidtwophase_acceleration_pressure_change_propagate` with 13 inputs.
public func accelerationPressureChangePropagate(values: [Double], stdDevs: [Double],
    corr: [Double]? = nil, gradient: Bool = false) throws
    -> Propagated<Double> {
    try propagateCall(values, stdDevs, corr, 13, gradient) {
        rm_fluidtwophase_acceleration_pressure_change_propagate($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Calls `rm_fluidtwophase_acceleration_pressure_change_propagate_f32` with 13 inputs.
public func accelerationPressureChangePropagate(values: [Float], stdDevs: [Float],
    corr: [Float]? = nil, gradient: Bool = false) throws
    -> Propagated<Float> {
    try propagateCall(values, stdDevs, corr, 13, gradient) {
        rm_fluidtwophase_acceleration_pressure_change_propagate_f32($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Calls `rm_fluidtwophase_homogeneous_acceleration_pressure_change_propagate` with 11 inputs.
public func homogeneousAccelerationPressureChangePropagate(values: [Double], stdDevs: [Double],
    corr: [Double]? = nil, gradient: Bool = false) throws
    -> Propagated<Double> {
    try propagateCall(values, stdDevs, corr, 11, gradient) {
        rm_fluidtwophase_homogeneous_acceleration_pressure_change_propagate($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Calls `rm_fluidtwophase_homogeneous_acceleration_pressure_change_propagate_f32` with 11 inputs.
public func homogeneousAccelerationPressureChangePropagate(values: [Float], stdDevs: [Float],
    corr: [Float]? = nil, gradient: Bool = false) throws
    -> Propagated<Float> {
    try propagateCall(values, stdDevs, corr, 11, gradient) {
        rm_fluidtwophase_homogeneous_acceleration_pressure_change_propagate_f32($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Calls `rm_fluidtwophase_gregory_scott_void_fraction_propagate` with 5 inputs.
public func gregoryScottVoidFractionPropagate(values: [Double], stdDevs: [Double],
    corr: [Double]? = nil, gradient: Bool = false) throws
    -> Propagated<Double> {
    try propagateCall(values, stdDevs, corr, 5, gradient) {
        rm_fluidtwophase_gregory_scott_void_fraction_propagate($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Calls `rm_fluidtwophase_gregory_scott_void_fraction_propagate_f32` with 5 inputs.
public func gregoryScottVoidFractionPropagate(values: [Float], stdDevs: [Float],
    corr: [Float]? = nil, gradient: Bool = false) throws
    -> Propagated<Float> {
    try propagateCall(values, stdDevs, corr, 5, gradient) {
        rm_fluidtwophase_gregory_scott_void_fraction_propagate_f32($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Calls `rm_fluidtwophase_nicklin_wilkes_davidson_void_fraction_propagate` with 8 inputs.
public func nicklinWilkesDavidsonVoidFractionPropagate(values: [Double], stdDevs: [Double],
    corr: [Double]? = nil, gradient: Bool = false) throws
    -> Propagated<Double> {
    try propagateCall(values, stdDevs, corr, 8, gradient) {
        rm_fluidtwophase_nicklin_wilkes_davidson_void_fraction_propagate($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Calls `rm_fluidtwophase_nicklin_wilkes_davidson_void_fraction_propagate_f32` with 8 inputs.
public func nicklinWilkesDavidsonVoidFractionPropagate(values: [Float], stdDevs: [Float],
    corr: [Float]? = nil, gradient: Bool = false) throws
    -> Propagated<Float> {
    try propagateCall(values, stdDevs, corr, 8, gradient) {
        rm_fluidtwophase_nicklin_wilkes_davidson_void_fraction_propagate_f32($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Calls `rm_fluidtwophase_dix_void_fraction_propagate` with 8 inputs.
public func dixVoidFractionPropagate(values: [Double], stdDevs: [Double],
    corr: [Double]? = nil, gradient: Bool = false) throws
    -> Propagated<Double> {
    try propagateCall(values, stdDevs, corr, 8, gradient) {
        rm_fluidtwophase_dix_void_fraction_propagate($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Calls `rm_fluidtwophase_dix_void_fraction_propagate_f32` with 8 inputs.
public func dixVoidFractionPropagate(values: [Float], stdDevs: [Float],
    corr: [Float]? = nil, gradient: Bool = false) throws
    -> Propagated<Float> {
    try propagateCall(values, stdDevs, corr, 8, gradient) {
        rm_fluidtwophase_dix_void_fraction_propagate_f32($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Calls `rm_fluidtwophase_rouhani_axelsson_2_void_fraction_propagate` with 9 inputs.
public func rouhaniAxelsson2VoidFractionPropagate(values: [Double], stdDevs: [Double],
    corr: [Double]? = nil, gradient: Bool = false) throws
    -> Propagated<Double> {
    try propagateCall(values, stdDevs, corr, 9, gradient) {
        rm_fluidtwophase_rouhani_axelsson_2_void_fraction_propagate($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Calls `rm_fluidtwophase_rouhani_axelsson_2_void_fraction_propagate_f32` with 9 inputs.
public func rouhaniAxelsson2VoidFractionPropagate(values: [Float], stdDevs: [Float],
    corr: [Float]? = nil, gradient: Bool = false) throws
    -> Propagated<Float> {
    try propagateCall(values, stdDevs, corr, 9, gradient) {
        rm_fluidtwophase_rouhani_axelsson_2_void_fraction_propagate_f32($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Calls `rm_fluidtwophase_fauske_void_fraction_propagate` with 5 inputs.
public func fauskeVoidFractionPropagate(values: [Double], stdDevs: [Double],
    corr: [Double]? = nil, gradient: Bool = false) throws
    -> Propagated<Double> {
    try propagateCall(values, stdDevs, corr, 5, gradient) {
        rm_fluidtwophase_fauske_void_fraction_propagate($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Calls `rm_fluidtwophase_fauske_void_fraction_propagate_f32` with 5 inputs.
public func fauskeVoidFractionPropagate(values: [Float], stdDevs: [Float],
    corr: [Float]? = nil, gradient: Bool = false) throws
    -> Propagated<Float> {
    try propagateCall(values, stdDevs, corr, 5, gradient) {
        rm_fluidtwophase_fauske_void_fraction_propagate_f32($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Calls `rm_fluidtwophase_huq_loth_void_fraction_propagate` with 5 inputs.
public func huqLothVoidFractionPropagate(values: [Double], stdDevs: [Double],
    corr: [Double]? = nil, gradient: Bool = false) throws
    -> Propagated<Double> {
    try propagateCall(values, stdDevs, corr, 5, gradient) {
        rm_fluidtwophase_huq_loth_void_fraction_propagate($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Calls `rm_fluidtwophase_huq_loth_void_fraction_propagate_f32` with 5 inputs.
public func huqLothVoidFractionPropagate(values: [Float], stdDevs: [Float],
    corr: [Float]? = nil, gradient: Bool = false) throws
    -> Propagated<Float> {
    try propagateCall(values, stdDevs, corr, 5, gradient) {
        rm_fluidtwophase_huq_loth_void_fraction_propagate_f32($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Calls `rm_fluidtwophase_baroczy_void_fraction_propagate` with 5 inputs.
public func baroczyVoidFractionPropagate(values: [Double], stdDevs: [Double],
    corr: [Double]? = nil, gradient: Bool = false) throws
    -> Propagated<Double> {
    try propagateCall(values, stdDevs, corr, 5, gradient) {
        rm_fluidtwophase_baroczy_void_fraction_propagate($0, $1, $2, $3, $4, $5, $6, $7)
    }
}

/// Calls `rm_fluidtwophase_baroczy_void_fraction_propagate_f32` with 5 inputs.
public func baroczyVoidFractionPropagate(values: [Float], stdDevs: [Float],
    corr: [Float]? = nil, gradient: Bool = false) throws
    -> Propagated<Float> {
    try propagateCall(values, stdDevs, corr, 5, gradient) {
        rm_fluidtwophase_baroczy_void_fraction_propagate_f32($0, $1, $2, $3, $4, $5, $6, $7)
    }
}
