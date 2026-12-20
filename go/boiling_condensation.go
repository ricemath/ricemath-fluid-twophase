package fluidtwophase

import "math"

// ThomVoidFraction returns gamma*x/(1+x*(gamma-1)), the Thom void fraction, dimensionless,
// for quality x in [0,1] and ratio gamma above 0. It returns InvalidInputError "x",
// then "gamma", and NoValueError for a nonfinite result.
func ThomVoidFraction[T Float](x, gamma T) (T, error) {
	if err := firstErr(checkFraction("x", x, false), checkPositive("gamma", gamma)); err != nil {
		return 0, err
	}
	return finiteValue(T(gamma*x) / (1 + T(x*(gamma-1))))
}

// ThomBoilingSuperheat returns 0.02265*sqrt(heatFlux)*exp(-pressure/8.7e6), the wall superheat
// in K, for heatFlux in W/m^2 and pressure in Pa, both at least 0. It returns InvalidInputError
// "heat_flux", then "pressure", and NoValueError for a nonfinite result.
func ThomBoilingSuperheat[T Float](heatFlux, pressure T) (T, error) {
	if err := firstErr(checkNonNegative("heat_flux", heatFlux), checkNonNegative("pressure", pressure)); err != nil {
		return 0, err
	}
	decay := T(math.Exp(float64(-pressure / fromF64[T](8.7e6))))
	return finiteValue(T(T(fromF64[T](0.02265)*sqrt(heatFlux)) * decay))
}

// CooperPoolBoilingHTC returns the Cooper pool boiling coefficient in W/(m^2 K):
// 55*pR^(0.12-0.2*log10(Rp))*(-log10 pR)^-0.55*M^-0.5*q^0.67, for reduced pressure pR in (0,1),
// roughnessUm in micrometers, molarMass in g/mol and heatFlux in W/m^2. It returns
// InvalidInputError "p_r", "roughness_um", "molar_mass", "heat_flux", and NoValueError for a
// nonfinite result.
func CooperPoolBoilingHTC[T Float](pR, roughnessUm, molarMass, heatFlux T) (T, error) {
	if err := firstErr(checkFraction("p_r", pR, true), checkPositive("roughness_um", roughnessUm),
		checkPositive("molar_mass", molarMass), checkPositive("heat_flux", heatFlux)); err != nil {
		return 0, err
	}
	exponent := fromF64[T](0.12) - T(fromF64[T](0.2)*T(math.Log10(float64(roughnessUm))))
	negLog := -T(math.Log10(float64(pR)))
	y := T(fromF64[T](55) * powf(pR, exponent))
	y = T(y * powf(negLog, fromF64[T](-0.55)))
	y = T(y * powf(molarMass, fromF64[T](-0.5)))
	return finiteValue(T(y * powf(heatFlux, fromF64[T](0.67))))
}

// ChenEnhancementFactor returns the Chen enhancement factor F, dimensionless, for the
// Martinelli parameter xTt above 0: 1 when 1/xTt <= 0.1, else 2.35*(1/xTt+0.213)^0.736.
// It returns InvalidInputError "x_tt" and NoValueError for a nonfinite result.
func ChenEnhancementFactor[T Float](xTt T) (T, error) {
	if err := checkPositive("x_tt", xTt); err != nil {
		return 0, err
	}
	inverse := 1 / xTt
	if inverse <= fromF64[T](0.1) {
		return 1, nil
	}
	return finiteValue(T(fromF64[T](2.35) * powf(inverse+fromF64[T](0.213), fromF64[T](0.736))))
}

// ChenSuppressionFactor returns the Chen suppression factor S, dimensionless,
// 1/(1+2.53e-6*reTp^1.17), for reTp at least 0. It returns InvalidInputError "re_tp" and
// NoValueError for a nonfinite result.
func ChenSuppressionFactor[T Float](reTp T) (T, error) {
	if err := checkNonNegative("re_tp", reTp); err != nil {
		return 0, err
	}
	return finiteValue(1 / (1 + T(fromF64[T](2.53e-6)*powf(reTp, fromF64[T](1.17)))))
}

// NusseltVerticalCondensationHTC returns the mean Nusselt film condensation coefficient on a
// vertical surface in W/(m^2 K): 0.943*(rhoL*(rhoL-rhoG)*g*hFg*kL^3/(muL*dT*L))^(1/4). Units are
// kg/m^3, Pa s, W/(m K), J/kg, m/s^2, m and K. It returns InvalidInputError "rho_liquid",
// "rho_gas" (also when not below rho_liquid), "mu_liquid", "k_liquid", "h_fg", "g", "length",
// "delta_t" (not above 0), and NoValueError for a nonfinite result.
func NusseltVerticalCondensationHTC[T Float](rhoLiquid, rhoGas, muLiquid, kLiquid, hFg, g, length, deltaT T) (T, error) {
	if err := firstErr(checkPositive("rho_liquid", rhoLiquid), checkPositive("rho_gas", rhoGas)); err != nil {
		return 0, err
	}
	if rhoGas >= rhoLiquid {
		return 0, &InvalidInputError{Name: "rho_gas", Reason: "must be less than rho_liquid"}
	}
	if err := firstErr(checkPositive("mu_liquid", muLiquid), checkPositive("k_liquid", kLiquid), checkPositive("h_fg", hFg),
		checkPositive("g", g), checkPositive("length", length), checkPositive("delta_t", deltaT)); err != nil {
		return 0, err
	}
	grouped := T(rhoLiquid/muLiquid) * T((rhoLiquid-rhoGas)/length) * T(g/deltaT) * hFg * kLiquid * kLiquid * kLiquid
	return finiteValue(T(fromF64[T](0.943) * sqrt(sqrt(grouped))))
}

// ShahCondensationHTC returns the Shah condensation coefficient in W/(m^2 K):
// hLiquid*((1-x)^0.8 + 3.8*x^0.76*(1-x)^0.04/pR^0.38), for hLiquid at least 0, x in [0,1] and
// reduced pressure pR in (0,1). It returns InvalidInputError "h_liquid", "x", "p_r", and
// NoValueError for a nonfinite result.
func ShahCondensationHTC[T Float](hLiquid, x, pR T) (T, error) {
	if err := firstErr(checkNonNegative("h_liquid", hLiquid), checkFraction("x", x, false), checkFraction("p_r", pR, true)); err != nil {
		return 0, err
	}
	w := 1 - x
	first := powf(w, fromF64[T](0.8))
	second := T(T(fromF64[T](3.8)*powf(x, fromF64[T](0.76)))*powf(w, fromF64[T](0.04))) / powf(pR, fromF64[T](0.38))
	return finiteValue(T(hLiquid * (first + second)))
}
