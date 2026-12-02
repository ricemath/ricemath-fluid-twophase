package fluidtwophase

// VoidWeightedDensity returns alpha*rhoGas+(1-alpha)*rhoLiquid in kg/m^3 for SI
// properties. InvalidInputError names alpha unless finite and in [0,1].
// NoValueError means a nonfinite result.
func VoidWeightedDensity[T Float](alpha T, phases Phases[T]) (T, error) {
	if err := checkFraction("alpha", alpha, false); err != nil {
		return 0, err
	}
	return finiteValue(T(alpha*phases.RhoGas()) + T((1-alpha)*phases.RhoLiquid()))
}

// MomentumDensity returns 1/(x*x/(alpha*rhoGas)+(1-x)^2/((1-alpha)*rhoLiquid)),
// in kg/m^3 for SI properties. InvalidInputError checks finite x in [0,1], then
// alpha in (0,1). NoValueError means a nonfinite result.
func MomentumDensity[T Float](x T, alpha T, phases Phases[T]) (T, error) {
	if err := firstErr(checkFraction("x", x, false), checkFraction("alpha", alpha, true)); err != nil {
		return 0, err
	}
	w := 1 - x
	return finiteValue(1 / (T(x*x)/T(alpha*phases.RhoGas()) + T(w*w)/T((1-alpha)*phases.RhoLiquid())))
}

// AccelerationPressureChange returns massFlux*(massFlux/rhoOut)-massFlux*(massFlux/rhoIn),
// with momentum densities at the two states; SI inputs give Pa. InvalidInputError
// checks finite mass_flux > 0, x_in in [0,1], alpha_in in (0,1), x_out in [0,1],
// then alpha_out in (0,1). NoValueError means a nonfinite density or result.
func AccelerationPressureChange[T Float](massFlux T, xIn T, alphaIn T, phasesIn Phases[T], xOut T, alphaOut T, phasesOut Phases[T]) (T, error) {
	if err := firstErr(checkPositive("mass_flux", massFlux), checkFraction("x_in", xIn, false),
		checkFraction("alpha_in", alphaIn, true), checkFraction("x_out", xOut, false), checkFraction("alpha_out", alphaOut, true)); err != nil {
		return 0, err
	}
	rhoIn, err := MomentumDensity(xIn, alphaIn, phasesIn)
	if err != nil {
		return 0, err
	}
	rhoOut, err := MomentumDensity(xOut, alphaOut, phasesOut)
	if err != nil {
		return 0, err
	}
	return finiteValue(T(massFlux*(massFlux/rhoOut)) - T(massFlux*(massFlux/rhoIn)))
}

// HomogeneousAccelerationPressureChange returns massFlux*(massFlux/rhoOut)-massFlux*(massFlux/rhoIn),
// with homogeneous densities at the two states; SI inputs give Pa.
// InvalidInputError checks finite mass_flux > 0, x_in in [0,1], then x_out in [0,1].
// NoValueError means a nonfinite density or result.
func HomogeneousAccelerationPressureChange[T Float](massFlux T, xIn T, phasesIn Phases[T], xOut T, phasesOut Phases[T]) (T, error) {
	if err := firstErr(checkPositive("mass_flux", massFlux), checkFraction("x_in", xIn, false), checkFraction("x_out", xOut, false)); err != nil {
		return 0, err
	}
	rhoIn, err := HomogeneousDensity(xIn, phasesIn)
	if err != nil {
		return 0, err
	}
	rhoOut, err := HomogeneousDensity(xOut, phasesOut)
	if err != nil {
		return 0, err
	}
	return finiteValue(T(massFlux*(massFlux/rhoOut)) - T(massFlux*(massFlux/rhoIn)))
}

// HydrostaticGradient returns (alpha*rhoGas+(1-alpha)*rhoLiquid)*g*sinAngle in Pa/m
// for SI inputs. InvalidInputError checks finite alpha in [0,1], g > 0, then
// sin_angle in [-1,1]. NoValueError means a nonfinite result.
func HydrostaticGradient[T Float](alpha T, phases Phases[T], g T, sinAngle T) (T, error) {
	if err := firstErr(checkFraction("alpha", alpha, false), checkPositive("g", g), checkBetween("sin_angle", sinAngle, -1, 1)); err != nil {
		return 0, err
	}
	density := T(alpha*phases.RhoGas()) + T((1-alpha)*phases.RhoLiquid())
	return finiteValue(T(density*g) * sinAngle)
}

// GasVelocity returns massFlux*x/(rhoGas*alpha) in m/s for SI inputs.
// InvalidInputError checks finite x in [0,1], alpha in (0,1), then mass_flux >= 0.
// NoValueError means a nonfinite result.
func GasVelocity[T Float](x T, alpha T, phases Phases[T], massFlux T) (T, error) {
	if err := firstErr(checkFraction("x", x, false), checkFraction("alpha", alpha, true), checkNonNegative("mass_flux", massFlux)); err != nil {
		return 0, err
	}
	return finiteValue(T(massFlux*x) / T(phases.RhoGas()*alpha))
}

// LiquidVelocity returns massFlux*(1-x)/(rhoLiquid*(1-alpha)) in m/s for SI inputs.
// InvalidInputError checks finite x in [0,1], alpha in (0,1), then mass_flux >= 0.
// NoValueError means a nonfinite result.
func LiquidVelocity[T Float](x T, alpha T, phases Phases[T], massFlux T) (T, error) {
	if err := firstErr(checkFraction("x", x, false), checkFraction("alpha", alpha, true), checkNonNegative("mass_flux", massFlux)); err != nil {
		return 0, err
	}
	return finiteValue(T(massFlux*(1-x)) / T(phases.RhoLiquid()*(1-alpha)))
}
