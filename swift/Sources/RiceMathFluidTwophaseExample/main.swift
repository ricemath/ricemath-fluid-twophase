import RiceMathFluidTwophase

do {
    let water = try phasesNew(rhoLiquid: 1000.0, rhoGas: 1.0, muLiquid: 1.0e-3, muGas: 1.0e-5)
    let alpha = try homogeneousVoidFraction(x: 0.5, phases: water)
    print(alpha)
    _ = try homogeneousVoidFraction(x: 2.0, phases: water)
} catch let error as FluidTwophaseError {
    print(error.kind.name, error.inputPosition ?? -1)
}
