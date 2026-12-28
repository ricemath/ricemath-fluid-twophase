// DO NOT EDIT. Written by python3 -I tools/gen_swift.py from the C headers.
import RiceMathFluidTwophase

func replayDouble(_ name: String, _ a: [Double]) throws -> Double? {
    switch name {
    case "homogeneousVoidFraction":
        try need(a, 5)
        return try homogeneousVoidFraction(x: Double(a[0]), phases: Phases(rhoLiquid: Double(a[1]), rhoGas: Double(a[2]), muLiquid: Double(a[3]), muGas: Double(a[4])))
    case "homogeneousDensity":
        try need(a, 5)
        return try homogeneousDensity(x: Double(a[0]), phases: Phases(rhoLiquid: Double(a[1]), rhoGas: Double(a[2]), muLiquid: Double(a[3]), muGas: Double(a[4])))
    case "mcadamsViscosity":
        try need(a, 5)
        return try mcadamsViscosity(x: Double(a[0]), phases: Phases(rhoLiquid: Double(a[1]), rhoGas: Double(a[2]), muLiquid: Double(a[3]), muGas: Double(a[4])))
    case "lockhartMartinelliXtt":
        try need(a, 5)
        return try lockhartMartinelliXtt(x: Double(a[0]), phases: Phases(rhoLiquid: Double(a[1]), rhoGas: Double(a[2]), muLiquid: Double(a[3]), muGas: Double(a[4])))
    case "slipVoidFraction":
        try need(a, 6)
        return try slipVoidFraction(x: Double(a[0]), phases: Phases(rhoLiquid: Double(a[1]), rhoGas: Double(a[2]), muLiquid: Double(a[3]), muGas: Double(a[4])), slip: Double(a[5]))
    case "ziviVoidFraction":
        try need(a, 5)
        return try ziviVoidFraction(x: Double(a[0]), phases: Phases(rhoLiquid: Double(a[1]), rhoGas: Double(a[2]), muLiquid: Double(a[3]), muGas: Double(a[4])))
    case "chisholmVoidFraction":
        try need(a, 5)
        return try chisholmVoidFraction(x: Double(a[0]), phases: Phases(rhoLiquid: Double(a[1]), rhoGas: Double(a[2]), muLiquid: Double(a[3]), muGas: Double(a[4])))
    case "smithVoidFraction":
        try need(a, 5)
        return try smithVoidFraction(x: Double(a[0]), phases: Phases(rhoLiquid: Double(a[1]), rhoGas: Double(a[2]), muLiquid: Double(a[3]), muGas: Double(a[4])))
    case "armandVoidFraction":
        try need(a, 5)
        return try armandVoidFraction(x: Double(a[0]), phases: Phases(rhoLiquid: Double(a[1]), rhoGas: Double(a[2]), muLiquid: Double(a[3]), muGas: Double(a[4])))
    case "lockhartMartinelliVoidFraction":
        try need(a, 5)
        return try lockhartMartinelliVoidFraction(x: Double(a[0]), phases: Phases(rhoLiquid: Double(a[1]), rhoGas: Double(a[2]), muLiquid: Double(a[3]), muGas: Double(a[4])))
    case "martinelliParameter":
        try need(a, 2)
        return try martinelliParameter(dpLiquid: Double(a[0]), dpGas: Double(a[1]))
    case "chisholmLiquidMultiplier":
        try need(a, 2)
        return try chisholmLiquidMultiplier(martinelli: Double(a[0]), c: Double(a[1]))
    case "chisholmGasMultiplier":
        try need(a, 2)
        return try chisholmGasMultiplier(martinelli: Double(a[0]), c: Double(a[1]))
    case "lockhartMartinelliGradient":
        try need(a, 3)
        return try lockhartMartinelliGradient(dpLiquid: Double(a[0]), dpGas: Double(a[1]), c: Double(a[2]))
    case "equilibriumQuality":
        try need(a, 3)
        return try equilibriumQuality(enthalpy: Double(a[0]), hLiquid: Double(a[1]), hGas: Double(a[2]))
    case "twoPhaseFroudeNumber":
        try need(a, 4)
        return try twoPhaseFroudeNumber(massFlux: Double(a[0]), density: Double(a[1]), diameter: Double(a[2]), g: Double(a[3]))
    case "twoPhaseWeberNumber":
        try need(a, 4)
        return try twoPhaseWeberNumber(massFlux: Double(a[0]), density: Double(a[1]), diameter: Double(a[2]), sigma: Double(a[3]))
    case "frictionGradient":
        try need(a, 4)
        return try frictionGradient(darcyF: Double(a[0]), massFlux: Double(a[1]), diameter: Double(a[2]), density: Double(a[3]))
    case "mullerSteinhagenHeckGradient":
        try need(a, 3)
        return try mullerSteinhagenHeckGradient(x: Double(a[0]), dpLiquidOnly: Double(a[1]), dpGasOnly: Double(a[2]))
    case "superficialGasVelocity":
        try need(a, 6)
        return try superficialGasVelocity(x: Double(a[0]), phases: Phases(rhoLiquid: Double(a[1]), rhoGas: Double(a[2]), muLiquid: Double(a[3]), muGas: Double(a[4])), massFlux: Double(a[5]))
    case "superficialLiquidVelocity":
        try need(a, 6)
        return try superficialLiquidVelocity(x: Double(a[0]), phases: Phases(rhoLiquid: Double(a[1]), rhoGas: Double(a[2]), muLiquid: Double(a[3]), muGas: Double(a[4])), massFlux: Double(a[5]))
    case "slipQuality":
        try need(a, 6)
        return try slipQuality(alpha: Double(a[0]), phases: Phases(rhoLiquid: Double(a[1]), rhoGas: Double(a[2]), muLiquid: Double(a[3]), muGas: Double(a[4])), slip: Double(a[5]))
    case "slipRatio":
        try need(a, 6)
        return try slipRatio(x: Double(a[0]), alpha: Double(a[1]), phases: Phases(rhoLiquid: Double(a[2]), rhoGas: Double(a[3]), muLiquid: Double(a[4]), muGas: Double(a[5])))
    case "friedelMultiplier":
        try need(a, 11)
        return try friedelMultiplier(x: Double(a[0]), phases: Phases(rhoLiquid: Double(a[1]), rhoGas: Double(a[2]), muLiquid: Double(a[3]), muGas: Double(a[4])), sigma: Double(a[5]), massFlux: Double(a[6]), diameter: Double(a[7]), fLiquidOnly: Double(a[8]), fGasOnly: Double(a[9]), g: Double(a[10]))
    case "voidWeightedDensity":
        try need(a, 5)
        return try voidWeightedDensity(alpha: Double(a[0]), phases: Phases(rhoLiquid: Double(a[1]), rhoGas: Double(a[2]), muLiquid: Double(a[3]), muGas: Double(a[4])))
    case "momentumDensity":
        try need(a, 6)
        return try momentumDensity(x: Double(a[0]), alpha: Double(a[1]), phases: Phases(rhoLiquid: Double(a[2]), rhoGas: Double(a[3]), muLiquid: Double(a[4]), muGas: Double(a[5])))
    case "hydrostaticGradient":
        try need(a, 7)
        return try hydrostaticGradient(alpha: Double(a[0]), phases: Phases(rhoLiquid: Double(a[1]), rhoGas: Double(a[2]), muLiquid: Double(a[3]), muGas: Double(a[4])), g: Double(a[5]), sinAngle: Double(a[6]))
    case "gasVelocity":
        try need(a, 7)
        return try gasVelocity(x: Double(a[0]), alpha: Double(a[1]), phases: Phases(rhoLiquid: Double(a[2]), rhoGas: Double(a[3]), muLiquid: Double(a[4]), muGas: Double(a[5])), massFlux: Double(a[6]))
    case "liquidVelocity":
        try need(a, 7)
        return try liquidVelocity(x: Double(a[0]), alpha: Double(a[1]), phases: Phases(rhoLiquid: Double(a[2]), rhoGas: Double(a[3]), muLiquid: Double(a[4]), muGas: Double(a[5])), massFlux: Double(a[6]))
    case "driftFluxVoidFraction":
        try need(a, 8)
        return try driftFluxVoidFraction(x: Double(a[0]), phases: Phases(rhoLiquid: Double(a[1]), rhoGas: Double(a[2]), muLiquid: Double(a[3]), muGas: Double(a[4])), massFlux: Double(a[5]), c0: Double(a[6]), driftVelocity: Double(a[7]))
    case "rouhaniAxelssonVoidFraction":
        try need(a, 8)
        return try rouhaniAxelssonVoidFraction(x: Double(a[0]), phases: Phases(rhoLiquid: Double(a[1]), rhoGas: Double(a[2]), muLiquid: Double(a[3]), muGas: Double(a[4])), sigma: Double(a[5]), massFlux: Double(a[6]), g: Double(a[7]))
    case "chisholmBCoefficient":
        try need(a, 2)
        return try chisholmBCoefficient(gamma: Double(a[0]), massFlux: Double(a[1]))
    case "chisholmBMultiplier":
        try need(a, 4)
        return try chisholmBMultiplier(x: Double(a[0]), dpLiquidOnly: Double(a[1]), dpGasOnly: Double(a[2]), massFlux: Double(a[3]))
    case "chisholmBGradient":
        try need(a, 4)
        return try chisholmBGradient(x: Double(a[0]), dpLiquidOnly: Double(a[1]), dpGasOnly: Double(a[2]), massFlux: Double(a[3]))
    case "driftFluxQuality":
        try need(a, 8)
        return try driftFluxQuality(alpha: Double(a[0]), phases: Phases(rhoLiquid: Double(a[1]), rhoGas: Double(a[2]), muLiquid: Double(a[3]), muGas: Double(a[4])), massFlux: Double(a[5]), c0: Double(a[6]), driftVelocity: Double(a[7]))
    case "totalSuperficialVelocity":
        try need(a, 6)
        return try totalSuperficialVelocity(x: Double(a[0]), phases: Phases(rhoLiquid: Double(a[1]), rhoGas: Double(a[2]), muLiquid: Double(a[3]), muGas: Double(a[4])), massFlux: Double(a[5]))
    case "thomVoidFraction":
        try need(a, 2)
        return try thomVoidFraction(x: Double(a[0]), gamma: Double(a[1]))
    case "thomBoilingSuperheat":
        try need(a, 2)
        return try thomBoilingSuperheat(heatFlux: Double(a[0]), pressure: Double(a[1]))
    case "cooperPoolBoilingHtc":
        try need(a, 4)
        return try cooperPoolBoilingHtc(pR: Double(a[0]), roughnessUm: Double(a[1]), molarMass: Double(a[2]), heatFlux: Double(a[3]))
    case "chenEnhancementFactor":
        try need(a, 1)
        return try chenEnhancementFactor(xTt: Double(a[0]))
    case "chenSuppressionFactor":
        try need(a, 1)
        return try chenSuppressionFactor(reTp: Double(a[0]))
    case "nusseltVerticalCondensationHtc":
        try need(a, 8)
        return try nusseltVerticalCondensationHtc(rhoLiquid: Double(a[0]), rhoGas: Double(a[1]), muLiquid: Double(a[2]), kLiquid: Double(a[3]), hFg: Double(a[4]), g: Double(a[5]), length: Double(a[6]), deltaT: Double(a[7]))
    case "shahCondensationHtc":
        try need(a, 3)
        return try shahCondensationHtc(hLiquid: Double(a[0]), x: Double(a[1]), pR: Double(a[2]))
    case "criticalPressureRatioLeung":
        try need(a, 1)
        return try criticalPressureRatioLeung(w: Double(a[0]))
    case "criticalMassFluxLeung":
        try need(a, 3)
        return try criticalMassFluxLeung(w: Double(a[0]), p0: Double(a[1]), rho0: Double(a[2]))
    case "criticalSlipRatioFauske":
        try need(a, 2)
        return try criticalSlipRatioFauske(rhoLiquid: Double(a[0]), rhoGas: Double(a[1]))
    case "criticalSlipRatioMoody":
        try need(a, 2)
        return try criticalSlipRatioMoody(rhoLiquid: Double(a[0]), rhoGas: Double(a[1]))
    case "fittingMultiplierHomogeneous":
        try need(a, 3)
        return try fittingMultiplierHomogeneous(x: Double(a[0]), rhoLiquid: Double(a[1]), rhoGas: Double(a[2]))
    case "fittingMultiplierChisholm":
        try need(a, 4)
        return try fittingMultiplierChisholm(x: Double(a[0]), rhoLiquid: Double(a[1]), rhoGas: Double(a[2]), b: Double(a[3]))
    case "gronnerudMultiplier":
        try need(a, 8)
        return try gronnerudMultiplier(x: Double(a[0]), phases: Phases(rhoLiquid: Double(a[1]), rhoGas: Double(a[2]), muLiquid: Double(a[3]), muGas: Double(a[4])), massFlux: Double(a[5]), diameter: Double(a[6]), g: Double(a[7]))
    case "gronnerudGradient":
        try need(a, 9)
        return try gronnerudGradient(x: Double(a[0]), phases: Phases(rhoLiquid: Double(a[1]), rhoGas: Double(a[2]), muLiquid: Double(a[3]), muGas: Double(a[4])), dpLiquidOnly: Double(a[5]), massFlux: Double(a[6]), diameter: Double(a[7]), g: Double(a[8]))
    case "accelerationPressureChange":
        try need(a, 13)
        return try accelerationPressureChange(massFlux: Double(a[0]), xIn: Double(a[1]), alphaIn: Double(a[2]), phasesIn: Phases(rhoLiquid: Double(a[3]), rhoGas: Double(a[4]), muLiquid: Double(a[5]), muGas: Double(a[6])), xOut: Double(a[7]), alphaOut: Double(a[8]), phasesOut: Phases(rhoLiquid: Double(a[9]), rhoGas: Double(a[10]), muLiquid: Double(a[11]), muGas: Double(a[12])))
    case "homogeneousAccelerationPressureChange":
        try need(a, 11)
        return try homogeneousAccelerationPressureChange(massFlux: Double(a[0]), xIn: Double(a[1]), phasesIn: Phases(rhoLiquid: Double(a[2]), rhoGas: Double(a[3]), muLiquid: Double(a[4]), muGas: Double(a[5])), xOut: Double(a[6]), phasesOut: Phases(rhoLiquid: Double(a[7]), rhoGas: Double(a[8]), muLiquid: Double(a[9]), muGas: Double(a[10])))
    case "gregoryScottVoidFraction":
        try need(a, 5)
        return try gregoryScottVoidFraction(x: Double(a[0]), phases: Phases(rhoLiquid: Double(a[1]), rhoGas: Double(a[2]), muLiquid: Double(a[3]), muGas: Double(a[4])))
    case "nicklinWilkesDavidsonVoidFraction":
        try need(a, 8)
        return try nicklinWilkesDavidsonVoidFraction(x: Double(a[0]), phases: Phases(rhoLiquid: Double(a[1]), rhoGas: Double(a[2]), muLiquid: Double(a[3]), muGas: Double(a[4])), massFlux: Double(a[5]), diameter: Double(a[6]), g: Double(a[7]))
    case "dixVoidFraction":
        try need(a, 8)
        return try dixVoidFraction(x: Double(a[0]), phases: Phases(rhoLiquid: Double(a[1]), rhoGas: Double(a[2]), muLiquid: Double(a[3]), muGas: Double(a[4])), sigma: Double(a[5]), massFlux: Double(a[6]), g: Double(a[7]))
    case "rouhaniAxelsson2VoidFraction":
        try need(a, 9)
        return try rouhaniAxelsson2VoidFraction(x: Double(a[0]), phases: Phases(rhoLiquid: Double(a[1]), rhoGas: Double(a[2]), muLiquid: Double(a[3]), muGas: Double(a[4])), sigma: Double(a[5]), massFlux: Double(a[6]), diameter: Double(a[7]), g: Double(a[8]))
    case "fauskeVoidFraction":
        try need(a, 5)
        return try fauskeVoidFraction(x: Double(a[0]), phases: Phases(rhoLiquid: Double(a[1]), rhoGas: Double(a[2]), muLiquid: Double(a[3]), muGas: Double(a[4])))
    case "huqLothVoidFraction":
        try need(a, 5)
        return try huqLothVoidFraction(x: Double(a[0]), phases: Phases(rhoLiquid: Double(a[1]), rhoGas: Double(a[2]), muLiquid: Double(a[3]), muGas: Double(a[4])))
    case "baroczyVoidFraction":
        try need(a, 5)
        return try baroczyVoidFraction(x: Double(a[0]), phases: Phases(rhoLiquid: Double(a[1]), rhoGas: Double(a[2]), muLiquid: Double(a[3]), muGas: Double(a[4])))
    default:
        return nil
    }
}

