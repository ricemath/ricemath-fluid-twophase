package fluidtwophase

import "math"

var friedelNames = cat([]string{"x"}, phaseNames, []string{"sigma", "mass_flux", "diameter", "f_liquid_only", "f_gas_only", "g"})

func friedelGradient(a []float64) []float64 {
	x, rl, rg, ml, mg := a[0], a[1], a[2], a[3], a[4]
	sigma, G, D, fl, fg, g := a[5], a[6], a[7], a[8], a[9], a[10]
	w := 1.0 - x
	r := rl / rg
	ratio := fg / fl
	out := []float64{
		-2.0*w + 2.0*x*r*ratio,
		x * x * ratio / rg,
		-x * x * r * ratio / rg,
		0, 0, 0, 0, 0,
		-x * x * r * ratio / fl,
		x * x * r / fl,
		0,
	}
	f := math.Pow(x, 0.78) * math.Pow(w, 0.224)
	dmu := ml - mg
	h := math.Pow(r, 0.91) * math.Pow(mg/ml, 0.19) * math.Pow(dmu/ml, 0.7)
	if f == 0.0 || h == 0.0 {
		if f == 0.0 && h > 0.0 {
			if x == 0.0 {
				out[0] = math.Inf(1)
			} else {
				out[0] = math.Inf(-1)
			}
		}
		if h == 0.0 && f > 0.0 {
			out[3] = math.Inf(1)
			out[4] = math.Inf(-1)
		}
		return out
	}
	s := x + w*rg/rl
	rhoH := rg / s
	fr := G * G / (rhoH * rhoH * g * D)
	we := G * G * D / (rhoH * sigma)
	term := 3.24 * f * h / (math.Pow(fr, 0.045) * math.Pow(we, 0.035))
	lhX := -(1.0 - rg/rl) / s
	lhLiquid := (w * rg / (rl * rl)) / s
	lhGas := 1.0/rg - (w/rl)/s
	l := []float64{
		0.78/x - 0.224/w + 0.125*lhX,
		0.91/rl + 0.125*lhLiquid,
		-0.91/rg + 0.125*lhGas,
		-0.19/ml + 0.7*(1.0/dmu-1.0/ml),
		0.19/mg - 0.7/dmu,
		0.035 / sigma,
		-0.16 / G,
		0.01 / D,
		0.0,
		0.0,
		0.045 / g,
	}
	for i := range out {
		out[i] += term * l[i]
	}
	return out
}

func friedelMultiplierU[T Float]() ufunc[T] {
	return ufunc[T]{
		names: friedelNames,
		meta:  func(a []float64) Meta { return rangeMeta(friedelNames, a, []int{1}, []int{0}, nil) },
		plain: func(v []T) (T, error) {
			return withPhases(v[1:5], func(p Phases[T]) (T, error) {
				return FriedelMultiplier(v[0], p, v[5], v[6], v[7], v[8], v[9], v[10])
			})
		},
		grad: friedelGradient,
	}
}

// FriedelMultiplierU is FriedelMultiplier with a Measured for each real input in plain-call order.
func FriedelMultiplierU[T Float](x Measured[T], phases MeasuredPhases[T], sigma, massFlux, diameter, fLiquidOnly, fGasOnly, g Measured[T]) (Result[T], error) {
	return friedelMultiplierU[T]().run(cat([]Measured[T]{x}, phases.parts(), []Measured[T]{sigma, massFlux, diameter, fLiquidOnly, fGasOnly, g}), nil, false)
}

// FriedelMultiplierPropagate takes the 11 values and standard deviations and a correlation matrix.
func FriedelMultiplierPropagate[T Float](values, stdDevs []T, corr [][]float64) (Result[T], error) {
	return friedelMultiplierU[T]().propagate(values, stdDevs, corr)
}

func twoPhaseFroudeNumberU[T Float]() ufunc[T] {
	return ufunc[T]{
		names: []string{"mass_flux", "density", "diameter", "g"},
		plain: func(v []T) (T, error) { return TwoPhaseFroudeNumber(v[0], v[1], v[2], v[3]) },
		grad: func(a []float64) []float64 {
			G, rho, D, g := a[0], a[1], a[2], a[3]
			v := G / rho
			f := v * v / (g * D)
			return []float64{2.0 * G / (rho * rho * g * D), -2.0 * f / rho, -f / D, -f / g}
		},
	}
}

// TwoPhaseFroudeNumberU is TwoPhaseFroudeNumber with a Measured for each input.
func TwoPhaseFroudeNumberU[T Float](massFlux, density, diameter, g Measured[T]) (Result[T], error) {
	return twoPhaseFroudeNumberU[T]().run([]Measured[T]{massFlux, density, diameter, g}, nil, false)
}

// TwoPhaseFroudeNumberPropagate is the slice form with a correlation matrix and full gradient.
func TwoPhaseFroudeNumberPropagate[T Float](values, stdDevs []T, corr [][]float64) (Result[T], error) {
	return twoPhaseFroudeNumberU[T]().propagate(values, stdDevs, corr)
}

func twoPhaseWeberNumberU[T Float]() ufunc[T] {
	return ufunc[T]{
		names: []string{"mass_flux", "density", "diameter", "sigma"},
		plain: func(v []T) (T, error) { return TwoPhaseWeberNumber(v[0], v[1], v[2], v[3]) },
		grad: func(a []float64) []float64 {
			G, rho, D, sigma := a[0], a[1], a[2], a[3]
			w := G * (G / rho) * D / sigma
			return []float64{2.0 * G * D / (sigma * rho), -w / rho, w / D, -w / sigma}
		},
	}
}

// TwoPhaseWeberNumberU is TwoPhaseWeberNumber with a Measured for each input.
func TwoPhaseWeberNumberU[T Float](massFlux, density, diameter, sigma Measured[T]) (Result[T], error) {
	return twoPhaseWeberNumberU[T]().run([]Measured[T]{massFlux, density, diameter, sigma}, nil, false)
}

// TwoPhaseWeberNumberPropagate is the slice form with a correlation matrix and full gradient.
func TwoPhaseWeberNumberPropagate[T Float](values, stdDevs []T, corr [][]float64) (Result[T], error) {
	return twoPhaseWeberNumberU[T]().propagate(values, stdDevs, corr)
}
