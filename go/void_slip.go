package fluidtwophase

// ZiviVoidFraction returns the dimensionless slip fraction with S=cbrt(rhoLiquid/rhoGas).
// Densities use kg/m^3. InvalidInputError checks finite x in [0,1], then positive
// finite computed slip, including overflow of the density ratio.
func ZiviVoidFraction[T Float](x T, phases Phases[T]) (T, error) {
	if err := checkFraction("x", x, false); err != nil {
		return 0, err
	}
	return SlipVoidFraction(x, phases, cbrt(phases.RhoLiquid()/phases.RhoGas()))
}

// ChisholmVoidFraction returns the dimensionless slip fraction with
// S=sqrt(1+x*(rhoLiquid/rhoGas-1)); densities use kg/m^3. InvalidInputError checks
// finite x in [0,1], then positive finite computed slip.
func ChisholmVoidFraction[T Float](x T, phases Phases[T]) (T, error) {
	if err := checkFraction("x", x, false); err != nil {
		return 0, err
	}
	slip := sqrt(1 + T(x*(phases.RhoLiquid()/phases.RhoGas()-1)))
	return SlipVoidFraction(x, phases, slip)
}

// SmithVoidFraction returns the dimensionless slip fraction with k=0.4,
// q=k*(1-x), S=k+(1-k)*sqrt((x*rhoLiquid/rhoGas+q)/(x+q)). Densities use kg/m^3.
// InvalidInputError checks finite x in [0,1], then positive finite computed slip.
func SmithVoidFraction[T Float](x T, phases Phases[T]) (T, error) {
	if err := checkFraction("x", x, false); err != nil {
		return 0, err
	}
	r := phases.RhoLiquid() / phases.RhoGas()
	k := T(0.4)
	q := k * (1 - x)
	slip := k + T((1-k)*sqrt((T(x*r)+q)/(x+q)))
	return SlipVoidFraction(x, phases, slip)
}

// ArmandVoidFraction returns 0.833 times the dimensionless homogeneous fraction.
// Densities use kg/m^3. InvalidInputError checks finite x in [0,1].
func ArmandVoidFraction[T Float](x T, phases Phases[T]) (T, error) {
	if err := checkFraction("x", x, false); err != nil {
		return 0, err
	}
	alpha, err := HomogeneousVoidFraction(x, phases)
	if err != nil {
		return 0, err
	}
	return T(0.833) * alpha, nil
}

// LockhartMartinelliVoidFraction returns dimensionless 1/(1+0.28*Xtt^0.71), where
// Xtt=((1-x)/x)^0.9*sqrt(rhoGas/rhoLiquid)*(muLiquid/muGas)^0.1. SI units: density
// kg/m^3, viscosity Pa s. InvalidInputError checks finite x in [0,1].
func LockhartMartinelliVoidFraction[T Float](x T, phases Phases[T]) (T, error) {
	if err := checkFraction("x", x, false); err != nil {
		return 0, err
	}
	xtt := T(powf((1-x)/x, T(0.9))*sqrt(phases.RhoGas()/phases.RhoLiquid())) * powf(phases.MuLiquid()/phases.MuGas(), T(0.1))
	return 1 / (1 + T(T(0.28)*powf(xtt, T(0.71)))), nil
}

// FauskeVoidFraction returns the dimensionless slip fraction with S=sqrt(rhoLiquid/rhoGas).
// Densities use kg/m^3. InvalidInputError checks finite x in [0,1], then positive
// finite computed slip.
func FauskeVoidFraction[T Float](x T, phases Phases[T]) (T, error) {
	if err := checkFraction("x", x, false); err != nil {
		return 0, err
	}
	return SlipVoidFraction(x, phases, sqrt(phases.RhoLiquid()/phases.RhoGas()))
}

// HuqLothVoidFraction returns dimensionless (2*r-1+s)*x*lift/(2*r*(s+1)), with
// r=rhoLiquid/rhoGas, s=sqrt(1+4*x*(1-x)*(r-1)), lift=4*(1-x)*(r-1)/(s+1)+2.
// Densities use kg/m^3. InvalidInputError checks finite x in [0,1]; NoValueError
// reports a nonfinite result.
func HuqLothVoidFraction[T Float](x T, phases Phases[T]) (T, error) {
	if err := checkFraction("x", x, false); err != nil {
		return 0, err
	}
	r := phases.RhoLiquid() / phases.RhoGas()
	s := sqrt(1 + T(T(T(4*x)*(1-x))*(r-1)))
	lift := T(T(4*(1-x))*(r-1))/(s+1) + 2
	alpha := T(T(T(2*r)-1+s)*x) * lift / (T(2*r) * (s + 1))
	return finiteValue(alpha)
}

// BaroczyVoidFraction returns dimensionless 1/(1+((1-x)/x)^0.74*
// (rhoGas/rhoLiquid)^0.65*(muLiquid/muGas)^0.13). SI units: density kg/m^3,
// viscosity Pa s. InvalidInputError checks finite x in [0,1]; NoValueError
// reports a nonfinite result.
func BaroczyVoidFraction[T Float](x T, phases Phases[T]) (T, error) {
	if err := checkFraction("x", x, false); err != nil {
		return 0, err
	}
	v := T(powf((1-x)/x, T(0.74))*powf(phases.RhoGas()/phases.RhoLiquid(), T(0.65))) * powf(phases.MuLiquid()/phases.MuGas(), T(0.13))
	return finiteValue(1 / (1 + v))
}
