package fluidtwophase

// SlipVoidFraction returns dimensionless x*rhoLiquid / (x*rhoLiquid + slip*(1-x)*rhoGas).
// It returns InvalidInputError for nonfinite x or x outside [0,1], then for
// nonfinite or nonpositive slip. Construct phases with NewPhases.
func SlipVoidFraction[T Float](x T, phases Phases[T], slip T) (T, error) {
	if err := checkFraction("x", x, false); err != nil {
		return 0, err
	}
	if err := checkPositive("slip", slip); err != nil {
		return 0, err
	}
	a := x * phases.RhoLiquid()
	return a / (a + T(T(slip*(1-x))*phases.RhoGas())), nil
}

// HomogeneousVoidFraction returns dimensionless x*rhoLiquid / (x*rhoLiquid + (1-x)*rhoGas).
// It returns InvalidInputError for nonfinite x or x outside [0,1]. Use NewPhases.
func HomogeneousVoidFraction[T Float](x T, phases Phases[T]) (T, error) {
	if err := checkFraction("x", x, false); err != nil {
		return 0, err
	}
	a := x * phases.RhoLiquid()
	return a / (a + T((1-x)*phases.RhoGas())), nil
}

// HomogeneousDensity returns rhoGas / (x + (1-x)*(rhoGas/rhoLiquid)) in kg/m^3 (SI).
// It returns InvalidInputError for nonfinite x or x outside [0,1]. Use NewPhases.
func HomogeneousDensity[T Float](x T, phases Phases[T]) (T, error) {
	if err := checkFraction("x", x, false); err != nil {
		return 0, err
	}
	rhoGas := phases.RhoGas()
	return rhoGas / (x + T((1-x)*(rhoGas/phases.RhoLiquid()))), nil
}

// McadamsViscosity returns muGas / (x + (1-x)*(muGas/muLiquid)) in Pa s (SI).
// It returns InvalidInputError for nonfinite x or x outside [0,1]. Use NewPhases.
func McadamsViscosity[T Float](x T, phases Phases[T]) (T, error) {
	if err := checkFraction("x", x, false); err != nil {
		return 0, err
	}
	muGas := phases.MuGas()
	return muGas / (x + T((1-x)*(muGas/phases.MuLiquid()))), nil
}

// LockhartMartinelliXtt returns dimensionless ((1-x)/x)^0.9 * sqrt(rhoGas/rhoLiquid) *
// (muLiquid/muGas)^0.1. It returns InvalidInputError for nonfinite x or x outside
// [0,1], and NoValueError for a nonfinite result (x=0 or overflow). Use NewPhases.
func LockhartMartinelliXtt[T Float](x T, phases Phases[T]) (T, error) {
	if err := checkFraction("x", x, false); err != nil {
		return 0, err
	}
	q := powf((1-x)/x, T(0.9))
	d := sqrt(phases.RhoGas() / phases.RhoLiquid())
	v := powf(phases.MuLiquid()/phases.MuGas(), T(0.1))
	y := T(q*d) * v
	if !isFinite(y) {
		return 0, &NoValueError{Reason: "the result is not a finite value of the type"}
	}
	return y, nil
}
