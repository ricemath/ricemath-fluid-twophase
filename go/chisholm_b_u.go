package fluidtwophase

import "math"

// The six formula regions of the B coefficient as boxes in (gamma, mass_flux).
var bInf = math.Inf(1)

var bBoxes = [6][2][2]float64{
	{{0, 9.5}, {0, 500}},
	{{0, 9.5}, {500, 1900}},
	{{0, 9.5}, {1900, bInf}},
	{{9.5, 28}, {0, 600}},
	{{9.5, 28}, {600, bInf}},
	{{28, bInf}, {0, bInf}},
}

// bHome is the region used by the plain function.
func bHome(g, mf float64) int {
	if g <= 9.5 {
		switch {
		case mf <= 500.0:
			return 0
		case mf < 1900.0:
			return 1
		}
		return 2
	}
	if g <= 28.0 {
		if mf <= 600.0 {
			return 3
		}
		return 4
	}
	return 5
}

// bSide is the value and the slopes (B, dB/dgamma, dB/dG) of region k, also outside the box of k.
func bSide(k int, g, mf float64) (value, slopeGamma, slopeMassFlux float64) {
	sq := math.Sqrt(mf)
	switch k {
	case 0:
		return 4.8, 0, 0
	case 1:
		return 2400.0 / mf, 0, -2400.0 / (mf * mf)
	case 2:
		return 55.0 / sq, 0, -27.5 / (mf * sq)
	case 3:
		b := 520.0 / g / sq
		return b, -b / g, -0.5 * b / mf
	case 4:
		return 21.0 / g, -21.0 / (g * g), 0
	}
	b := 15000.0 / g / g / sq
	return b, -2.0 * b / g, -0.5 * b / mf
}

func clampF(x, lo, hi float64) float64 { return math.Min(math.Max(x, lo), hi) }

// bSeams collects the regions that the point touches within two standard deviations of gamma and
// mass_flux into one seam: the other side is the hit region with the largest uncertainty, and its
// value step is the largest step to any hit region (as in the Rust code). It is a seam only when
// the best standard deviation is above 0.
func bSeams[T Float](point [2]float64, sds [2]float64, u []float64, corr [][]float64,
	value func(k int, g, mf float64) float64, grad func(k int) []float64, selVal float64,
) []Seam[T] {
	g, mf := point[0], point[1]
	ug, um := sds[0], sds[1]
	home := bHome(g, mf)
	best := grad(home)
	uBest := stdOf(best, u, corr)
	var other []float64
	uOther := -1.0
	step := 0.0
	stepSign := 1.0
	input := ""
	gh, mh := bBoxes[home][0], bBoxes[home][1]
	for k, box := range bBoxes {
		if k == home {
			continue
		}
		gb, mb := box[0], box[1]
		dg := gb != gh
		dm := mb != mh
		if bSkipBox(g, mf, ug, um, gb, mb, dg, dm) {
			continue
		}
		gc := clampF(g, math.Max(gb[0], 0x1p-1022), gb[1])
		mc := clampF(mf, math.Max(mb[0], 0x1p-1022), mb[1])
		d := value(k, gc, mc) - value(home, gc, mc)
		if math.Abs(d) > step {
			step = math.Abs(d)
			stepSign = 1
			if d < 0 {
				stepSign = -1
			}
		}
		gk := grad(k)
		if uk := stdOf(gk, u, corr); uk > uOther {
			uOther = uk
			other = gk
		}
		if input == "" {
			if dg {
				input = "gamma"
			} else {
				input = "mass_flux"
			}
		}
	}
	if input == "" || math.Max(uBest, uOther) <= 0 {
		return nil
	}
	n := len(u)
	margin := Side[T]{Value: 0, Gradient: make([]T, n)}
	return []Seam[T]{{
		Input:  input,
		Margin: margin,
		Other:  Side[T]{Value: T(selVal + stepSign*step), Gradient: toT[T](other)},
	}}
}

func chisholmBCoefficientU[T Float]() ufunc[T] {
	return ufunc[T]{
		names: []string{"gamma", "mass_flux"},
		plain: func(v []T) (T, error) { return ChisholmBCoefficient(v[0], v[1]) },
		grad: func(a []float64) []float64 {
			_, dg, dm := bSide(bHome(a[0], a[1]), a[0], a[1])
			return []float64{dg, dm}
		},
		seamsU: func(a, u []float64, corr [][]float64) []Seam[T] {
			side := func(k int) []float64 {
				_, dg, dm := bSide(k, a[0], a[1])
				return []float64{dg, dm}
			}
			val := func(k int, g, mf float64) float64 { b, _, _ := bSide(k, g, mf); return b }
			selVal, _, _ := bSide(bHome(a[0], a[1]), a[0], a[1])
			return bSeams[T]([2]float64{a[0], a[1]}, [2]float64{u[0], u[1]}, u, corr, val, side, selVal)
		},
	}
}

