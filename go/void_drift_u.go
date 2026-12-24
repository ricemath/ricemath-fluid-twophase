package fluidtwophase

import "math"

func driftFluxVoidFractionPartials(a []float64) []float64 {
	x, rl, rg, g, c0, v := a[0], a[1], a[2], a[5], a[6], a[7]
	w := 1.0 - x
	d := c0*(x+w*rg/rl) + rg*v/g
	dd := []float64{c0 * (1.0 - rg/rl), -c0 * w * rg / (rl * rl), c0*w/rl + v/g, 0, 0, -rg * v / (g * g), x + w*rg/rl, rg / g}
	out := make([]float64, 8)
	for i, k := range dd {
		out[i] = -x * k / (d * d)
	}
	out[0] += 1.0 / d
	return out
}

// driftCore returns the partials of the drift-flux void fraction for x, rho_liquid, rho_gas,
// mass_flux, c0 and drift velocity.
func driftCore(x, rl, rg, massFlux, c0, v float64) [6]float64 {
	p := driftFluxVoidFractionPartials([]float64{x, rl, rg, 0, 0, massFlux, c0, v})
	return [6]float64{p[0], p[1], p[2], p[5], p[6], p[7]}
}

func dlnScale(rl, rg float64) [2]float64 {
	return [2]float64{1.0/(rl-rg) - 2.0/rl, -1.0 / (rl - rg)}
}

func dixC0Partials(x, rl, rg float64) [3]float64 {
	if x == 0.0 {
		return [3]float64{}
	}
	if x >= 1.0 {
		return [3]float64{math.Inf(-1), 0, 0}
	}
	w := 1.0 - x
	rho := rg / rl
	den := x + w*rho
	beta := x / den
	gamma := w * rho / den
	b := math.Pow(rho, 0.1)
	main := math.Pow(beta, 1.0-b) * math.Pow(gamma, b)
	cBeta := 1.0 + (1.0-b)*math.Pow(beta, -b)*math.Pow(gamma, b) - b*math.Pow(beta, 1.0-b)*math.Pow(gamma, b-1.0)
	cB := main * (math.Log(gamma) - math.Log(beta))
	cRho := cBeta*(-x*w/(den*den)) + cB*0.1*b/rho
	return [3]float64{cBeta * rho / (den * den), -cRho * rho / rl, cRho / rl}
}

func driftU[T Float](names []string, plain func(v []T, p Phases[T]) (T, error), grad func(a []float64) []float64, lows map[int]float64) ufunc[T] {
	return ufunc[T]{
		names: names,
		meta:  func(a []float64) Meta { return rangeMeta(names, a, []int{1}, []int{0}, lows) },
		plain: func(v []T) (T, error) {
			return withPhases(v[1:5], func(p Phases[T]) (T, error) { return plain(v, p) })
		},
		grad: grad,
	}
}

var (
	driftFluxVoidNames = cat([]string{"x"}, phaseNames, []string{"mass_flux", "c0", "drift_velocity"})
	rouhaniNames       = cat([]string{"x"}, phaseNames, []string{"sigma", "mass_flux", "g"})
	nicklinNames       = cat([]string{"x"}, phaseNames, []string{"mass_flux", "diameter", "g"})
	rouhani2Names      = cat([]string{"x"}, phaseNames, []string{"sigma", "mass_flux", "diameter", "g"})
)

func driftFluxVoidFractionU[T Float]() ufunc[T] {
	return driftU(driftFluxVoidNames, func(v []T, p Phases[T]) (T, error) {
		return DriftFluxVoidFraction(v[0], p, v[5], v[6], v[7])
	}, driftFluxVoidFractionPartials, map[int]float64{6: 1})
}

func rouhaniAxelssonU[T Float]() ufunc[T] {
	return driftU(rouhaniNames, func(v []T, p Phases[T]) (T, error) {
		return RouhaniAxelssonVoidFraction(v[0], p, v[5], v[6], v[7])
	}, func(a []float64) []float64 {
		x, rl, rg, sigma, massFlux, g := a[0], a[1], a[2], a[5], a[6], a[7]
		w := 1.0 - x
		q4 := math.Pow(g*sigma*(rl-rg)/rl/rl, 0.25)
		v := 1.18 * w * q4
		p := driftCore(x, rl, rg, massFlux, 1.0+0.12*w, v)
		dq := dlnScale(rl, rg)
		return []float64{
			p[0] - 0.12*p[4] - 1.18*q4*p[5],
			p[1] + p[5]*v*0.25*dq[0],
			p[2] + p[5]*v*0.25*dq[1],
			0, 0,
			p[5] * v * 0.25 / sigma,
			p[3],
			p[5] * v * 0.25 / g,
		}
	}, nil)
}

