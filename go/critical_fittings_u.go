package fluidtwophase

import "math"

// leungRatioSlope is dr/dw of the Leung ratio by the implicit function rule on
// F(r, w) = r^2 + (w^2 - 2 w)(1 - r)^2 + 2 w^2 ln r + 2 w^2 (1 - r) = 0: -F_w / F_r.
func leungRatioSlope(w, r float64) float64 {
	s := 1.0 - r
	fr := 2.0*r - 2.0*(w*w-2.0*w)*s + 2.0*w*w/r - 2.0*w*w
	fw := (2.0*w-2.0)*s*s + 4.0*w*math.Log(r) + 4.0*w*s
	return -fw / fr
}

func leungRatioOrNaN(w float64) float64 {
	r, err := CriticalPressureRatioLeung(w)
	if err != nil {
		return math.NaN()
	}
	return r
}

func criticalPressureRatioLeungU[T Float]() ufunc[T] {
	return ufunc[T]{
		names: []string{"w"},
		plain: func(v []T) (T, error) { return CriticalPressureRatioLeung(v[0]) },
		grad: func(a []float64) []float64 {
			return []float64{leungRatioSlope(a[0], leungRatioOrNaN(a[0]))}
		},
	}
}

// CriticalPressureRatioLeungU is CriticalPressureRatioLeung with a Measured input. The slope is the
// implicit derivative of the equation that the ratio solves.
func CriticalPressureRatioLeungU[T Float](w Measured[T]) (Result[T], error) {
	return criticalPressureRatioLeungU[T]().run([]Measured[T]{w}, nil, false)
}

// CriticalPressureRatioLeungPropagate is the slice form with a correlation matrix and full gradient.
func CriticalPressureRatioLeungPropagate[T Float](values, stdDevs []T, corr [][]float64) (Result[T], error) {
	return criticalPressureRatioLeungU[T]().propagate(values, stdDevs, corr)
}

func criticalMassFluxLeungU[T Float]() ufunc[T] {
	return ufunc[T]{
		names: []string{"w", "p0", "rho0"},
		plain: func(v []T) (T, error) { return CriticalMassFluxLeung(v[0], v[1], v[2]) },
		grad: func(a []float64) []float64 {
			w, p0, rho0 := a[0], a[1], a[2]
			r := leungRatioOrNaN(w)
			s := math.Sqrt(p0 * rho0 / w)
			return []float64{leungRatioSlope(w, r)*s - r*s/(2.0*w), r * s / (2.0 * p0), r * s / (2.0 * rho0)}
		},
	}
}

// CriticalMassFluxLeungU is CriticalMassFluxLeung with a Measured for each input.
func CriticalMassFluxLeungU[T Float](w, p0, rho0 Measured[T]) (Result[T], error) {
	return criticalMassFluxLeungU[T]().run([]Measured[T]{w, p0, rho0}, nil, false)
}

// CriticalMassFluxLeungPropagate is the slice form with a correlation matrix and full gradient.
func CriticalMassFluxLeungPropagate[T Float](values, stdDevs []T, corr [][]float64) (Result[T], error) {
	return criticalMassFluxLeungU[T]().propagate(values, stdDevs, corr)
}

func densityPairMeta(names []string, a []float64) Meta {
	return Meta{Names: names, Lo: []float64{a[1], 0}, Hi: []float64{math.Inf(1), a[0]}}
}

func criticalSlipRatioFauskeU[T Float]() ufunc[T] {
	names := []string{"rho_liquid", "rho_gas"}
	return ufunc[T]{
		names: names,
		meta:  func(a []float64) Meta { return densityPairMeta(names, a) },
		plain: func(v []T) (T, error) { return CriticalSlipRatioFauske(v[0], v[1]) },
		grad: func(a []float64) []float64 {
			s := math.Sqrt(a[0] / a[1])
			return []float64{s / (2.0 * a[0]), -s / (2.0 * a[1])}
		},
	}
}

// CriticalSlipRatioFauskeU is CriticalSlipRatioFauske with a Measured for each input.
func CriticalSlipRatioFauskeU[T Float](rhoLiquid, rhoGas Measured[T]) (Result[T], error) {
	return criticalSlipRatioFauskeU[T]().run([]Measured[T]{rhoLiquid, rhoGas}, nil, false)
}