// bMultSide is the output and gradient of the multiplier (or of the gradient, scaled) for region k.
func bMultSide(k int, a []float64, scaled bool) (output float64, gradient []float64) {
	x, dpl, dpg, mf := a[0], a[1], a[2], a[3]
	gamma := math.Sqrt(dpg) / math.Sqrt(dpl)
	g2 := gamma * gamma
	coef, slopeG, slopeM := bSide(k, gamma, mf)
	area := x * (1.0 - x)
	p := math.Pow(area, 0.875)
	t := coef*p + math.Pow(x, 1.75)
	dx := (g2 - 1.0) * (coef*0.875*math.Pow(area, -0.125)*(1.0-2.0*x) + 1.75*math.Pow(x, 0.75))
	dl := t*(-g2/dpl) + (g2-1.0)*p*slopeG*(-gamma/(2.0*dpl))
	dg := t*(g2/dpg) + (g2-1.0)*p*slopeG*(gamma/(2.0*dpg))
	dm := (g2 - 1.0) * p * slopeM
	v := 1.0 + (g2-1.0)*t
	if scaled {
		return v * dpl, []float64{dx * dpl, dl*dpl + v, dg * dpl, dm * dpl}
	}
	return v, []float64{dx, dl, dg, dm}
}

func chisholmBMultiplierU[T Float](scaled bool) ufunc[T] {
	names := []string{"x", "dp_liquid_only", "dp_gas_only", "mass_flux"}
	return ufunc[T]{
		names: names,
		meta:  func(a []float64) Meta { return rangeMeta(names, a, nil, []int{0}, nil) },
		plain: func(v []T) (T, error) {
			if scaled {
				return ChisholmBGradient(v[0], v[1], v[2], v[3])
			}
			return ChisholmBMultiplier(v[0], v[1], v[2], v[3])
		},
		grad: func(a []float64) []float64 {
			gamma := math.Sqrt(a[2]) / math.Sqrt(a[1])
			_, g := bMultSide(bHome(gamma, a[3]), a, scaled)
			return g
		},
		seamsU: func(a, u []float64, corr [][]float64) []Seam[T] {
			gamma := math.Sqrt(a[2]) / math.Sqrt(a[1])
			dgamma := []float64{0, -gamma / (2.0 * a[1]), gamma / (2.0 * a[2]), 0}
			ug := stdOf(dgamma, u, corr)
			side := func(k int) []float64 { _, g := bMultSide(k, a, scaled); return g }
			val := func(k int, g, mf float64) float64 {
				moved := []float64{a[0], a[1], g * g * a[1], mf}
				v, _ := bMultSide(k, moved, scaled)
				return v
			}
			selVal, _ := bMultSide(bHome(gamma, a[3]), a, scaled)
			return bSeams[T]([2]float64{gamma, a[3]}, [2]float64{ug, u[3]}, u, corr, val, side, selVal)
		},
	}
}

// ChisholmBCoefficientU is ChisholmBCoefficient with a Measured for each input. Where the formula
// changes, within two standard deviations, a small step gives a near_limit warning and std_dev + step;
// a larger step gives an unavailable output.
func ChisholmBCoefficientU[T Float](gamma, massFlux Measured[T]) (Result[T], error) {
	return chisholmBCoefficientU[T]().run([]Measured[T]{gamma, massFlux}, nil, false)
}

// ChisholmBCoefficientPropagate is the slice form with a correlation matrix and full gradient.
func ChisholmBCoefficientPropagate[T Float](values, stdDevs []T, corr [][]float64) (Result[T], error) {
	return chisholmBCoefficientU[T]().propagate(values, stdDevs, corr)
}

// ChisholmBMultiplierU is ChisholmBMultiplier with a Measured for each input, with the seams of the B coefficient.
func ChisholmBMultiplierU[T Float](x, dpLiquidOnly, dpGasOnly, massFlux Measured[T]) (Result[T], error) {
	return chisholmBMultiplierU[T](false).run([]Measured[T]{x, dpLiquidOnly, dpGasOnly, massFlux}, nil, false)
}

// ChisholmBMultiplierPropagate is the slice form with a correlation matrix and full gradient.
func ChisholmBMultiplierPropagate[T Float](values, stdDevs []T, corr [][]float64) (Result[T], error) {
	return chisholmBMultiplierU[T](false).propagate(values, stdDevs, corr)
}

// ChisholmBGradientU is ChisholmBGradient with a Measured for each input, with the seams of the B coefficient.
func ChisholmBGradientU[T Float](x, dpLiquidOnly, dpGasOnly, massFlux Measured[T]) (Result[T], error) {
	return chisholmBMultiplierU[T](true).run([]Measured[T]{x, dpLiquidOnly, dpGasOnly, massFlux}, nil, false)
}

// ChisholmBGradientPropagate is the slice form with a correlation matrix and full gradient.
func ChisholmBGradientPropagate[T Float](values, stdDevs []T, corr [][]float64) (Result[T], error) {
	return chisholmBMultiplierU[T](true).propagate(values, stdDevs, corr)
}

// bSkipBox reports that a box cannot be a seam side: an exact input lies outside it, or the
// two-standard-deviation window of an input does not touch it.
func bSkipBox(g, mf, ug, um float64, gb, mb [2]float64, dg, dm bool) bool {
	if (dg && ug == 0 && !bInside(g, gb)) || (dm && um == 0 && !bInside(mf, mb)) {
		return true
	}
	hitG := g-2.0*ug <= gb[1] && g+2.0*ug >= gb[0]
	hitM := mf-2.0*um <= mb[1] && mf+2.0*um >= mb[0]
	return !hitG || !hitM
}

func bInside(x float64, r [2]float64) bool { return x > r[0] && x < r[1] }