func gregoryScottU[T Float]() ufunc[T] {
	return driftU(voidSlipNames, func(v []T, p Phases[T]) (T, error) { return GregoryScottVoidFraction(v[0], p) },
		func(a []float64) []float64 {
			p := driftCore(a[0], a[1], a[2], 1.0, 1.19, 0.0)
			return []float64{p[0], p[1], p[2], 0, 0}
		}, nil)
}

func nicklinU[T Float]() ufunc[T] {
	return driftU(nicklinNames, func(v []T, p Phases[T]) (T, error) {
		return NicklinWilkesDavidsonVoidFraction(v[0], p, v[5], v[6], v[7])
	}, func(a []float64) []float64 {
		x, rl, rg, massFlux, diameter, g := a[0], a[1], a[2], a[5], a[6], a[7]
		v := 0.35 * math.Sqrt(g*diameter)
		p := driftCore(x, rl, rg, massFlux, 1.2, v)
		return []float64{p[0], p[1], p[2], 0, 0, p[3], p[5] * v / (2.0 * diameter), p[5] * v / (2.0 * g)}
	}, nil)
}

func dixU[T Float]() ufunc[T] {
	return driftU(rouhaniNames, func(v []T, p Phases[T]) (T, error) {
		return DixVoidFraction(v[0], p, v[5], v[6], v[7])
	}, func(a []float64) []float64 {
		x, rl, rg, sigma, massFlux, g := a[0], a[1], a[2], a[5], a[6], a[7]
		ratio := rg / rl
		den := x + (1.0-x)*ratio
		beta := x / den
		b := math.Pow(ratio, 0.1)
		gamma := (1.0 - x) * ratio / den
		c0 := beta + math.Pow(beta, 1.0-b)*math.Pow(gamma, b)
		q4 := math.Pow(g*sigma*(rl-rg)/rl/rl, 0.25)
		v := 2.9 * q4
		p := driftCore(x, rl, rg, massFlux, c0, v)
		c := dixC0Partials(x, rl, rg)
		dq := dlnScale(rl, rg)
		return []float64{
			p[0] + p[4]*c[0],
			p[1] + p[4]*c[1] + p[5]*v*0.25*dq[0],
			p[2] + p[4]*c[2] + p[5]*v*0.25*dq[1],
			0, 0,
			p[5] * v * 0.25 / sigma,
			p[3],
			p[5] * v * 0.25 / g,
		}
	}, nil)
}

func rouhaniAxelsson2U[T Float]() ufunc[T] {
	return driftU(rouhani2Names, func(v []T, p Phases[T]) (T, error) {
		return RouhaniAxelsson2VoidFraction(v[0], p, v[5], v[6], v[7], v[8])
	}, func(a []float64) []float64 {
		x, rl, rg, sigma, massFlux, diameter, g := a[0], a[1], a[2], a[5], a[6], a[7], a[8]
		w := 1.0 - x
		k := 0.2 * math.Pow(g*diameter, 0.25) * math.Sqrt(rl/massFlux)
		q4 := math.Pow(g*sigma*(rl-rg)/rl/rl, 0.25)
		v := 1.18 * w * q4
		p := driftCore(x, rl, rg, massFlux, 1.0+k*w, v)
		dq := dlnScale(rl, rg)
		return []float64{
			p[0] - k*p[4] - 1.18*q4*p[5],
			p[1] + p[4]*k*w/(2.0*rl) + p[5]*v*0.25*dq[0],
			p[2] + p[5]*v*0.25*dq[1],
			0, 0,
			p[5] * v * 0.25 / sigma,
			p[3] - p[4]*k*w/(2.0*massFlux),
			p[4] * k * w / (4.0 * diameter),
			p[4]*k*w/(4.0*g) + p[5]*v*0.25/g,
		}
	}, nil)
}