// CriticalSlipRatioFauskePropagate is the slice form with a correlation matrix and full gradient.
func CriticalSlipRatioFauskePropagate[T Float](values, stdDevs []T, corr [][]float64) (Result[T], error) {
	return criticalSlipRatioFauskeU[T]().propagate(values, stdDevs, corr)
}

func criticalSlipRatioMoodyU[T Float]() ufunc[T] {
	names := []string{"rho_liquid", "rho_gas"}
	return ufunc[T]{
		names: names,
		meta:  func(a []float64) Meta { return densityPairMeta(names, a) },
		plain: func(v []T) (T, error) { return CriticalSlipRatioMoody(v[0], v[1]) },
		grad: func(a []float64) []float64 {
			s := math.Pow(a[0]/a[1], 1.0/3.0)
			return []float64{s / (3.0 * a[0]), -s / (3.0 * a[1])}
		},
	}
}

// CriticalSlipRatioMoodyU is CriticalSlipRatioMoody with a Measured for each input.
func CriticalSlipRatioMoodyU[T Float](rhoLiquid, rhoGas Measured[T]) (Result[T], error) {
	return criticalSlipRatioMoodyU[T]().run([]Measured[T]{rhoLiquid, rhoGas}, nil, false)
}

// CriticalSlipRatioMoodyPropagate is the slice form with a correlation matrix and full gradient.
func CriticalSlipRatioMoodyPropagate[T Float](values, stdDevs []T, corr [][]float64) (Result[T], error) {
	return criticalSlipRatioMoodyU[T]().propagate(values, stdDevs, corr)
}

func fittingMultiplierHomogeneousU[T Float]() ufunc[T] {
	names := []string{"x", "rho_liquid", "rho_gas"}
	return ufunc[T]{
		names: names,
		meta: func(a []float64) Meta {
			return Meta{Names: names, Lo: []float64{0, a[2], 0}, Hi: []float64{1, math.Inf(1), a[1]}}
		},
		plain: func(v []T) (T, error) { return FittingMultiplierHomogeneous(v[0], v[1], v[2]) },
		grad: func(a []float64) []float64 {
			x, rl, rg := a[0], a[1], a[2]
			return []float64{rl/rg - 1.0, x / rg, -x * rl / (rg * rg)}
		},
	}
}

// FittingMultiplierHomogeneousU is FittingMultiplierHomogeneous with a Measured for each input.
func FittingMultiplierHomogeneousU[T Float](x, rhoLiquid, rhoGas Measured[T]) (Result[T], error) {
	return fittingMultiplierHomogeneousU[T]().run([]Measured[T]{x, rhoLiquid, rhoGas}, nil, false)
}

// FittingMultiplierHomogeneousPropagate is the slice form with a correlation matrix and full gradient.
func FittingMultiplierHomogeneousPropagate[T Float](values, stdDevs []T, corr [][]float64) (Result[T], error) {
	return fittingMultiplierHomogeneousU[T]().propagate(values, stdDevs, corr)
}

func fittingMultiplierChisholmU[T Float]() ufunc[T] {
	names := []string{"x", "rho_liquid", "rho_gas", "b"}
	return ufunc[T]{
		names: names,
		meta: func(a []float64) Meta {
			inf := math.Inf(1)
			return Meta{Names: names, Lo: []float64{0, a[2], 0, 0}, Hi: []float64{1, inf, a[1], inf}}
		},
		plain: func(v []T) (T, error) { return FittingMultiplierChisholm(v[0], v[1], v[2], v[3]) },
		grad: func(a []float64) []float64 {
			x, rl, rg, b := a[0], a[1], a[2], a[3]
			q := b*x*(1.0-x) + x*x
			r := rl / rg
			return []float64{(r - 1.0) * (b*(1.0-2.0*x) + 2.0*x), q / rg, -q * rl / (rg * rg), (r - 1.0) * x * (1.0 - x)}
		},
	}
}

// FittingMultiplierChisholmU is FittingMultiplierChisholm with a Measured for each input.
func FittingMultiplierChisholmU[T Float](x, rhoLiquid, rhoGas, b Measured[T]) (Result[T], error) {
	return fittingMultiplierChisholmU[T]().run([]Measured[T]{x, rhoLiquid, rhoGas, b}, nil, false)
}

// FittingMultiplierChisholmPropagate is the slice form with a correlation matrix and full gradient.
func FittingMultiplierChisholmPropagate[T Float](values, stdDevs []T, corr [][]float64) (Result[T], error) {
	return fittingMultiplierChisholmU[T]().propagate(values, stdDevs, corr)
}
