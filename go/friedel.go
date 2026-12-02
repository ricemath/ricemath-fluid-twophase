package fluidtwophase

// FriedelMultiplier returns the Friedel two-phase multiplier, dimensionless:
// E + 3.24*F*H/(Fr^0.045*We^0.035), with E = (1-x)^2 + x^2*(rhoLiquid/rhoGas)*(fGasOnly/fLiquidOnly),
// F = x^0.78*(1-x)^0.224, H = r^0.91*(muGas/muLiquid)^0.19*(1-muGas/muLiquid)^0.7, and
// Fr, We from the homogeneous density. Units: massFlux kg/(m^2 s), diameter m, sigma N/m, g m/s^2.
// It returns InvalidInputError "x" (outside [0,1]), then "sigma", "mass_flux", "diameter",
// "f_liquid_only", "f_gas_only", "g" (not above 0), and NoValueError for a nonfinite result.
func FriedelMultiplier[T Float](x T, phases Phases[T], sigma T, massFlux T, diameter T, fLiquidOnly T, fGasOnly T, g T) (T, error) {
	if err := checkFraction("x", x, false); err != nil {
		return 0, err
	}
	for _, in := range []struct {
		name string
		v    T
	}{{"sigma", sigma}, {"mass_flux", massFlux}, {"diameter", diameter}, {"f_liquid_only", fLiquidOnly}, {"f_gas_only", fGasOnly}, {"g", g}} {
		if err := checkPositive(in.name, in.v); err != nil {
			return 0, err
		}
	}
	rhoH, err := HomogeneousDensity(x, phases)
	if err != nil {
		return 0, err
	}
	w := 1 - x
	r := phases.RhoLiquid() / phases.RhoGas()
	muLiquid, muGas := phases.MuLiquid(), phases.MuGas()
	e := T(w*w) + T(T(x*x)*T(r*(fGasOnly/fLiquidOnly)))
	f := T(powf(x, 0.78) * powf(w, 0.224))
	h := T(T(powf(r, 0.91)*powf(muGas/muLiquid, 0.19)) * powf((muLiquid-muGas)/muLiquid, 0.7))
	froude := froudeUnchecked(massFlux, rhoH, diameter, g)
	weber := weberUnchecked(massFlux, rhoH, diameter, sigma)
	num := T(T(3.24*f) * h)
	return finiteValue(e + num/T(powf(froude, 0.045)*powf(weber, 0.035)))
}

// TwoPhaseFroudeNumber returns (massFlux/density)^2/(g*diameter), dimensionless, for
// massFlux in kg/(m^2 s), density in kg/m^3, diameter in m and g in m/s^2. It returns
// InvalidInputError "mass_flux" (negative), then "density", "diameter", "g" (not above 0),
// and NoValueError for a nonfinite result.
func TwoPhaseFroudeNumber[T Float](massFlux T, density T, diameter T, g T) (T, error) {
	if err := checkFlowInputs(massFlux, density, diameter); err != nil {
		return 0, err
	}
	if err := checkPositive("g", g); err != nil {
		return 0, err
	}
	return finiteValue(froudeUnchecked(massFlux, density, diameter, g))
}

// TwoPhaseWeberNumber returns massFlux*(massFlux/density)*diameter/sigma, dimensionless,
// for massFlux in kg/(m^2 s), density in kg/m^3, diameter in m and sigma in N/m. It
// returns InvalidInputError "mass_flux" (negative), then "density", "diameter", "sigma"
// (not above 0), and NoValueError for a nonfinite result.
func TwoPhaseWeberNumber[T Float](massFlux T, density T, diameter T, sigma T) (T, error) {
	if err := checkFlowInputs(massFlux, density, diameter); err != nil {
		return 0, err
	}
	if err := checkPositive("sigma", sigma); err != nil {
		return 0, err
	}
	return finiteValue(weberUnchecked(massFlux, density, diameter, sigma))
}

func checkFlowInputs[T Float](massFlux, density, diameter T) error {
	if err := checkNonNegative("mass_flux", massFlux); err != nil {
		return err
	}
	if err := checkPositive("density", density); err != nil {
		return err
	}
	return checkPositive("diameter", diameter)
}

func froudeUnchecked[T Float](massFlux, density, diameter, g T) T {
	v := massFlux / density
	return T(v*v) / T(g*diameter)
}

func weberUnchecked[T Float](massFlux, density, diameter, sigma T) T {
	return T(T(massFlux*T(massFlux/density))*diameter) / sigma
}