// DriftFluxVoidFractionU is DriftFluxVoidFraction with a Measured for each real input.
func DriftFluxVoidFractionU[T Float](x Measured[T], phases MeasuredPhases[T], massFlux, c0, driftVelocity Measured[T]) (Result[T], error) {
	return driftFluxVoidFractionU[T]().run(cat([]Measured[T]{x}, phases.parts(), []Measured[T]{massFlux, c0, driftVelocity}), nil, false)
}

// DriftFluxVoidFractionPropagate takes the 8 values and standard deviations and a correlation matrix.
func DriftFluxVoidFractionPropagate[T Float](values, stdDevs []T, corr [][]float64) (Result[T], error) {
	return driftFluxVoidFractionU[T]().propagate(values, stdDevs, corr)
}

// RouhaniAxelssonVoidFractionU is RouhaniAxelssonVoidFraction with a Measured for each real input.
func RouhaniAxelssonVoidFractionU[T Float](x Measured[T], phases MeasuredPhases[T], sigma, massFlux, g Measured[T]) (Result[T], error) {
	return rouhaniAxelssonU[T]().run(cat([]Measured[T]{x}, phases.parts(), []Measured[T]{sigma, massFlux, g}), nil, false)
}

// RouhaniAxelssonVoidFractionPropagate takes the 8 values and standard deviations and a correlation matrix.
func RouhaniAxelssonVoidFractionPropagate[T Float](values, stdDevs []T, corr [][]float64) (Result[T], error) {
	return rouhaniAxelssonU[T]().propagate(values, stdDevs, corr)
}

// GregoryScottVoidFractionU is GregoryScottVoidFraction with a Measured for each real input.
func GregoryScottVoidFractionU[T Float](x Measured[T], phases MeasuredPhases[T]) (Result[T], error) {
	return runSlip(gregoryScottU[T](), x, phases)
}

// GregoryScottVoidFractionPropagate takes the 5 values and standard deviations and a correlation matrix.
func GregoryScottVoidFractionPropagate[T Float](values, stdDevs []T, corr [][]float64) (Result[T], error) {
	return gregoryScottU[T]().propagate(values, stdDevs, corr)
}

// NicklinWilkesDavidsonVoidFractionU is NicklinWilkesDavidsonVoidFraction with a Measured for each real input.
func NicklinWilkesDavidsonVoidFractionU[T Float](x Measured[T], phases MeasuredPhases[T], massFlux, diameter, g Measured[T]) (Result[T], error) {
	return nicklinU[T]().run(cat([]Measured[T]{x}, phases.parts(), []Measured[T]{massFlux, diameter, g}), nil, false)
}

// NicklinWilkesDavidsonVoidFractionPropagate takes the 8 values and standard deviations and a correlation matrix.
func NicklinWilkesDavidsonVoidFractionPropagate[T Float](values, stdDevs []T, corr [][]float64) (Result[T], error) {
	return nicklinU[T]().propagate(values, stdDevs, corr)
}

// DixVoidFractionU is DixVoidFraction with a Measured for each real input.
func DixVoidFractionU[T Float](x Measured[T], phases MeasuredPhases[T], sigma, massFlux, g Measured[T]) (Result[T], error) {
	return dixU[T]().run(cat([]Measured[T]{x}, phases.parts(), []Measured[T]{sigma, massFlux, g}), nil, false)
}

// DixVoidFractionPropagate takes the 8 values and standard deviations and a correlation matrix.
func DixVoidFractionPropagate[T Float](values, stdDevs []T, corr [][]float64) (Result[T], error) {
	return dixU[T]().propagate(values, stdDevs, corr)
}

// RouhaniAxelsson2VoidFractionU is RouhaniAxelsson2VoidFraction with a Measured for each real input.
func RouhaniAxelsson2VoidFractionU[T Float](x Measured[T], phases MeasuredPhases[T], sigma, massFlux, diameter, g Measured[T]) (Result[T], error) {
	return rouhaniAxelsson2U[T]().run(cat([]Measured[T]{x}, phases.parts(), []Measured[T]{sigma, massFlux, diameter, g}), nil, false)
}

// RouhaniAxelsson2VoidFractionPropagate takes the 9 values and standard deviations and a correlation matrix.
func RouhaniAxelsson2VoidFractionPropagate[T Float](values, stdDevs []T, corr [][]float64) (Result[T], error) {
	return rouhaniAxelsson2U[T]().propagate(values, stdDevs, corr)
}
