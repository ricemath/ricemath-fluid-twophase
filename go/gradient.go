package fluidtwophase

import "math"

// FrictionGradient returns darcyF*massFlux*(massFlux/density)/(2*diameter), in Pa/m
// for SI inputs. InvalidInputError checks finite darcy_f > 0, mass_flux >= 0,
// diameter > 0, density > 0 in that order. NoValueError means a nonfinite result.
func FrictionGradient[T Float](darcyF T, massFlux T, diameter T, density T) (T, error) {
	if err := firstErr(checkPositive("darcy_f", darcyF), checkNonNegative("mass_flux", massFlux),
		checkPositive("diameter", diameter), checkPositive("density", density)); err != nil {
		return 0, err
	}
	return finiteValue(T(T(darcyF*massFlux)*(massFlux/density)) / T(2*diameter))
}

// MullerSteinhagenHeckGradient returns (a+2*(b-a)*x)*cbrt(1-x)+b*x^3 in Pa/m,
// where a and b are the whole-flow liquid-only and gas-only gradients in Pa/m.
// InvalidInputError checks finite x in [0,1], dp_liquid_only >= 0, then
// dp_gas_only >= 0. NoValueError means a nonfinite result.
func MullerSteinhagenHeckGradient[T Float](x T, dpLiquidOnly T, dpGasOnly T) (T, error) {
	if err := firstErr(checkFraction("x", x, false), checkNonNegative("dp_liquid_only", dpLiquidOnly),
		checkNonNegative("dp_gas_only", dpGasOnly)); err != nil {
		return 0, err
	}
	a, b := dpLiquidOnly, dpGasOnly
	base := a + T(T(2*(b-a))*x)
	return finiteValue(T(base*cbrt(1-x)) + T(b*T(T(x*x)*x)))
}

// GronnerudMultiplier returns the dimensionless 1+f*(x+4*(x^1.8-x^10*sqrt(f)))*(r-1),
// where r=(rhoLiquid/rhoGas)/(muLiquid/muGas)^0.25, Fr=(massFlux/rhoLiquid)^2/(g*diameter),
// and f=1 for Fr>=1, otherwise Fr^0.3+0.0055*log(1/Fr)^2. Use SI inputs.
// InvalidInputError checks finite x in [0,1], mass_flux > 0, diameter > 0, then g > 0.
// NoValueError means a nonfinite result.
func GronnerudMultiplier[T Float](x T, phases Phases[T], massFlux T, diameter T, g T) (T, error) {
	if err := firstErr(checkFraction("x", x, false), checkPositive("mass_flux", massFlux),
		checkPositive("diameter", diameter), checkPositive("g", g)); err != nil {
		return 0, err
	}
	velocity := massFlux / phases.RhoLiquid()
	froude := T(velocity*velocity) / T(g*diameter)
	factor := gronnerudFactor(froude)
	dpFr := factor * (x + T(4*(powf(x, T(1.8))-T(powf(x, T(10))*sqrt(factor)))))
	ratio := (phases.RhoLiquid() / phases.RhoGas()) / powf(phases.MuLiquid()/phases.MuGas(), T(0.25))
	return finiteValue(1 + T(dpFr*(ratio-1)))
}

func gronnerudFactor[T Float](froude T) T {
	if froude >= 1 {
		return 1
	}
	logarithm := T(math.Log(float64(T(1) / froude)))
	return powf(froude, T(0.3)) + T(T(T(0.0055)*logarithm)*logarithm)
}

// GronnerudGradient returns GronnerudMultiplier*dpLiquidOnly in Pa/m when
// dpLiquidOnly is in Pa/m. InvalidInputError checks finite x in [0,1],
// dp_liquid_only >= 0, mass_flux > 0, diameter > 0, then g > 0.
// NoValueError means a nonfinite multiplier or result.
func GronnerudGradient[T Float](x T, phases Phases[T], dpLiquidOnly T, massFlux T, diameter T, g T) (T, error) {
	if err := firstErr(checkFraction("x", x, false), checkNonNegative("dp_liquid_only", dpLiquidOnly)); err != nil {
		return 0, err
	}
	phi, err := GronnerudMultiplier(x, phases, massFlux, diameter, g)
	if err != nil {
		return 0, err
	}
	return finiteValue(phi * dpLiquidOnly)
}
