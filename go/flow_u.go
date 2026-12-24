package fluidtwophase

import "math"

// withPhases checks the four phase values in v[0:4] as NewPhases does and calls f.
func withPhases[T Float](v []T, f func(Phases[T]) (T, error)) (T, error) {
	p, err := NewPhases(v[0], v[1], v[2], v[3])
	if err != nil {
		return 0, err
	}
	return f(p)
}

var driftFluxQualityNames = cat([]string{"alpha"}, phaseNames, []string{"mass_flux", "c0", "drift_velocity"})

func driftFluxQualityU[T Float]() ufunc[T] {
	return ufunc[T]{
		names: driftFluxQualityNames,
		meta: func(a []float64) Meta {
			return rangeMeta(driftFluxQualityNames, a, []int{1}, []int{0}, map[int]float64{6: 1})
		},
		plain: func(v []T) (T, error) {
			return withPhases(v[1:5], func(p Phases[T]) (T, error) { return DriftFluxQuality(v[0], p, v[5], v[6], v[7]) })
		},
		grad: func(a []float64) []float64 {
			alpha, rhoL, rhoG, massFlux, c0, dv := a[0], a[1], a[2], a[5], a[6], a[7]
			q := rhoG / rhoL
			p := 1.0 - q
			d := rhoG * dv / massFlux
			den := 1.0 - alpha*c0*p
			x := alpha * (c0*q + d) / den
			dqL := -rhoG / (rhoL * rhoL)
			dqG := 1.0 / rhoL
			return []float64{
				(c0*q + d) / (den * den),
				alpha*c0*dqL/den - x*alpha*c0*dqL/den,
				alpha*(c0*dqG+dv/massFlux)/den - x*alpha*c0*dqG/den,
				0, 0,
				-alpha * d / (massFlux * den),
				alpha*q/den + x*alpha*p/den,
				alpha * rhoG / (massFlux * den),
			}
		},
	}
}

// DriftFluxQualityU is DriftFluxQuality with a Measured for each real input in plain-call order.
func DriftFluxQualityU[T Float](alpha Measured[T], phases MeasuredPhases[T], massFlux, c0, driftVelocity Measured[T]) (Result[T], error) {
	return driftFluxQualityU[T]().run(cat([]Measured[T]{alpha}, phases.parts(), []Measured[T]{massFlux, c0, driftVelocity}), nil, false)
}

// DriftFluxQualityPropagate takes the 8 values and standard deviations (phases flattened) and a correlation matrix.
func DriftFluxQualityPropagate[T Float](values, stdDevs []T, corr [][]float64) (Result[T], error) {
	return driftFluxQualityU[T]().propagate(values, stdDevs, corr)
}

var superficialNames = cat([]string{"x"}, phaseNames, []string{"mass_flux"})

func superficialU[T Float](f func(T, Phases[T], T) (T, error), grad func(a []float64) []float64) ufunc[T] {
	return ufunc[T]{
		names: superficialNames,
		meta:  func(a []float64) Meta { return rangeMeta(superficialNames, a, []int{1}, []int{0}, nil) },
		plain: func(v []T) (T, error) {
			return withPhases(v[1:5], func(p Phases[T]) (T, error) { return f(v[0], p, v[5]) })
		},
		grad: grad,
	}
}

func totalSuperficialVelocityU[T Float]() ufunc[T] {
	return superficialU(TotalSuperficialVelocity[T], func(a []float64) []float64 {
		x, rl, rg, g := a[0], a[1], a[2], a[5]
		return []float64{g/rg - g/rl, -g * (1.0 - x) / (rl * rl), -g * x / (rg * rg), 0, 0, x/rg + (1.0-x)/rl}
	})
}

func superficialGasVelocityU[T Float]() ufunc[T] {
	return superficialU(SuperficialGasVelocity[T], func(a []float64) []float64 {
		x, rg, g := a[0], a[2], a[5]
		return []float64{g / rg, 0, -g * x / (rg * rg), 0, 0, x / rg}
	})
}

func superficialLiquidVelocityU[T Float]() ufunc[T] {
	return superficialU(SuperficialLiquidVelocity[T], func(a []float64) []float64 {
		x, rl, g := a[0], a[1], a[5]
		return []float64{-g / rl, -g * (1.0 - x) / (rl * rl), 0, 0, 0, (1.0 - x) / rl}
	})
}

// TotalSuperficialVelocityU is TotalSuperficialVelocity with a Measured for each real input.
func TotalSuperficialVelocityU[T Float](x Measured[T], phases MeasuredPhases[T], massFlux Measured[T]) (Result[T], error) {
	return totalSuperficialVelocityU[T]().run(cat([]Measured[T]{x}, phases.parts(), []Measured[T]{massFlux}), nil, false)
}

// TotalSuperficialVelocityPropagate takes the 6 values and standard deviations and a correlation matrix.
func TotalSuperficialVelocityPropagate[T Float](values, stdDevs []T, corr [][]float64) (Result[T], error) {
	return totalSuperficialVelocityU[T]().propagate(values, stdDevs, corr)
}

// SuperficialGasVelocityU is SuperficialGasVelocity with a Measured for each real input.
func SuperficialGasVelocityU[T Float](x Measured[T], phases MeasuredPhases[T], massFlux Measured[T]) (Result[T], error) {
	return superficialGasVelocityU[T]().run(cat([]Measured[T]{x}, phases.parts(), []Measured[T]{massFlux}), nil, false)
}

