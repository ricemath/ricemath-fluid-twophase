package fluidtwophase

import "math"

var basicNames = cat([]string{"x"}, phaseNames)

func basicU[T Float](f func(T, Phases[T]) (T, error), grad func(a []float64) []float64) ufunc[T] {
	return ufunc[T]{
		names: basicNames,
		meta:  func(a []float64) Meta { return rangeMeta(basicNames, a, []int{1}, []int{0}, nil) },
		plain: func(v []T) (T, error) {
			return usePhases(v[1:5], func(p Phases[T]) (T, error) { return f(v[0], p) })
		},
		grad: grad,
	}
}

func slipVoidFractionU[T Float]() ufunc[T] {
	names := cat(basicNames, []string{"slip"})
	return ufunc[T]{
		names: names,
		meta:  func(a []float64) Meta { return rangeMeta(names, a, []int{1}, []int{0}, map[int]float64{5: 0}) },
		plain: func(v []T) (T, error) {
			return usePhases(v[1:5], func(p Phases[T]) (T, error) { return SlipVoidFraction(v[0], p, v[5]) })
		},
		grad: func(a []float64) []float64 {
			g := slipChain(a, a[5], [3]float64{})
			d := a[1]*a[0] + a[5]*(1.0-a[0])*a[2]
			return append(g, -a[1]*a[0]*(1.0-a[0])*a[2]/(d*d))
		},
	}
}

func homogeneousVoidFractionU[T Float]() ufunc[T] {
	return basicU(HomogeneousVoidFraction[T], func(a []float64) []float64 {
		return slipChain(a, 1.0, [3]float64{})
	})
}

// ratioMean gives the partials of g / (x + (1-x) g/h) for g at index ig and h at index ih.
func ratioMean(a []float64, ig, ih int) []float64 {
	x, g, h := a[0], a[ig], a[ih]
	w := 1.0 - x
	den := x + w*(g/h)
	out := make([]float64, 5)
	out[0] = -g * (1.0 - g/h) / (den * den)
	out[ig] = 1.0/den - g*(w/h)/(den*den)
	out[ih] = w * g * g / (h * h * den * den)
	return out
}

func homogeneousDensityU[T Float]() ufunc[T] {
	return basicU(HomogeneousDensity[T], func(a []float64) []float64 { return ratioMean(a, 2, 1) })
}

func mcadamsViscosityU[T Float]() ufunc[T] {
	return basicU(McadamsViscosity[T], func(a []float64) []float64 { return ratioMean(a, 4, 3) })
}

func lockhartMartinelliXttU[T Float]() ufunc[T] {
	return ufunc[T]{
		names: basicNames,
		meta:  func(a []float64) Meta { return rangeMeta(basicNames, a, []int{1}, []int{0}, nil) },
		plain: func(v []T) (T, error) {
			return usePhases(v[1:5], func(p Phases[T]) (T, error) { return LockhartMartinelliXtt(v[0], p) })
		},
		gradF: func(a []float64, y float64) []float64 {
			x := a[0]
			if x <= 0.0 || x >= 1.0 || math.IsNaN(y) || math.IsInf(y, 0) {
				return []float64{math.Inf(1), 0, 0, 0, 0}
			}
			return []float64{-0.9 * y / (x * (1.0 - x)), -y / (2.0 * a[1]), y / (2.0 * a[2]), 0.1 * y / a[3], -0.1 * y / a[4]}
		},
	}
}

// SlipVoidFractionU is SlipVoidFraction with a Measured for each real input in plain-call order.
func SlipVoidFractionU[T Float](x Measured[T], phases MeasuredPhases[T], slip Measured[T]) (Result[T], error) {
	return slipVoidFractionU[T]().run(cat([]Measured[T]{x}, phases.parts(), []Measured[T]{slip}), nil, false)
}

// SlipVoidFractionPropagate takes the 6 values and standard deviations (phases flattened) and a correlation matrix.
func SlipVoidFractionPropagate[T Float](values, stdDevs []T, corr [][]float64) (Result[T], error) {
	return slipVoidFractionU[T]().propagate(values, stdDevs, corr)
}

// HomogeneousVoidFractionU is HomogeneousVoidFraction with a Measured for each real input.
func HomogeneousVoidFractionU[T Float](x Measured[T], phases MeasuredPhases[T]) (Result[T], error) {
	return homogeneousVoidFractionU[T]().run(cat([]Measured[T]{x}, phases.parts()), nil, false)
}

// HomogeneousVoidFractionPropagate takes the 5 values and standard deviations and a correlation matrix.
func HomogeneousVoidFractionPropagate[T Float](values, stdDevs []T, corr [][]float64) (Result[T], error) {
	return homogeneousVoidFractionU[T]().propagate(values, stdDevs, corr)
}

// HomogeneousDensityU is HomogeneousDensity with a Measured for each real input.
func HomogeneousDensityU[T Float](x Measured[T], phases MeasuredPhases[T]) (Result[T], error) {
	return homogeneousDensityU[T]().run(cat([]Measured[T]{x}, phases.parts()), nil, false)
}

// HomogeneousDensityPropagate takes the 5 values and standard deviations and a correlation matrix.
func HomogeneousDensityPropagate[T Float](values, stdDevs []T, corr [][]float64) (Result[T], error) {
	return homogeneousDensityU[T]().propagate(values, stdDevs, corr)
}

// McadamsViscosityU is McadamsViscosity with a Measured for each real input.
func McadamsViscosityU[T Float](x Measured[T], phases MeasuredPhases[T]) (Result[T], error) {
	return mcadamsViscosityU[T]().run(cat([]Measured[T]{x}, phases.parts()), nil, false)
}

// McadamsViscosityPropagate takes the 5 values and standard deviations and a correlation matrix.
func McadamsViscosityPropagate[T Float](values, stdDevs []T, corr [][]float64) (Result[T], error) {
	return mcadamsViscosityU[T]().propagate(values, stdDevs, corr)
}

// LockhartMartinelliXttU is LockhartMartinelliXtt with a Measured for each real input.
func LockhartMartinelliXttU[T Float](x Measured[T], phases MeasuredPhases[T]) (Result[T], error) {
	return lockhartMartinelliXttU[T]().run(cat([]Measured[T]{x}, phases.parts()), nil, false)
}

// LockhartMartinelliXttPropagate takes the 5 values and standard deviations and a correlation matrix.
func LockhartMartinelliXttPropagate[T Float](values, stdDevs []T, corr [][]float64) (Result[T], error) {
	return lockhartMartinelliXttU[T]().propagate(values, stdDevs, corr)
}
