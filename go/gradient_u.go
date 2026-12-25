package fluidtwophase

import "math"

func frictionGradientU[T Float]() ufunc[T] {
	return ufunc[T]{
		names: []string{"darcy_f", "mass_flux", "diameter", "density"},
		plain: func(v []T) (T, error) { return FrictionGradient(v[0], v[1], v[2], v[3]) },
		grad: func(a []float64) []float64 {
			f, G, D, rho := a[0], a[1], a[2], a[3]
			v := f * G * G / (2.0 * D * rho)
			return []float64{G * G / (2.0 * D * rho), f * G / (D * rho), -v / D, -v / rho}
		},
	}
}

// FrictionGradientU is FrictionGradient with a Measured for each input.
func FrictionGradientU[T Float](darcyF, massFlux, diameter, density Measured[T]) (Result[T], error) {
	return frictionGradientU[T]().run([]Measured[T]{darcyF, massFlux, diameter, density}, nil, false)
}

// FrictionGradientPropagate is the slice form with a correlation matrix and full gradient.
func FrictionGradientPropagate[T Float](values, stdDevs []T, corr [][]float64) (Result[T], error) {
	return frictionGradientU[T]().propagate(values, stdDevs, corr)
}

func mullerSteinhagenHeckGradientU[T Float]() ufunc[T] {
	names := []string{"x", "dp_liquid_only", "dp_gas_only"}
	return ufunc[T]{
		names: names,
		meta:  func(a []float64) Meta { return rangeMeta(names, a, nil, []int{0}, nil) },
		plain: func(v []T) (T, error) { return MullerSteinhagenHeckGradient(v[0], v[1], v[2]) },
		grad: func(v []float64) []float64 {
			x, a, b := v[0], v[1], v[2]
			w := 1.0 - x
			c := a + 2.0*(b-a)*x
			cb := math.Cbrt(w)
			tail := 0.0
			switch {
			case w > 0.0:
				tail = -c / (3.0 * cb * cb)
			case c > 0.0:
				tail = math.Inf(-1)
			case c < 0.0:
				tail = math.Inf(1)
			}
			return []float64{2.0*(b-a)*cb + tail + 3.0*b*x*x, (1.0 - 2.0*x) * cb, 2.0*x*cb + x*x*x}
		},
	}
}

// MullerSteinhagenHeckGradientU is MullerSteinhagenHeckGradient with a Measured for each input.
func MullerSteinhagenHeckGradientU[T Float](x, dpLiquidOnly, dpGasOnly Measured[T]) (Result[T], error) {
	return mullerSteinhagenHeckGradientU[T]().run([]Measured[T]{x, dpLiquidOnly, dpGasOnly}, nil, false)
}

// MullerSteinhagenHeckGradientPropagate is the slice form with a correlation matrix and full gradient.
func MullerSteinhagenHeckGradientPropagate[T Float](values, stdDevs []T, corr [][]float64) (Result[T], error) {
	return mullerSteinhagenHeckGradientU[T]().propagate(values, stdDevs, corr)
}

// gronSide is one branch of the Gronnerud multiplier: the value, the 8 partials (x, phases, mass_flux,
// diameter, g) and the Froude number. left is the branch Fr < 1.
func gronSide(a []float64, left bool) (value float64, partials []float64, froude float64) {
	x, rl, rg, ml, mg, gm, d, g := a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7]
	v := gm / rl
	fr := v * v / (g * d)
	f, df := 1.0, 0.0
	if left {
		ln := math.Log(fr)
		f = math.Pow(fr, 0.3) + 0.0055*ln*ln
		df = 0.3*math.Pow(fr, -0.7) + 0.011*ln/fr
	}
	sf := math.Sqrt(f)
	p := x + 4.0*(math.Pow(x, 1.8)-math.Pow(x, 10.0)*sf)
	dpFr := f * p
	ratio := (rl / rg) / math.Pow(ml/mg, 0.25)
	m := 1.0 + dpFr*(ratio-1.0)
	dmDfr := (ratio - 1.0) * (p - 2.0*math.Pow(x, 10.0)*sf) * df
	dmDx := (ratio - 1.0) * f * (1.0 + 7.2*math.Pow(x, 0.8) - 40.0*math.Pow(x, 9.0)*sf)
	return m, []float64{
		dmDx,
		dpFr*ratio/rl - dmDfr*2.0*fr/rl,
		-dpFr * ratio / rg,
		-0.25 * dpFr * ratio / ml,
		0.25 * dpFr * ratio / mg,
		dmDfr * 2.0 * fr / gm,
		-dmDfr * fr / d,
		-dmDfr * fr / g,
	}, fr
}

// gronFull maps the 8 partials of one side to the inputs of the multiplier (hasDp false) or of the
// gradient (hasDp true, dp_liquid_only at index 5).
func gronFull(m float64, g8 []float64, hasDp bool, scale float64) []float64 {
	if !hasDp {
		return append([]float64(nil), g8...)
	}
	out := make([]float64, 9)
	for i, gi := range g8 {
		j := i
		if i >= 5 {
			j = i + 1
		}
		out[j] = gi * scale
	}
	out[5] = m
	return out
}

