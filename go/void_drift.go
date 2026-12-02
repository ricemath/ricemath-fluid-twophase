package fluidtwophase

import "math"

// DriftFluxVoidFraction returns dimensionless x/(c0*(x+(1-x)*rhoGas/rhoLiquid)+rhoGas*driftVelocity/massFlux).
// SI units: massFlux kg/(m^2 s), driftVelocity m/s; x and c0 are dimensionless.
// InvalidInputError checks x in [0,1], positive massFlux, c0 >= 1, then nonnegative
// driftVelocity, all finite. NoValueError reports a nonfinite result.
func DriftFluxVoidFraction[T Float](x T, phases Phases[T], massFlux T, c0 T, driftVelocity T) (T, error) {
	if err := checkFraction("x", x, false); err != nil {
		return 0, err
	}
	if err := checkPositive("mass_flux", massFlux); err != nil {
		return 0, err
	}
	if err := checkBetween("c0", c0, 1, math.MaxFloat64); err != nil {
		return 0, err
	}
	if err := checkNonNegative("drift_velocity", driftVelocity); err != nil {
		return 0, err
	}
	return driftFraction(x, phases, massFlux, c0, driftVelocity)
}

// RouhaniAxelssonVoidFraction returns the dimensionless drift-flux fraction with
// c0=1+0.12*(1-x), drift=1.18*(1-x)*(g*sigma*(rhoLiquid-rhoGas)/rhoLiquid^2)^0.25.
// SI units: sigma N/m, massFlux kg/(m^2 s), g m/s^2. InvalidInputError checks finite
// x in [0,1], then positive sigma, massFlux, g; NoValueError reports a nonfinite result.
func RouhaniAxelssonVoidFraction[T Float](x T, phases Phases[T], sigma T, massFlux T, g T) (T, error) {
	if err := checkDriftInputs(x, sigma, massFlux, g); err != nil {
		return 0, err
	}
	w := 1 - x
	c0 := 1 + T(T(0.12)*w)
	vgj := T(T(1.18)*w) * driftScale(phases, sigma, g)
	return driftFraction(x, phases, massFlux, c0, vgj)
}

// GregoryScottVoidFraction returns dimensionless x/(1.19*(x+(1-x)*rhoGas/rhoLiquid)).
// x is dimensionless and phase densities use kg/m^3. InvalidInputError checks finite
// x in [0,1]; NoValueError reports a nonfinite result.
func GregoryScottVoidFraction[T Float](x T, phases Phases[T]) (T, error) {
	if err := checkFraction("x", x, false); err != nil {
		return 0, err
	}
	return driftFraction(x, phases, 1, T(1.19), 0)
}

// NicklinWilkesDavidsonVoidFraction returns the dimensionless drift-flux fraction
// with c0=1.2 and drift=0.35*sqrt(g*diameter). SI units: massFlux kg/(m^2 s),
// diameter m, g m/s^2. InvalidInputError checks finite x in [0,1], then positive
// massFlux, diameter, g; NoValueError reports a nonfinite result.
func NicklinWilkesDavidsonVoidFraction[T Float](x T, phases Phases[T], massFlux T, diameter T, g T) (T, error) {
	if err := checkFraction("x", x, false); err != nil {
		return 0, err
	}
	if err := checkPositive("mass_flux", massFlux); err != nil {
		return 0, err
	}
	if err := checkPositive("diameter", diameter); err != nil {
		return 0, err
	}
	if err := checkPositive("g", g); err != nil {
		return 0, err
	}
	vgj := T(0.35) * sqrt(g*diameter)
	return driftFraction(x, phases, massFlux, T(1.2), vgj)
}

// DixVoidFraction returns the dimensionless drift-flux fraction with c0=beta+
// beta^(1-b)*(1-beta)^b, b=(rhoGas/rhoLiquid)^0.1 and beta the homogeneous fraction;
// drift=2.9*(g*sigma*(rhoLiquid-rhoGas)/rhoLiquid^2)^0.25. SI units: sigma N/m,
// massFlux kg/(m^2 s), g m/s^2. InvalidInputError checks finite x in [0,1], then
// positive sigma, massFlux, g; NoValueError reports a nonfinite result.
func DixVoidFraction[T Float](x T, phases Phases[T], sigma T, massFlux T, g T) (T, error) {
	if err := checkDriftInputs(x, sigma, massFlux, g); err != nil {
		return 0, err
	}
	w := 1 - x
	ratio := phases.RhoGas() / phases.RhoLiquid()
	denominator := x + T(w*ratio)
	beta := x / denominator
	oneMinusBeta := T(w*ratio) / denominator
	b := powf(ratio, T(0.1))
	c0 := beta + T(powf(beta, 1-b)*powf(oneMinusBeta, b))
	vgj := T(2.9) * driftScale(phases, sigma, g)
	return driftFraction(x, phases, massFlux, c0, vgj)
}

// RouhaniAxelsson2VoidFraction returns the dimensionless drift-flux fraction with
// c0=1+0.2*(1-x)*(g*diameter)^0.25*sqrt(rhoLiquid/massFlux) and the Rouhani-Axelsson
// drift velocity. SI units: sigma N/m, massFlux kg/(m^2 s), diameter m, g m/s^2.
// InvalidInputError checks finite x in [0,1], then positive sigma, massFlux,
// diameter, g; NoValueError reports a nonfinite result.
func RouhaniAxelsson2VoidFraction[T Float](x T, phases Phases[T], sigma T, massFlux T, diameter T, g T) (T, error) {
	if err := checkFraction("x", x, false); err != nil {
		return 0, err
	}
	if err := checkPositive("sigma", sigma); err != nil {
		return 0, err
	}
	if err := checkPositive("mass_flux", massFlux); err != nil {
		return 0, err
	}
	if err := checkPositive("diameter", diameter); err != nil {
		return 0, err
	}
	if err := checkPositive("g", g); err != nil {
		return 0, err
	}
	w := 1 - x
	c0 := 1 + T(T(T(T(0.2)*w)*sqrt(sqrt(g*diameter)))*sqrt(phases.RhoLiquid()/massFlux))
	vgj := T(T(1.18)*w) * driftScale(phases, sigma, g)
	return driftFraction(x, phases, massFlux, c0, vgj)
}

func checkDriftInputs[T Float](x, sigma, massFlux, g T) error {
	if err := checkFraction("x", x, false); err != nil {
		return err
	}
	if err := checkPositive("sigma", sigma); err != nil {
		return err
	}
	if err := checkPositive("mass_flux", massFlux); err != nil {
		return err
	}
	return checkPositive("g", g)
}

func driftScale[T Float](phases Phases[T], sigma, g T) T {
	rhoLiquid := phases.RhoLiquid()
	return sqrt(sqrt(T(T(g*sigma)*((rhoLiquid-phases.RhoGas())/rhoLiquid)) / rhoLiquid))
}

func driftFraction[T Float](x T, phases Phases[T], massFlux, c0, driftVelocity T) (T, error) {
	w := 1 - x
	rhoGas := phases.RhoGas()
	y := x / (T(c0*(x+T(w*(rhoGas/phases.RhoLiquid())))) + T(rhoGas*driftVelocity)/massFlux)
	return finiteValue(y)
}
