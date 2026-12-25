package fluidtwophase

import "math"

func thomVoidFractionU[T Float]() ufunc[T] {
	names := []string{"x", "gamma"}
	return ufunc[T]{
		names: names,
		meta:  func(a []float64) Meta { return rangeMeta(names, a, nil, []int{0}, nil) },
		plain: func(v []T) (T, error) { return ThomVoidFraction(v[0], v[1]) },
		grad: func(a []float64) []float64 {
			x, g := a[0], a[1]
			d := 1.0 + x*(g-1.0)
			return []float64{g / (d * d), x * (1.0 - x) / (d * d)}
		},
	}
}

// ThomVoidFractionU is ThomVoidFraction with a Measured for each input, in plain-call order.
func ThomVoidFractionU[T Float](x, gamma Measured[T]) (Result[T], error) {
	return thomVoidFractionU[T]().run([]Measured[T]{x, gamma}, nil, false)
}

// ThomVoidFractionPropagate is the slice form with a correlation matrix and full gradient.
func ThomVoidFractionPropagate[T Float](values, stdDevs []T, corr [][]float64) (Result[T], error) {
	return thomVoidFractionU[T]().propagate(values, stdDevs, corr)
}

func thomBoilingSuperheatU[T Float]() ufunc[T] {
	return ufunc[T]{
		names: []string{"heat_flux", "pressure"},
		plain: func(v []T) (T, error) { return ThomBoilingSuperheat(v[0], v[1]) },
		gradF: func(a []float64, f float64) []float64 { return []float64{f / (2.0 * a[0]), -f / 8.7e6} },
	}
}

// ThomBoilingSuperheatU is ThomBoilingSuperheat with a Measured for each input.
func ThomBoilingSuperheatU[T Float](heatFlux, pressure Measured[T]) (Result[T], error) {
	return thomBoilingSuperheatU[T]().run([]Measured[T]{heatFlux, pressure}, nil, false)
}

// ThomBoilingSuperheatPropagate is the slice form with a correlation matrix and full gradient.
func ThomBoilingSuperheatPropagate[T Float](values, stdDevs []T, corr [][]float64) (Result[T], error) {
	return thomBoilingSuperheatU[T]().propagate(values, stdDevs, corr)
}

func cooperPoolBoilingHTCU[T Float]() ufunc[T] {
	names := []string{"p_r", "roughness_um", "molar_mass", "heat_flux"}
	return ufunc[T]{
		names: names,
		meta:  func(a []float64) Meta { return rangeMeta(names, a, nil, []int{0}, nil) },
		plain: func(v []T) (T, error) { return CooperPoolBoilingHTC(v[0], v[1], v[2], v[3]) },
		gradF: func(a []float64, f float64) []float64 {
			p, r := a[0], a[1]
			e := 0.12 - 0.2*math.Log10(r)
			l := -math.Log10(p)
			return []float64{
				f * (e/p + 0.55/(p*math.Ln10*l)),
				-0.2 * math.Log(p) * f / (r * math.Ln10),
				-0.5 * f / a[2],
				0.67 * f / a[3],
			}
		},
	}
}

// CooperPoolBoilingHTCU is CooperPoolBoilingHTC with a Measured for each input.
func CooperPoolBoilingHTCU[T Float](pR, roughnessUm, molarMass, heatFlux Measured[T]) (Result[T], error) {
	return cooperPoolBoilingHTCU[T]().run([]Measured[T]{pR, roughnessUm, molarMass, heatFlux}, nil, false)
}

// CooperPoolBoilingHTCPropagate is the slice form with a correlation matrix and full gradient.
func CooperPoolBoilingHTCPropagate[T Float](values, stdDevs []T, corr [][]float64) (Result[T], error) {
	return cooperPoolBoilingHTCU[T]().propagate(values, stdDevs, corr)
}

func chenSuppressionFactorU[T Float]() ufunc[T] {
	return ufunc[T]{
		names: []string{"re_tp"},
		plain: func(v []T) (T, error) { return ChenSuppressionFactor(v[0]) },
		gradF: func(a []float64, f float64) []float64 {
			return []float64{-f * f * 2.53e-6 * 1.17 * math.Pow(a[0], 0.17)}
		},
	}
}

// ChenSuppressionFactorU is ChenSuppressionFactor with a Measured input.
func ChenSuppressionFactorU[T Float](reTp Measured[T]) (Result[T], error) {
	return chenSuppressionFactorU[T]().run([]Measured[T]{reTp}, nil, false)
}

// ChenSuppressionFactorPropagate is the slice form with a correlation matrix and full gradient.
func ChenSuppressionFactorPropagate[T Float](values, stdDevs []T, corr [][]float64) (Result[T], error) {
	return chenSuppressionFactorU[T]().propagate(values, stdDevs, corr)
}

