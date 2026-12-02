package fluidtwophase

// Chisholm's C for the liquid regime then the gas regime: t turbulent, v viscous.
const (
	ChisholmCTT = 20.0
	ChisholmCVT = 12.0
	ChisholmCTV = 10.0
	ChisholmCVV = 5.0
)

func finiteValue[T Float](y T) (T, error) {
	if !isFinite(y) {
		return 0, &NoValueError{Reason: "the result is not a finite value of the type"}
	}
	return y, nil
}

// MartinelliParameter returns X = sqrt(dpLiquid)/sqrt(dpGas), dimensionless; both
// gradients share one unit. It returns InvalidInputError "dp_liquid" when it is
// not finite or is negative, then "dp_gas" when it is not finite or not above 0.
// The result is not checked for overflow.
func MartinelliParameter[T Float](dpLiquid T, dpGas T) (T, error) {
	if err := checkNonNegative("dp_liquid", dpLiquid); err != nil {
		return 0, err
	}
	if err := checkPositive("dp_gas", dpGas); err != nil {
		return 0, err
	}
	return sqrt(dpLiquid) / sqrt(dpGas), nil
}

// ChisholmLiquidMultiplier returns dimensionless 1 + C/X + 1/X^2, computed as
// r = 1/X; 1 + r*(c + r). It returns InvalidInputError "martinelli" (not finite
// or not above 0), then "c" (not finite or negative), and NoValueError for a
// nonfinite result.
func ChisholmLiquidMultiplier[T Float](martinelli T, c T) (T, error) {
	if err := checkPositive("martinelli", martinelli); err != nil {
		return 0, err
	}
	if err := checkNonNegative("c", c); err != nil {
		return 0, err
	}
	r := 1 / martinelli
	return finiteValue(1 + T(r*(c+r)))
}

// ChisholmGasMultiplier returns dimensionless 1 + C*X + X^2, computed as
// 1 + X*(c + X). It returns InvalidInputError "martinelli" or "c" (first in this
// order) when not finite or negative, and NoValueError for a nonfinite result.
func ChisholmGasMultiplier[T Float](martinelli T, c T) (T, error) {
	if err := checkNonNegative("martinelli", martinelli); err != nil {
		return 0, err
	}
	if err := checkNonNegative("c", c); err != nil {
		return 0, err
	}
	return finiteValue(1 + T(martinelli*(c+martinelli)))
}

// LockhartMartinelliGradient returns dpLiquid + c*sqrt(dpLiquid)*sqrt(dpGas) + dpGas,
// in the unit of the gradients. It returns InvalidInputError "dp_liquid",
// "dp_gas" or "c" (first in this order) when not finite or negative, and
// NoValueError for a nonfinite result.
func LockhartMartinelliGradient[T Float](dpLiquid T, dpGas T, c T) (T, error) {
	for _, in := range []struct {
		name string
		v    T
	}{{"dp_liquid", dpLiquid}, {"dp_gas", dpGas}, {"c", c}} {
		if err := checkNonNegative(in.name, in.v); err != nil {
			return 0, err
		}
	}
	return finiteValue(dpLiquid + T(T(c*sqrt(dpLiquid))*sqrt(dpGas)) + dpGas)
}

// ChisholmBCoefficient returns Chisholm's piecewise B for gamma (dimensionless)
// and massFlux in kg/(m^2 s); the breakpoints are 500, 600 and 1900. Gamma 9.5
// is in the first band and 28 in the middle band. It returns InvalidInputError
// "gamma" then "mass_flux" (not finite or not above 0), and NoValueError for a
// nonfinite result.
func ChisholmBCoefficient[T Float](gamma T, massFlux T) (T, error) {
	if err := checkPositive("gamma", gamma); err != nil {
		return 0, err
	}
	if err := checkPositive("mass_flux", massFlux); err != nil {
		return 0, err
	}
	switch {
	case gamma <= 9.5:
		return finiteValue(lowGammaB(massFlux))
	case gamma <= 28:
		if massFlux <= 600 {
			return finiteValue(520 / gamma / sqrt(massFlux))
		}
		return finiteValue(21 / gamma)
	}
	return finiteValue(15000 / gamma / gamma / sqrt(massFlux))
}

func lowGammaB[T Float](massFlux T) T {
	switch {
	case massFlux <= 500:
		return 4.8
	case massFlux < 1900:
		return 2400 / massFlux
	}
	return 55 / sqrt(massFlux)
}

// ChisholmBMultiplier returns dimensionless 1 + (gamma^2-1)*(B*(x(1-x))^0.875 +
// x^1.75), with gamma = sqrt(dpGasOnly)/sqrt(dpLiquidOnly) and massFlux in
// kg/(m^2 s). It returns InvalidInputError "x" (outside [0,1]), "dp_liquid_only",
// "dp_gas_only", "mass_flux" in this order, and NoValueError for a nonfinite
// result. It returns 1 when x is 0 or the gradients are equal.
func ChisholmBMultiplier[T Float](x T, dpLiquidOnly T, dpGasOnly T, massFlux T) (T, error) {
	if err := checkFraction("x", x, false); err != nil {
		return 0, err
	}
	for _, in := range []struct {
		name string
		v    T
	}{{"dp_liquid_only", dpLiquidOnly}, {"dp_gas_only", dpGasOnly}, {"mass_flux", massFlux}} {
		if err := checkPositive(in.name, in.v); err != nil {
			return 0, err
		}
	}
	if x == 0 || dpLiquidOnly == dpGasOnly {
		return 1, nil
	}
	gamma := sqrt(dpGasOnly) / sqrt(dpLiquidOnly)
	if _, err := finiteValue(gamma); err != nil {
		return 0, err
	}
	b, err := ChisholmBCoefficient(gamma, massFlux)
	if err != nil {
		return 0, err
	}
	inner := T(b*powf(T(x*(1-x)), 0.875)) + powf(x, 1.75)
	return finiteValue(1 + T(T(gamma*gamma-1)*inner))
}

// ChisholmBGradient returns ChisholmBMultiplier * dpLiquidOnly, in the unit of
// dpLiquidOnly. The checks and errors are those of ChisholmBMultiplier, and
// NoValueError also covers a nonfinite product.
func ChisholmBGradient[T Float](x T, dpLiquidOnly T, dpGasOnly T, massFlux T) (T, error) {
	m, err := ChisholmBMultiplier(x, dpLiquidOnly, dpGasOnly, massFlux)
	if err != nil {
		return 0, err
	}
	return finiteValue(T(m * dpLiquidOnly))
}