func gronnerudU[T Float](hasDp bool) ufunc[T] {
	names := []string{"x", "rho_liquid", "rho_gas", "mu_liquid", "mu_gas", "mass_flux", "diameter", "g"}
	if hasDp {
		names = []string{"x", "rho_liquid", "rho_gas", "mu_liquid", "mu_gas", "dp_liquid_only", "mass_flux", "diameter", "g"}
	}
	src := func(i int) int {
		if hasDp && i >= 5 {
			return i + 1
		}
		return i
	}
	a8of := func(a []float64) []float64 {
		out := make([]float64, 8)
		for i := range out {
			out[i] = a[src(i)]
		}
		return out
	}
	scaleOf := func(a []float64) float64 {
		if hasDp {
			return a[5]
		}
		return 1
	}
	return ufunc[T]{
		names: names,
		meta:  func(a []float64) Meta { return rangeMeta(names, a, []int{1}, []int{0}, nil) },
		plain: func(v []T) (T, error) {
			// phases are at indices 1..4 in both forms
			return usePhases(v[1:5], func(p Phases[T]) (T, error) {
				if hasDp {
					return GronnerudGradient(v[0], p, v[5], v[6], v[7], v[8])
				}
				return GronnerudMultiplier(v[0], p, v[5], v[6], v[7])
			})
		},
		grad: func(a []float64) []float64 {
			a8 := a8of(a)
			_, _, fr := gronSide(a8, false)
			m, g8, _ := gronSide(a8, fr < 1.0)
			return gronFull(m, g8, hasDp, scaleOf(a))
		},
		seams: func(_ []T, a []float64) []Seam[T] {
			a8 := a8of(a)
			scale := scaleOf(a)
			_, _, fr := gronSide(a8, false)
			homeLeft := fr < 1.0
			if math.IsNaN(fr) || math.IsInf(fr, 0) {
				return nil
			}
			mh, gh, _ := gronSide(a8, homeLeft)
			mo, go8, _ := gronSide(a8, !homeLeft)
			atOne := func(left bool) float64 {
				b := append([]float64(nil), a8...)
				b[5] = a8[1] * math.Sqrt(a8[6]*a8[7])
				m, _, _ := gronSide(b, left)
				return m
			}
			step := (atOne(!homeLeft) - atOne(homeLeft)) * scale
			// the plain value is the selected side
			var selVal float64
			if hasDp {
				selVal = mh * scale
			} else {
				selVal = mh
			}
			gf := make([]float64, len(a))
			gf[src(1)] = -2.0 * fr / a8[1]
			gf[src(5)] = 2.0 * fr / a8[5]
			gf[src(6)] = -fr / a8[6]
			gf[src(7)] = -fr / a8[7]
			margin := Side[T]{Value: T(fr - 1.0), Gradient: toT[T](gf)}
			other := Side[T]{Value: T(selVal + step), Gradient: toT[T](gronFull(mo, go8, hasDp, scale))}
			_ = gh
			return []Seam[T]{{Input: "mass_flux", Margin: margin, Other: other}}
		},
	}
}

func toT[T Float](g []float64) []T {
	out := make([]T, len(g))
	for i := range g {
		out[i] = T(g[i])
	}
	return out
}

// GronnerudMultiplierU is GronnerudMultiplier with a Measured for each real input. The multiplier
// changes its formula where the Froude number is 1: near that point a corner gives std_dev + step with
// a near_limit warning, and a jump gives an unavailable output.
func GronnerudMultiplierU[T Float](x Measured[T], phases MeasuredPhases[T], massFlux, diameter, g Measured[T]) (Result[T], error) {
	return gronnerudU[T](false).run(cat([]Measured[T]{x}, phases.parts(), []Measured[T]{massFlux, diameter, g}), nil, false)
}

// GronnerudMultiplierPropagate takes the 8 values and standard deviations and a correlation matrix.
func GronnerudMultiplierPropagate[T Float](values, stdDevs []T, corr [][]float64) (Result[T], error) {
	return gronnerudU[T](false).propagate(values, stdDevs, corr)
}

// GronnerudGradientU is GronnerudGradient with a Measured for each real input.
func GronnerudGradientU[T Float](x Measured[T], phases MeasuredPhases[T], dpLiquidOnly, massFlux, diameter, g Measured[T]) (Result[T], error) {
	return gronnerudU[T](true).run(cat([]Measured[T]{x}, phases.parts(), []Measured[T]{dpLiquidOnly, massFlux, diameter, g}), nil, false)
}

// GronnerudGradientPropagate takes the 9 values and standard deviations and a correlation matrix.
func GronnerudGradientPropagate[T Float](values, stdDevs []T, corr [][]float64) (Result[T], error) {
	return gronnerudU[T](true).propagate(values, stdDevs, corr)
}
