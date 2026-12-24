package fluidtwophase

import "math"

var voidSlipNames = cat([]string{"x"}, phaseNames)

// slipChain gives the partials of the void fraction of a slip ratio s with the slopes ds of s for x,
// rho_liquid and rho_gas.
func slipChain(a []float64, s float64, ds [3]float64) []float64 {
	x, rl, rg := a[0], a[1], a[2]
	w := 1.0 - x
	top := rl * x
	d := top + s*w*rg
	d2 := d * d
	k := -top * w * rg / d2
	return []float64{rl*rg*s/d2 + k*ds[0], x*s*w*rg/d2 + k*ds[1], -top*s*w/d2 + k*ds[2], 0, 0}
}

// powerFormPartials gives the slopes of 1/(1 + c t^e); dln holds the slopes of ln t.
func powerFormPartials(x, u, e float64, dln [5]float64) []float64 {
	if x <= 0.0 || x >= 1.0 || math.IsNaN(u) || math.IsInf(u, 0) {
		return []float64{math.Inf(1), 0, 0, 0, 0}
	}
	alpha := 1.0 / (1.0 + u)
	c := -alpha * alpha * e * u
	out := make([]float64, 5)
	for i, d := range dln {
		out[i] = c * d
	}
	return out
}

func voidSlipU[T Float](f func(T, Phases[T]) (T, error), grad func(a []float64) []float64) ufunc[T] {
	return ufunc[T]{
		names: voidSlipNames,
		meta:  func(a []float64) Meta { return rangeMeta(voidSlipNames, a, []int{1}, []int{0}, nil) },
		plain: func(v []T) (T, error) {
			return withPhases(v[1:5], func(p Phases[T]) (T, error) { return f(v[0], p) })
		},
		grad: grad,
	}
}

func zivi[T Float]() ufunc[T] {
	return voidSlipU(ZiviVoidFraction[T], func(a []float64) []float64 {
		s := math.Cbrt(a[1] / a[2])
		return slipChain(a, s, [3]float64{0, s / (3.0 * a[1]), -s / (3.0 * a[2])})
	})
}

func chisholmVoid[T Float]() ufunc[T] {
	return voidSlipU(ChisholmVoidFraction[T], func(a []float64) []float64 {
		x, rl, rg := a[0], a[1], a[2]
		s := math.Sqrt(1.0 + x*(rl/rg-1.0))
		return slipChain(a, s, [3]float64{(rl/rg - 1.0) / (2.0 * s), x / (2.0 * s * rg), -x * rl / (2.0 * s * rg * rg)})
	})
}

func smithVoid[T Float]() ufunc[T] {
	return voidSlipU(SmithVoidFraction[T], func(a []float64) []float64 {
		x, rl, rg := a[0], a[1], a[2]
		k := 0.4
		r := rl / rg
		q := k * (1.0 - x)
		num := x*r + q
		den := x + q
		root := math.Sqrt(num / den)
		s := k + (1.0-k)*root
		half := (1.0 - k) / (2.0 * root)
		return slipChain(a, s, [3]float64{half * ((r-k)*den - num*(1.0-k)) / (den * den), half * x / (rg * den), -half * x * rl / (rg * rg * den)})
	})
}

func armandVoid[T Float]() ufunc[T] {
	return voidSlipU(ArmandVoidFraction[T], func(a []float64) []float64 {
		g := slipChain(a, 1.0, [3]float64{})
		for i := range g {
			g[i] *= 0.833
		}
		return g
	})
}

func fauskeVoid[T Float]() ufunc[T] {
	return voidSlipU(FauskeVoidFraction[T], func(a []float64) []float64 {
		s := math.Sqrt(a[1] / a[2])
		return slipChain(a, s, [3]float64{0, s / (2.0 * a[1]), -s / (2.0 * a[2])})
	})
}

func lockhartMartinelliVoid[T Float]() ufunc[T] {
	return voidSlipU(LockhartMartinelliVoidFraction[T], func(a []float64) []float64 {
		x, rl, rg, ml, mg := a[0], a[1], a[2], a[3], a[4]
		w := 1.0 - x
		t := math.Pow(w/x, 0.9) * math.Sqrt(rg/rl) * math.Pow(ml/mg, 0.1)
		u := 0.28 * math.Pow(t, 0.71)
		return powerFormPartials(x, u, 0.71, [5]float64{-0.9 / (x * w), -0.5 / rl, 0.5 / rg, 0.1 / ml, -0.1 / mg})
	})
}

func huqLothVoid[T Float]() ufunc[T] {
	return voidSlipU(HuqLothVoidFraction[T], func(a []float64) []float64 {
		x, rl, rg := a[0], a[1], a[2]
		w := 1.0 - x
		r := rl / rg
		s := math.Sqrt(1.0 + 4.0*x*w*(r-1.0))
		sX := 2.0 * (1.0 - 2.0*x) * (r - 1.0) / s
		sR := 2.0 * x * w / s
		p := s + 1.0
		lift := 4.0*w*(r-1.0)/p + 2.0
		liftX := (-4.0*(r-1.0)*p - 4.0*w*(r-1.0)*sX) / (p * p)
		liftR := (4.0*w*p - 4.0*w*(r-1.0)*sR) / (p * p)
		big := 2.0*r - 1.0 + s
		num := big * x * lift
		den := 2.0 * r * p
		alpha := num / den
		numX := sX*x*lift + big*lift + big*x*liftX
		numR := (2.0+sR)*x*lift + big*x*liftR
		denX := 2.0 * r * sX
		denR := 2.0*p + 2.0*r*sR
		gX := (numX - alpha*denX) / den
		gR := (numR - alpha*denR) / den
		return []float64{gX, gR / rg, -gR * rl / (rg * rg), 0, 0}
	})
}

