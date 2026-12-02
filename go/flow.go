package fluidtwophase

import "math"

var noDriftQuality = &NoValueError{Reason: "no quality gives this drift-flux void fraction"}

// DriftFluxQuality returns the quality x = alpha*(c0*q + d)/(1 - alpha*c0*p), with
// q = rhoGas/rhoLiquid, p = (rhoLiquid-rhoGas)/rhoLiquid and d = rhoGas*driftVelocity/massFlux.
// alpha is a fraction in [0,1], massFlux in kg/(m^2 s), driftVelocity in m/s, c0 at least 1.
// It returns InvalidInputError "alpha", "mass_flux", "c0", "drift_velocity" (first in
// this order), and NoValueError when the denominator is not above 0 or x is not in [0,1].
func DriftFluxQuality[T Float](alpha T, phases Phases[T], massFlux T, c0 T, driftVelocity T) (T, error) {
	if err := checkFraction("alpha", alpha, false); err != nil {
		return 0, err
	}
	if err := checkPositive("mass_flux", massFlux); err != nil {
		return 0, err
	}
	if err := checkBetween("c0", c0, 1.0, math.MaxFloat64); err != nil {
		return 0, err
	}
	if err := checkNonNegative("drift_velocity", driftVelocity); err != nil {
		return 0, err
	}
	rhoLiquid, rhoGas := phases.RhoLiquid(), phases.RhoGas()
	q := rhoGas / rhoLiquid
	p := (rhoLiquid - rhoGas) / rhoLiquid
	d := T(rhoGas*driftVelocity) / massFlux
	denominator := 1 - T(T(alpha*c0)*p)
	if denominator <= 0 {
		return 0, noDriftQuality
	}
	x := T(alpha*(T(c0*q)+d)) / denominator
	if !isFinite(x) || x > 1 {
		return 0, noDriftQuality
	}
	return finiteValue(x)
}

// TotalSuperficialVelocity returns massFlux*x/rhoGas + massFlux*(1-x)/rhoLiquid in m/s
// for massFlux in kg/(m^2 s). It returns InvalidInputError "x" (outside [0,1]), then
// "mass_flux" (negative), and NoValueError for a nonfinite result.
func TotalSuperficialVelocity[T Float](x T, phases Phases[T], massFlux T) (T, error) {
	if err := checkFluxInputs(x, massFlux); err != nil {
		return 0, err
	}
	gas := T(massFlux*x) / phases.RhoGas()
	liquid := T(massFlux*(1-x)) / phases.RhoLiquid()
	return finiteValue(gas + liquid)
}

func checkFluxInputs[T Float](x, massFlux T) error {
	if err := checkFraction("x", x, false); err != nil {
		return err
	}
	return checkNonNegative("mass_flux", massFlux)
}

// SuperficialGasVelocity returns massFlux*x/rhoGas in m/s for massFlux in kg/(m^2 s).
// It returns InvalidInputError "x" (outside [0,1]), then "mass_flux" (negative),
// and NoValueError for a nonfinite result.
func SuperficialGasVelocity[T Float](x T, phases Phases[T], massFlux T) (T, error) {
	if err := checkFluxInputs(x, massFlux); err != nil {
		return 0, err
	}
	return finiteValue(T(massFlux*x) / phases.RhoGas())
}

// SuperficialLiquidVelocity returns massFlux*(1-x)/rhoLiquid in m/s for massFlux in
// kg/(m^2 s). It returns InvalidInputError "x" (outside [0,1]), then "mass_flux"
// (negative), and NoValueError for a nonfinite result.
func SuperficialLiquidVelocity[T Float](x T, phases Phases[T], massFlux T) (T, error) {
	if err := checkFluxInputs(x, massFlux); err != nil {
		return 0, err
	}
	return finiteValue(T(massFlux*(1-x)) / phases.RhoLiquid())
}

// EquilibriumQuality returns (enthalpy-hLiquid)/(hGas-hLiquid), dimensionless, for
// enthalpies in one unit (J/kg). It is not clamped. It returns InvalidInputError
// "enthalpy", "h_liquid", "h_gas" when not finite, then "h_gas" when hGas <= hLiquid,
// and NoValueError for a nonfinite result.
func EquilibriumQuality[T Float](enthalpy T, hLiquid T, hGas T) (T, error) {
	if err := checkFinite("enthalpy", enthalpy); err != nil {
		return 0, err
	}
	if err := checkFinite("h_liquid", hLiquid); err != nil {
		return 0, err
	}
	if err := checkFinite("h_gas", hGas); err != nil {
		return 0, err
	}
	if hGas <= hLiquid {
		return 0, &InvalidInputError{Name: "h_gas", Reason: "must be greater than h_liquid"}
	}
	return finiteValue((enthalpy - hLiquid) / (hGas - hLiquid))
}

// SlipQuality returns a/(a + (1-alpha)*rhoLiquid) with a = alpha*slip*rhoGas, the
// dimensionless inverse of SlipVoidFraction. It returns InvalidInputError "alpha"
// (outside [0,1]), then "slip" (not above 0), and NoValueError for a nonfinite result.
func SlipQuality[T Float](alpha T, phases Phases[T], slip T) (T, error) {
	if err := checkFraction("alpha", alpha, false); err != nil {
		return 0, err
	}
	if err := checkPositive("slip", slip); err != nil {
		return 0, err
	}
	a := T(alpha*slip) * phases.RhoGas()
	return finiteValue(a / (a + T((1-alpha)*phases.RhoLiquid())))
}

// SlipRatio returns (x*(1-alpha))/((1-x)*alpha)*(rhoLiquid/rhoGas), dimensionless.
// x and alpha must lie strictly between 0 and 1. It returns InvalidInputError "x",
// then "alpha", and NoValueError for a nonfinite result.
func SlipRatio[T Float](x T, alpha T, phases Phases[T]) (T, error) {
	if err := checkFraction("x", x, true); err != nil {
		return 0, err
	}
	if err := checkFraction("alpha", alpha, true); err != nil {
		return 0, err
	}
	ratio := T(x*(1-alpha)) / T((1-x)*alpha)
	return finiteValue(T(ratio * T(phases.RhoLiquid()/phases.RhoGas())))
}
