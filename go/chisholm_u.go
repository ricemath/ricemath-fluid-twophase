package fluidtwophase

import "math"

func martinelliParameterU[T Float]() ufunc[T] {
	return ufunc[T]{
		names: []string{"dp_liquid", "dp_gas"},
		plain: func(v []T) (T, error) { return MartinelliParameter(v[0], v[1]) },
		grad: func(a []float64) []float64 {
			r := math.Sqrt(a[0]) / math.Sqrt(a[1])
			return []float64{0.5 / (math.Sqrt(a[0]) * math.Sqrt(a[1])), -0.5 * r / a[1]}
		},
	}
}

// MartinelliParameterU is MartinelliParameter with a Measured for each input, in plain-call order.
func MartinelliParameterU[T Float](dpLiquid, dpGas Measured[T]) (Result[T], error) {
	return martinelliParameterU[T]().run([]Measured[T]{dpLiquid, dpGas}, nil, false)
}

// MartinelliParameterPropagate takes values and standard deviations as slices, an optional correlation
// matrix (nil is the identity), and returns the output with the full gradient.
func MartinelliParameterPropagate[T Float](values, stdDevs []T, corr [][]float64) (Result[T], error) {
	return martinelliParameterU[T]().propagate(values, stdDevs, corr)
}

func chisholmLiquidMultiplierU[T Float]() ufunc[T] {
	return ufunc[T]{
		names: []string{"martinelli", "c"},
		plain: func(v []T) (T, error) { return ChisholmLiquidMultiplier(v[0], v[1]) },
		grad: func(a []float64) []float64 {
			r := 1.0 / a[0]
			return []float64{-(a[1] + 2.0*r) * r * r, r}
		},
	}
}

// ChisholmLiquidMultiplierU is ChisholmLiquidMultiplier with a Measured for each input.
func ChisholmLiquidMultiplierU[T Float](martinelli, c Measured[T]) (Result[T], error) {
	return chisholmLiquidMultiplierU[T]().run([]Measured[T]{martinelli, c}, nil, false)
}

// ChisholmLiquidMultiplierPropagate is the slice form with a correlation matrix and full gradient.
func ChisholmLiquidMultiplierPropagate[T Float](values, stdDevs []T, corr [][]float64) (Result[T], error) {
	return chisholmLiquidMultiplierU[T]().propagate(values, stdDevs, corr)
}

func chisholmGasMultiplierU[T Float]() ufunc[T] {
	return ufunc[T]{
		names: []string{"martinelli", "c"},
		plain: func(v []T) (T, error) { return ChisholmGasMultiplier(v[0], v[1]) },
		grad:  func(a []float64) []float64 { return []float64{a[1] + 2.0*a[0], a[0]} },
	}
}

// ChisholmGasMultiplierU is ChisholmGasMultiplier with a Measured for each input.
func ChisholmGasMultiplierU[T Float](martinelli, c Measured[T]) (Result[T], error) {
	return chisholmGasMultiplierU[T]().run([]Measured[T]{martinelli, c}, nil, false)
}

// ChisholmGasMultiplierPropagate is the slice form with a correlation matrix and full gradient.
func ChisholmGasMultiplierPropagate[T Float](values, stdDevs []T, corr [][]float64) (Result[T], error) {
	return chisholmGasMultiplierU[T]().propagate(values, stdDevs, corr)
}

func lockhartMartinelliGradientU[T Float]() ufunc[T] {
	return ufunc[T]{
		names: []string{"dp_liquid", "dp_gas", "c"},
		plain: func(v []T) (T, error) { return LockhartMartinelliGradient(v[0], v[1], v[2]) },
		grad: func(a []float64) []float64 {
			sl, sg := math.Sqrt(a[0]), math.Sqrt(a[1])
			return []float64{1.0 + a[2]*sg/(2.0*sl), 1.0 + a[2]*sl/(2.0*sg), sl * sg}
		},
	}
}

// LockhartMartinelliGradientU is LockhartMartinelliGradient with a Measured for each input.
func LockhartMartinelliGradientU[T Float](dpLiquid, dpGas, c Measured[T]) (Result[T], error) {
	return lockhartMartinelliGradientU[T]().run([]Measured[T]{dpLiquid, dpGas, c}, nil, false)
}

// LockhartMartinelliGradientPropagate is the slice form with a correlation matrix and full gradient.
func LockhartMartinelliGradientPropagate[T Float](values, stdDevs []T, corr [][]float64) (Result[T], error) {
	return lockhartMartinelliGradientU[T]().propagate(values, stdDevs, corr)
}