func baroczyVoid[T Float]() ufunc[T] {
	return voidSlipU(BaroczyVoidFraction[T], func(a []float64) []float64 {
		x, rl, rg, ml, mg := a[0], a[1], a[2], a[3], a[4]
		w := 1.0 - x
		t := math.Pow(w/x, 0.74) * math.Pow(rg/rl, 0.65) * math.Pow(ml/mg, 0.13)
		return powerFormPartials(x, t, 1.0, [5]float64{-0.74 / (x * w), -0.65 / rl, 0.65 / rg, 0.13 / ml, -0.13 / mg})
	})
}

func runSlip[T Float](u ufunc[T], x Measured[T], p MeasuredPhases[T]) (Result[T], error) {
	return u.run(cat([]Measured[T]{x}, p.parts()), nil, false)
}

// ZiviVoidFractionU is ZiviVoidFraction with a Measured for each real input.
func ZiviVoidFractionU[T Float](x Measured[T], phases MeasuredPhases[T]) (Result[T], error) {
	return runSlip(zivi[T](), x, phases)
}

// ZiviVoidFractionPropagate takes the 5 values and standard deviations and a correlation matrix.
func ZiviVoidFractionPropagate[T Float](values, stdDevs []T, corr [][]float64) (Result[T], error) {
	return zivi[T]().propagate(values, stdDevs, corr)
}

// ChisholmVoidFractionU is ChisholmVoidFraction with a Measured for each real input.
func ChisholmVoidFractionU[T Float](x Measured[T], phases MeasuredPhases[T]) (Result[T], error) {
	return runSlip(chisholmVoid[T](), x, phases)
}

// ChisholmVoidFractionPropagate takes the 5 values and standard deviations and a correlation matrix.
func ChisholmVoidFractionPropagate[T Float](values, stdDevs []T, corr [][]float64) (Result[T], error) {
	return chisholmVoid[T]().propagate(values, stdDevs, corr)
}

// SmithVoidFractionU is SmithVoidFraction with a Measured for each real input.
func SmithVoidFractionU[T Float](x Measured[T], phases MeasuredPhases[T]) (Result[T], error) {
	return runSlip(smithVoid[T](), x, phases)
}

// SmithVoidFractionPropagate takes the 5 values and standard deviations and a correlation matrix.
func SmithVoidFractionPropagate[T Float](values, stdDevs []T, corr [][]float64) (Result[T], error) {
	return smithVoid[T]().propagate(values, stdDevs, corr)
}

// ArmandVoidFractionU is ArmandVoidFraction with a Measured for each real input.
func ArmandVoidFractionU[T Float](x Measured[T], phases MeasuredPhases[T]) (Result[T], error) {
	return runSlip(armandVoid[T](), x, phases)
}

// ArmandVoidFractionPropagate takes the 5 values and standard deviations and a correlation matrix.
func ArmandVoidFractionPropagate[T Float](values, stdDevs []T, corr [][]float64) (Result[T], error) {
	return armandVoid[T]().propagate(values, stdDevs, corr)
}

// LockhartMartinelliVoidFractionU is LockhartMartinelliVoidFraction with a Measured for each real input.
func LockhartMartinelliVoidFractionU[T Float](x Measured[T], phases MeasuredPhases[T]) (Result[T], error) {
	return runSlip(lockhartMartinelliVoid[T](), x, phases)
}

// LockhartMartinelliVoidFractionPropagate takes the 5 values and standard deviations and a correlation matrix.
func LockhartMartinelliVoidFractionPropagate[T Float](values, stdDevs []T, corr [][]float64) (Result[T], error) {
	return lockhartMartinelliVoid[T]().propagate(values, stdDevs, corr)
}

// FauskeVoidFractionU is FauskeVoidFraction with a Measured for each real input.
func FauskeVoidFractionU[T Float](x Measured[T], phases MeasuredPhases[T]) (Result[T], error) {
	return runSlip(fauskeVoid[T](), x, phases)
}

// FauskeVoidFractionPropagate takes the 5 values and standard deviations and a correlation matrix.
func FauskeVoidFractionPropagate[T Float](values, stdDevs []T, corr [][]float64) (Result[T], error) {
	return fauskeVoid[T]().propagate(values, stdDevs, corr)
}

// HuqLothVoidFractionU is HuqLothVoidFraction with a Measured for each real input.
func HuqLothVoidFractionU[T Float](x Measured[T], phases MeasuredPhases[T]) (Result[T], error) {
	return runSlip(huqLothVoid[T](), x, phases)
}

// HuqLothVoidFractionPropagate takes the 5 values and standard deviations and a correlation matrix.
func HuqLothVoidFractionPropagate[T Float](values, stdDevs []T, corr [][]float64) (Result[T], error) {
	return huqLothVoid[T]().propagate(values, stdDevs, corr)
}

// BaroczyVoidFractionU is BaroczyVoidFraction with a Measured for each real input.
func BaroczyVoidFractionU[T Float](x Measured[T], phases MeasuredPhases[T]) (Result[T], error) {
	return runSlip(baroczyVoid[T](), x, phases)
}

// BaroczyVoidFractionPropagate takes the 5 values and standard deviations and a correlation matrix.
func BaroczyVoidFractionPropagate[T Float](values, stdDevs []T, corr [][]float64) (Result[T], error) {
	return baroczyVoid[T]().propagate(values, stdDevs, corr)
}