func nusseltVerticalCondensationHTCU[T Float]() ufunc[T] {
	return ufunc[T]{
		names: []string{"rho_liquid", "rho_gas", "mu_liquid", "k_liquid", "h_fg", "g", "length", "delta_t"},
		plain: func(v []T) (T, error) {
			return NusseltVerticalCondensationHTC(v[0], v[1], v[2], v[3], v[4], v[5], v[6], v[7])
		},
		gradF: func(a []float64, f float64) []float64 {
			q := f / 4.0
			dr := a[0] - a[1]
			return []float64{q * (1.0/a[0] + 1.0/dr), -q / dr, -q / a[2], 3.0 * q / a[3], q / a[4], q / a[5], -q / a[6], -q / a[7]}
		},
	}
}

// NusseltVerticalCondensationHTCU is NusseltVerticalCondensationHTC with a Measured for each input.
func NusseltVerticalCondensationHTCU[T Float](rhoLiquid, rhoGas, muLiquid, kLiquid, hFg, g, length, deltaT Measured[T]) (Result[T], error) {
	return nusseltVerticalCondensationHTCU[T]().run([]Measured[T]{rhoLiquid, rhoGas, muLiquid, kLiquid, hFg, g, length, deltaT}, nil, false)
}

// NusseltVerticalCondensationHTCPropagate is the slice form with a correlation matrix and full gradient.
func NusseltVerticalCondensationHTCPropagate[T Float](values, stdDevs []T, corr [][]float64) (Result[T], error) {
	return nusseltVerticalCondensationHTCU[T]().propagate(values, stdDevs, corr)
}

func shahCondensationHTCU[T Float]() ufunc[T] {
	names := []string{"h_liquid", "x", "p_r"}
	return ufunc[T]{
		names: names,
		meta:  func(a []float64) Meta { return rangeMeta(names, a, nil, []int{1, 2}, nil) },
		plain: func(v []T) (T, error) { return ShahCondensationHTC(v[0], v[1], v[2]) },
		grad: func(a []float64) []float64 {
			h, x, p := a[0], a[1], a[2]
			om := 1.0 - x
			k := 3.8 * math.Pow(p, -0.38)
			first := math.Pow(om, 0.8)
			b := k * math.Pow(x, 0.76) * math.Pow(om, 0.04)
			return []float64{
				first + b,
				h * (-0.8*math.Pow(om, -0.2) + k*(0.76*math.Pow(x, -0.24)*math.Pow(om, 0.04)-0.04*math.Pow(x, 0.76)*math.Pow(om, -0.96))),
				h * b * (-0.38 / p),
			}
		},
	}
}

// ShahCondensationHTCU is ShahCondensationHTC with a Measured for each input.
func ShahCondensationHTCU[T Float](hLiquid, x, pR Measured[T]) (Result[T], error) {
	return shahCondensationHTCU[T]().run([]Measured[T]{hLiquid, x, pR}, nil, false)
}

// ShahCondensationHTCPropagate is the slice form with a correlation matrix and full gradient.
func ShahCondensationHTCPropagate[T Float](values, stdDevs []T, corr [][]float64) (Result[T], error) {
	return shahCondensationHTCU[T]().propagate(values, stdDevs, corr)
}

// chenSide returns the formula value and its slope along x_tt (for 1/x_tt > 0.1).
func chenSide(x float64) (value, slope float64) {
	inv := 1.0 / x
	base := inv + 0.213
	return 2.35 * math.Pow(base, 0.736), 2.35 * 0.736 * math.Pow(base, -0.264) * (-inv * inv)
}

func chenEnhancementFactorU[T Float]() ufunc[T] {
	return ufunc[T]{
		names: []string{"x_tt"},
		plain: func(v []T) (T, error) { return ChenEnhancementFactor(v[0]) },
		grad: func(a []float64) []float64 {
			if 1.0/a[0] > 0.1 {
				_, s := chenSide(a[0])
				return []float64{s}
			}
			return []float64{0}
		},
		seams: func(_ []T, a []float64) []Seam[T] {
			x := a[0]
			if !(x > 0) || math.IsInf(x, 0) {
				return nil
			}
			vs, _ := chenSide(10)
			step := vs - 1 // formula side minus the plateau at the seam
			margin := Side[T]{Value: T(1/x - 0.1), Gradient: []T{T(-1 / (x * x))}}
			val, slope := chenSide(x)
			if 1.0/x > 0.1 {
				// The formula side is selected; the other side is the plateau.
				return []Seam[T]{{Input: "x_tt", Margin: margin, Other: Side[T]{Value: T(val - step), Gradient: []T{0}}}}
			}
			return []Seam[T]{{Input: "x_tt", Margin: margin, Other: Side[T]{Value: T(1 + step), Gradient: []T{T(slope)}}}}
		},
	}
}

// ChenEnhancementFactorU is ChenEnhancementFactor with a Measured input. The formula changes at
// 1/x_tt = 0.1: near that point a small step gives a near_limit warning and std_dev + step, and a
// jump gives an unavailable output.
func ChenEnhancementFactorU[T Float](xTt Measured[T]) (Result[T], error) {
	return chenEnhancementFactorU[T]().run([]Measured[T]{xTt}, nil, false)
}

// ChenEnhancementFactorPropagate is the slice form with a correlation matrix and full gradient.
func ChenEnhancementFactorPropagate[T Float](values, stdDevs []T, corr [][]float64) (Result[T], error) {
	return chenEnhancementFactorU[T]().propagate(values, stdDevs, corr)
}