// SuperficialGasVelocityPropagate takes the 6 values and standard deviations and a correlation matrix.
func SuperficialGasVelocityPropagate[T Float](values, stdDevs []T, corr [][]float64) (Result[T], error) {
	return superficialGasVelocityU[T]().propagate(values, stdDevs, corr)
}

// SuperficialLiquidVelocityU is SuperficialLiquidVelocity with a Measured for each real input.
func SuperficialLiquidVelocityU[T Float](x Measured[T], phases MeasuredPhases[T], massFlux Measured[T]) (Result[T], error) {
	return superficialLiquidVelocityU[T]().run(cat([]Measured[T]{x}, phases.parts(), []Measured[T]{massFlux}), nil, false)
}

// SuperficialLiquidVelocityPropagate takes the 6 values and standard deviations and a correlation matrix.
func SuperficialLiquidVelocityPropagate[T Float](values, stdDevs []T, corr [][]float64) (Result[T], error) {
	return superficialLiquidVelocityU[T]().propagate(values, stdDevs, corr)
}

func equilibriumQualityU[T Float]() ufunc[T] {
	names := []string{"enthalpy", "h_liquid", "h_gas"}
	return ufunc[T]{
		names: names,
		meta: func(a []float64) Meta {
			m := rangeMeta(names, a, nil, nil, nil)
			inf := math.Inf(1)
			m.Lo = []float64{-inf, -inf, a[1]}
			m.Hi = []float64{inf, a[2], inf}
			return m
		},
		plain: func(v []T) (T, error) { return EquilibriumQuality(v[0], v[1], v[2]) },
		grad: func(a []float64) []float64 {
			span := a[2] - a[1]
			x := (a[0] - a[1]) / span
			return []float64{1.0 / span, (x - 1.0) / span, -x / span}
		},
	}
}

// EquilibriumQualityU is EquilibriumQuality with a Measured for each input.
func EquilibriumQualityU[T Float](enthalpy, hLiquid, hGas Measured[T]) (Result[T], error) {
	return equilibriumQualityU[T]().run([]Measured[T]{enthalpy, hLiquid, hGas}, nil, false)
}

// EquilibriumQualityPropagate takes the 3 values and standard deviations and a correlation matrix.
func EquilibriumQualityPropagate[T Float](values, stdDevs []T, corr [][]float64) (Result[T], error) {
	return equilibriumQualityU[T]().propagate(values, stdDevs, corr)
}

var slipQualityNames = cat([]string{"alpha"}, phaseNames, []string{"slip"})

func slipQualityU[T Float]() ufunc[T] {
	return ufunc[T]{
		names: slipQualityNames,
		meta:  func(a []float64) Meta { return rangeMeta(slipQualityNames, a, []int{1}, []int{0}, nil) },
		plain: func(v []T) (T, error) {
			return withPhases(v[1:5], func(p Phases[T]) (T, error) { return SlipQuality(v[0], p, v[5]) })
		},
		grad: func(a []float64) []float64 {
			alpha, rl, rg, slip := a[0], a[1], a[2], a[5]
			aGas := alpha * slip * rg
			bLiq := (1.0 - alpha) * rl
			sum := aGas + bLiq
			s2 := sum * sum
			return []float64{
				(slip*rg*bLiq + aGas*rl) / s2,
				-aGas * (1.0 - alpha) / s2,
				alpha * slip * bLiq / s2,
				0, 0,
				alpha * rg * bLiq / s2,
			}
		},
	}
}

// SlipQualityU is SlipQuality with a Measured for each real input.
func SlipQualityU[T Float](alpha Measured[T], phases MeasuredPhases[T], slip Measured[T]) (Result[T], error) {
	return slipQualityU[T]().run(cat([]Measured[T]{alpha}, phases.parts(), []Measured[T]{slip}), nil, false)
}

// SlipQualityPropagate takes the 6 values and standard deviations and a correlation matrix.
func SlipQualityPropagate[T Float](values, stdDevs []T, corr [][]float64) (Result[T], error) {
	return slipQualityU[T]().propagate(values, stdDevs, corr)
}

var slipRatioNames = cat([]string{"x", "alpha"}, phaseNames)

func slipRatioU[T Float]() ufunc[T] {
	return ufunc[T]{
		names: slipRatioNames,
		meta:  func(a []float64) Meta { return rangeMeta(slipRatioNames, a, []int{2}, []int{0, 1}, nil) },
		plain: func(v []T) (T, error) {
			return withPhases(v[2:6], func(p Phases[T]) (T, error) { return SlipRatio(v[0], v[1], p) })
		},
		grad: func(a []float64) []float64 {
			x, alpha, rl, rg := a[0], a[1], a[2], a[3]
			s := x * (1.0 - alpha) / ((1.0 - x) * alpha) * (rl / rg)
			return []float64{s / (x * (1.0 - x)), -s / (alpha * (1.0 - alpha)), s / rl, -s / rg, 0, 0}
		},
	}
}

// SlipRatioU is SlipRatio with a Measured for each real input.
func SlipRatioU[T Float](x, alpha Measured[T], phases MeasuredPhases[T]) (Result[T], error) {
	return slipRatioU[T]().run(cat([]Measured[T]{x, alpha}, phases.parts()), nil, false)
}

// SlipRatioPropagate takes the 6 values and standard deviations and a correlation matrix.
func SlipRatioPropagate[T Float](values, stdDevs []T, corr [][]float64) (Result[T], error) {
	return slipRatioU[T]().propagate(values, stdDevs, corr)
}
