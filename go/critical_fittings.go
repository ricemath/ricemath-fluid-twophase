package fluidtwophase

import "math"

func checkDensities[T Float](rhoLiquid, rhoGas T) error {
	if err := firstErr(checkPositive("rho_liquid", rhoLiquid), checkPositive("rho_gas", rhoGas)); err != nil {
		return err
	}
	if rhoLiquid < rhoGas {
		return &InvalidInputError{Name: "rho_gas", Reason: "must not exceed rho_liquid"}
	}
	return nil
}

// CriticalPressureRatioLeung returns the Leung omega critical pressure ratio, dimensionless,
// the root in (0,1) of r^2 + (w^2-2w)(1-r)^2 + 2w^2 ln r + 2w^2(1-r) = 0, found by bisection,
// for the omega parameter w above 0. It returns InvalidInputError "w" and NoValueError for a
// nonfinite result.
func CriticalPressureRatioLeung[T Float](w T) (T, error) {
	if err := checkPositive("w", w); err != nil {
		return 0, err
	}
	w2 := T(w * w)
	a := w2 - 2*w
	residual := func(r T) T {
		s := 1 - r
		return T(r*r) + T(a*T(s*s)) + T(T(2*w2)*T(math.Log(float64(r)))) + T(T(2*w2)*s)
	}
	lo, hi := T(0), T(1)
	for range 200 {
		mid := T(0.5) * (lo + hi)
		if mid <= lo || mid >= hi {
			break
		}
		if residual(mid) < 0 {
			lo = mid
		} else {
			hi = mid
		}
	}
	return finiteValue(T(0.5) * (lo + hi))
}

// CriticalMassFluxLeung returns the Leung omega critical mass flux in kg/(m^2 s):
// r*sqrt(p0*rho0/w), with r from CriticalPressureRatioLeung, for w above 0, stagnation
// pressure p0 in Pa and density rho0 in kg/m^3. It returns InvalidInputError "w", "p0", "rho0"
// and NoValueError for a nonfinite result.
func CriticalMassFluxLeung[T Float](w, p0, rho0 T) (T, error) {
	if err := firstErr(checkPositive("w", w), checkPositive("p0", p0), checkPositive("rho0", rho0)); err != nil {
		return 0, err
	}
	r, err := CriticalPressureRatioLeung(w)
	if err != nil {
		return 0, err
	}
	return finiteValue(T(r * sqrt(T(p0*rho0)/w)))
}

// CriticalSlipRatioFauske returns the Fauske critical slip ratio, dimensionless,
// (rhoLiquid/rhoGas)^(1/2), for densities in kg/m^3. It returns InvalidInputError
// "rho_liquid", "rho_gas" (also when above rho_liquid) and NoValueError for a nonfinite result.
func CriticalSlipRatioFauske[T Float](rhoLiquid, rhoGas T) (T, error) {
	if err := checkDensities(rhoLiquid, rhoGas); err != nil {
		return 0, err
	}
	return finiteValue(sqrt(rhoLiquid / rhoGas))
}

// CriticalSlipRatioMoody returns the Moody critical slip ratio, dimensionless,
// (rhoLiquid/rhoGas)^(1/3), for densities in kg/m^3. It returns InvalidInputError
// "rho_liquid", "rho_gas" (also when above rho_liquid) and NoValueError for a nonfinite result.
func CriticalSlipRatioMoody[T Float](rhoLiquid, rhoGas T) (T, error) {
	if err := checkDensities(rhoLiquid, rhoGas); err != nil {
		return 0, err
	}
	return finiteValue(powf(rhoLiquid/rhoGas, 1/fromF64[T](3)))
}

// FittingMultiplierHomogeneous returns the homogeneous two-phase fitting multiplier,
// dimensionless, 1+x*(rhoLiquid/rhoGas-1), for x in [0,1]. It returns InvalidInputError "x",
// "rho_liquid", "rho_gas" and NoValueError for a nonfinite result.
func FittingMultiplierHomogeneous[T Float](x, rhoLiquid, rhoGas T) (T, error) {
	if err := checkFraction("x", x, false); err != nil {
		return 0, err
	}
	if err := checkDensities(rhoLiquid, rhoGas); err != nil {
		return 0, err
	}
	return finiteValue(1 + T(x*(rhoLiquid/rhoGas-1)))
}

// FittingMultiplierChisholm returns the Chisholm B-form fitting multiplier, dimensionless,
// 1+(rhoLiquid/rhoGas-1)*(b*x*(1-x)+x^2), for x in [0,1] and b at least 0. It returns
// InvalidInputError "x", "rho_liquid", "rho_gas", "b" and NoValueError for a nonfinite result.
func FittingMultiplierChisholm[T Float](x, rhoLiquid, rhoGas, b T) (T, error) {
	if err := checkFraction("x", x, false); err != nil {
		return 0, err
	}
	if err := firstErr(checkDensities(rhoLiquid, rhoGas), checkBetween("b", b, 0, math.MaxFloat64)); err != nil {
		return 0, err
	}
	return finiteValue(1 + T(T(rhoLiquid/rhoGas-1)*(T(T(b*x)*(1-x))+T(x*x))))
}