func replayFloat(_ name: String, _ a: [Double]) throws -> Float? {
    switch name {
    case "homogeneousVoidFraction":
        try need(a, 5)
        return try homogeneousVoidFraction(x: Float(a[0]), phases: PhasesF32(rhoLiquid: Float(a[1]), rhoGas: Float(a[2]), muLiquid: Float(a[3]), muGas: Float(a[4])))
    case "homogeneousDensity":
        try need(a, 5)
        return try homogeneousDensity(x: Float(a[0]), phases: PhasesF32(rhoLiquid: Float(a[1]), rhoGas: Float(a[2]), muLiquid: Float(a[3]), muGas: Float(a[4])))
    case "mcadamsViscosity":
        try need(a, 5)
        return try mcadamsViscosity(x: Float(a[0]), phases: PhasesF32(rhoLiquid: Float(a[1]), rhoGas: Float(a[2]), muLiquid: Float(a[3]), muGas: Float(a[4])))
    case "lockhartMartinelliXtt":
        try need(a, 5)
        return try lockhartMartinelliXtt(x: Float(a[0]), phases: PhasesF32(rhoLiquid: Float(a[1]), rhoGas: Float(a[2]), muLiquid: Float(a[3]), muGas: Float(a[4])))
    case "slipVoidFraction":
        try need(a, 6)
        return try slipVoidFraction(x: Float(a[0]), phases: PhasesF32(rhoLiquid: Float(a[1]), rhoGas: Float(a[2]), muLiquid: Float(a[3]), muGas: Float(a[4])), slip: Float(a[5]))
    case "ziviVoidFraction":
        try need(a, 5)
        return try ziviVoidFraction(x: Float(a[0]), phases: PhasesF32(rhoLiquid: Float(a[1]), rhoGas: Float(a[2]), muLiquid: Float(a[3]), muGas: Float(a[4])))
    case "chisholmVoidFraction":
        try need(a, 5)
        return try chisholmVoidFraction(x: Float(a[0]), phases: PhasesF32(rhoLiquid: Float(a[1]), rhoGas: Float(a[2]), muLiquid: Float(a[3]), muGas: Float(a[4])))
    case "smithVoidFraction":
        try need(a, 5)
        return try smithVoidFraction(x: Float(a[0]), phases: PhasesF32(rhoLiquid: Float(a[1]), rhoGas: Float(a[2]), muLiquid: Float(a[3]), muGas: Float(a[4])))
    case "armandVoidFraction":
        try need(a, 5)
        return try armandVoidFraction(x: Float(a[0]), phases: PhasesF32(rhoLiquid: Float(a[1]), rhoGas: Float(a[2]), muLiquid: Float(a[3]), muGas: Float(a[4])))
    case "lockhartMartinelliVoidFraction":
        try need(a, 5)
        return try lockhartMartinelliVoidFraction(x: Float(a[0]), phases: PhasesF32(rhoLiquid: Float(a[1]), rhoGas: Float(a[2]), muLiquid: Float(a[3]), muGas: Float(a[4])))
    case "martinelliParameter":
        try need(a, 2)
        return try martinelliParameter(dpLiquid: Float(a[0]), dpGas: Float(a[1]))
    case "chisholmLiquidMultiplier":
        try need(a, 2)
        return try chisholmLiquidMultiplier(martinelli: Float(a[0]), c: Float(a[1]))
    case "chisholmGasMultiplier":
        try need(a, 2)
        return try chisholmGasMultiplier(martinelli: Float(a[0]), c: Float(a[1]))
    case "lockhartMartinelliGradient":
        try need(a, 3)
        return try lockhartMartinelliGradient(dpLiquid: Float(a[0]), dpGas: Float(a[1]), c: Float(a[2]))
    case "equilibriumQuality":
        try need(a, 3)
        return try equilibriumQuality(enthalpy: Float(a[0]), hLiquid: Float(a[1]), hGas: Float(a[2]))
    case "twoPhaseFroudeNumber":
        try need(a, 4)
        return try twoPhaseFroudeNumber(massFlux: Float(a[0]), density: Float(a[1]), diameter: Float(a[2]), g: Float(a[3]))
    case "twoPhaseWeberNumber":
        try need(a, 4)
        return try twoPhaseWeberNumber(massFlux: Float(a[0]), density: Float(a[1]), diameter: Float(a[2]), sigma: Float(a[3]))
    case "frictionGradient":
        try need(a, 4)
        return try frictionGradient(darcyF: Float(a[0]), massFlux: Float(a[1]), diameter: Float(a[2]), density: Float(a[3]))
    case "mullerSteinhagenHeckGradient":
        try need(a, 3)
        return try mullerSteinhagenHeckGradient(x: Float(a[0]), dpLiquidOnly: Float(a[1]), dpGasOnly: Float(a[2]))
    case "superficialGasVelocity":
        try need(a, 6)
        return try superficialGasVelocity(x: Float(a[0]), phases: PhasesF32(rhoLiquid: Float(a[1]), rhoGas: Float(a[2]), muLiquid: Float(a[3]), muGas: Float(a[4])), massFlux: Float(a[5]))
    case "superficialLiquidVelocity":
        try need(a, 6)
        return try superficialLiquidVelocity(x: Float(a[0]), phases: PhasesF32(rhoLiquid: Float(a[1]), rhoGas: Float(a[2]), muLiquid: Float(a[3]), muGas: Float(a[4])), massFlux: Float(a[5]))
    case "slipQuality":
        try need(a, 6)
        return try slipQuality(alpha: Float(a[0]), phases: PhasesF32(rhoLiquid: Float(a[1]), rhoGas: Float(a[2]), muLiquid: Float(a[3]), muGas: Float(a[4])), slip: Float(a[5]))
    case "slipRatio":
        try need(a, 6)
        return try slipRatio(x: Float(a[0]), alpha: Float(a[1]), phases: PhasesF32(rhoLiquid: Float(a[2]), rhoGas: Float(a[3]), muLiquid: Float(a[4]), muGas: Float(a[5])))
    case "friedelMultiplier":
        try need(a, 11)
        return try friedelMultiplier(x: Float(a[0]), phases: PhasesF32(rhoLiquid: Float(a[1]), rhoGas: Float(a[2]), muLiquid: Float(a[3]), muGas: Float(a[4])), sigma: Float(a[5]), massFlux: Float(a[6]), diameter: Float(a[7]), fLiquidOnly: Float(a[8]), fGasOnly: Float(a[9]), g: Float(a[10]))
    case "voidWeightedDensity":
        try need(a, 5)
        return try voidWeightedDensity(alpha: Float(a[0]), phases: PhasesF32(rhoLiquid: Float(a[1]), rhoGas: Float(a[2]), muLiquid: Float(a[3]), muGas: Float(a[4])))
    case "momentumDensity":
        try need(a, 6)
        return try momentumDensity(x: Float(a[0]), alpha: Float(a[1]), phases: PhasesF32(rhoLiquid: Float(a[2]), rhoGas: Float(a[3]), muLiquid: Float(a[4]), muGas: Float(a[5])))
    case "hydrostaticGradient":
        try need(a, 7)
        return try hydrostaticGradient(alpha: Float(a[0]), phases: PhasesF32(rhoLiquid: Float(a[1]), rhoGas: Float(a[2]), muLiquid: Float(a[3]), muGas: Float(a[4])), g: Float(a[5]), sinAngle: Float(a[6]))
    case "gasVelocity":
        try need(a, 7)
        return try gasVelocity(x: Float(a[0]), alpha: Float(a[1]), phases: PhasesF32(rhoLiquid: Float(a[2]), rhoGas: Float(a[3]), muLiquid: Float(a[4]), muGas: Float(a[5])), massFlux: Float(a[6]))
    case "liquidVelocity":
        try need(a, 7)
        return try liquidVelocity(x: Float(a[0]), alpha: Float(a[1]), phases: PhasesF32(rhoLiquid: Float(a[2]), rhoGas: Float(a[3]), muLiquid: Float(a[4]), muGas: Float(a[5])), massFlux: Float(a[6]))
    case "driftFluxVoidFraction":
        try need(a, 8)
        return try driftFluxVoidFraction(x: Float(a[0]), phases: PhasesF32(rhoLiquid: Float(a[1]), rhoGas: Float(a[2]), muLiquid: Float(a[3]), muGas: Float(a[4])), massFlux: Float(a[5]), c0: Float(a[6]), driftVelocity: Float(a[7]))
    case "rouhaniAxelssonVoidFraction":
        try need(a, 8)
        return try rouhaniAxelssonVoidFraction(x: Float(a[0]), phases: PhasesF32(rhoLiquid: Float(a[1]), rhoGas: Float(a[2]), muLiquid: Float(a[3]), muGas: Float(a[4])), sigma: Float(a[5]), massFlux: Float(a[6]), g: Float(a[7]))
    case "chisholmBCoefficient":
        try need(a, 2)
        return try chisholmBCoefficient(gamma: Float(a[0]), massFlux: Float(a[1]))
    case "chisholmBMultiplier":
        try need(a, 4)
        return try chisholmBMultiplier(x: Float(a[0]), dpLiquidOnly: Float(a[1]), dpGasOnly: Float(a[2]), massFlux: Float(a[3]))
    case "chisholmBGradient":
        try need(a, 4)
        return try chisholmBGradient(x: Float(a[0]), dpLiquidOnly: Float(a[1]), dpGasOnly: Float(a[2]), massFlux: Float(a[3]))
    case "driftFluxQuality":
        try need(a, 8)
        return try driftFluxQuality(alpha: Float(a[0]), phases: PhasesF32(rhoLiquid: Float(a[1]), rhoGas: Float(a[2]), muLiquid: Float(a[3]), muGas: Float(a[4])), massFlux: Float(a[5]), c0: Float(a[6]), driftVelocity: Float(a[7]))
    case "totalSuperficialVelocity":
        try need(a, 6)
        return try totalSuperficialVelocity(x: Float(a[0]), phases: PhasesF32(rhoLiquid: Float(a[1]), rhoGas: Float(a[2]), muLiquid: Float(a[3]), muGas: Float(a[4])), massFlux: Float(a[5]))
    case "thomVoidFraction":
        try need(a, 2)
        return try thomVoidFraction(x: Float(a[0]), gamma: Float(a[1]))
    case "thomBoilingSuperheat":
        try need(a, 2)
        return try thomBoilingSuperheat(heatFlux: Float(a[0]), pressure: Float(a[1]))
    case "cooperPoolBoilingHtc":
        try need(a, 4)
        return try cooperPoolBoilingHtc(pR: Float(a[0]), roughnessUm: Float(a[1]), molarMass: Float(a[2]), heatFlux: Float(a[3]))
    case "chenEnhancementFactor":
        try need(a, 1)
        return try chenEnhancementFactor(xTt: Float(a[0]))
    case "chenSuppressionFactor":
        try need(a, 1)
        return try chenSuppressionFactor(reTp: Float(a[0]))
    case "nusseltVerticalCondensationHtc":
        try need(a, 8)
        return try nusseltVerticalCondensationHtc(rhoLiquid: Float(a[0]), rhoGas: Float(a[1]), muLiquid: Float(a[2]), kLiquid: Float(a[3]), hFg: Float(a[4]), g: Float(a[5]), length: Float(a[6]), deltaT: Float(a[7]))
    case "shahCondensationHtc":
        try need(a, 3)
        return try shahCondensationHtc(hLiquid: Float(a[0]), x: Float(a[1]), pR: Float(a[2]))
    case "criticalPressureRatioLeung":
        try need(a, 1)
        return try criticalPressureRatioLeung(w: Float(a[0]))
    case "criticalMassFluxLeung":
        try need(a, 3)
        return try criticalMassFluxLeung(w: Float(a[0]), p0: Float(a[1]), rho0: Float(a[2]))
    case "criticalSlipRatioFauske":
        try need(a, 2)
        return try criticalSlipRatioFauske(rhoLiquid: Float(a[0]), rhoGas: Float(a[1]))
    case "criticalSlipRatioMoody":
        try need(a, 2)
        return try criticalSlipRatioMoody(rhoLiquid: Float(a[0]), rhoGas: Float(a[1]))
    case "fittingMultiplierHomogeneous":
        try need(a, 3)
        return try fittingMultiplierHomogeneous(x: Float(a[0]), rhoLiquid: Float(a[1]), rhoGas: Float(a[2]))
    case "fittingMultiplierChisholm":
        try need(a, 4)
        return try fittingMultiplierChisholm(x: Float(a[0]), rhoLiquid: Float(a[1]), rhoGas: Float(a[2]), b: Float(a[3]))
    case "gronnerudMultiplier":
        try need(a, 8)
        return try gronnerudMultiplier(x: Float(a[0]), phases: PhasesF32(rhoLiquid: Float(a[1]), rhoGas: Float(a[2]), muLiquid: Float(a[3]), muGas: Float(a[4])), massFlux: Float(a[5]), diameter: Float(a[6]), g: Float(a[7]))
    case "gronnerudGradient":
        try need(a, 9)
        return try gronnerudGradient(x: Float(a[0]), phases: PhasesF32(rhoLiquid: Float(a[1]), rhoGas: Float(a[2]), muLiquid: Float(a[3]), muGas: Float(a[4])), dpLiquidOnly: Float(a[5]), massFlux: Float(a[6]), diameter: Float(a[7]), g: Float(a[8]))
    case "accelerationPressureChange":
        try need(a, 13)
        return try accelerationPressureChange(massFlux: Float(a[0]), xIn: Float(a[1]), alphaIn: Float(a[2]), phasesIn: PhasesF32(rhoLiquid: Float(a[3]), rhoGas: Float(a[4]), muLiquid: Float(a[5]), muGas: Float(a[6])), xOut: Float(a[7]), alphaOut: Float(a[8]), phasesOut: PhasesF32(rhoLiquid: Float(a[9]), rhoGas: Float(a[10]), muLiquid: Float(a[11]), muGas: Float(a[12])))
    case "homogeneousAccelerationPressureChange":
        try need(a, 11)
        return try homogeneousAccelerationPressureChange(massFlux: Float(a[0]), xIn: Float(a[1]), phasesIn: PhasesF32(rhoLiquid: Float(a[2]), rhoGas: Float(a[3]), muLiquid: Float(a[4]), muGas: Float(a[5])), xOut: Float(a[6]), phasesOut: PhasesF32(rhoLiquid: Float(a[7]), rhoGas: Float(a[8]), muLiquid: Float(a[9]), muGas: Float(a[10])))
    case "gregoryScottVoidFraction":
        try need(a, 5)
        return try gregoryScottVoidFraction(x: Float(a[0]), phases: PhasesF32(rhoLiquid: Float(a[1]), rhoGas: Float(a[2]), muLiquid: Float(a[3]), muGas: Float(a[4])))
    case "nicklinWilkesDavidsonVoidFraction":
        try need(a, 8)
        return try nicklinWilkesDavidsonVoidFraction(x: Float(a[0]), phases: PhasesF32(rhoLiquid: Float(a[1]), rhoGas: Float(a[2]), muLiquid: Float(a[3]), muGas: Float(a[4])), massFlux: Float(a[5]), diameter: Float(a[6]), g: Float(a[7]))
    case "dixVoidFraction":
        try need(a, 8)
        return try dixVoidFraction(x: Float(a[0]), phases: PhasesF32(rhoLiquid: Float(a[1]), rhoGas: Float(a[2]), muLiquid: Float(a[3]), muGas: Float(a[4])), sigma: Float(a[5]), massFlux: Float(a[6]), g: Float(a[7]))
    case "rouhaniAxelsson2VoidFraction":
        try need(a, 9)
        return try rouhaniAxelsson2VoidFraction(x: Float(a[0]), phases: PhasesF32(rhoLiquid: Float(a[1]), rhoGas: Float(a[2]), muLiquid: Float(a[3]), muGas: Float(a[4])), sigma: Float(a[5]), massFlux: Float(a[6]), diameter: Float(a[7]), g: Float(a[8]))
    case "fauskeVoidFraction":
        try need(a, 5)
        return try fauskeVoidFraction(x: Float(a[0]), phases: PhasesF32(rhoLiquid: Float(a[1]), rhoGas: Float(a[2]), muLiquid: Float(a[3]), muGas: Float(a[4])))
    case "huqLothVoidFraction":
        try need(a, 5)
        return try huqLothVoidFraction(x: Float(a[0]), phases: PhasesF32(rhoLiquid: Float(a[1]), rhoGas: Float(a[2]), muLiquid: Float(a[3]), muGas: Float(a[4])))
    case "baroczyVoidFraction":
        try need(a, 5)
        return try baroczyVoidFraction(x: Float(a[0]), phases: PhasesF32(rhoLiquid: Float(a[1]), rhoGas: Float(a[2]), muLiquid: Float(a[3]), muGas: Float(a[4])))
    default:
        return nil
    }
}
