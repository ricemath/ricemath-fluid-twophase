package fluidtwophase

func inverseMomentumDensity(x, alpha, rl, rg float64) (inverse float64, partials [4]float64) {
	w := 1.0 - x
	s := x*x/(alpha*rg) + w*w/((1.0-alpha)*rl)
	return s, [4]float64{
		2.0*x/(alpha*rg) - 2.0*w/((1.0-alpha)*rl),
		-x*x/(alpha*alpha*rg) + w*w/((1.0-alpha)*(1.0-alpha)*rl),
		-w * w / ((1.0 - alpha) * rl * rl),
		-x * x / (alpha * rg * rg),
	}
}

func inverseHomogeneousDensity(x, rl, rg float64) (inverse float64, partials [3]float64) {
	return x/rg + (1.0-x)/rl, [3]float64{1.0/rg - 1.0/rl, -(1.0 - x) / (rl * rl), -x / (rg * rg)}
}

var voidWeightedDensityNames = cat([]string{"alpha"}, phaseNames)

func voidWeightedDensityU[T Float]() ufunc[T] {
	return ufunc[T]{
		names: voidWeightedDensityNames,
		meta:  func(a []float64) Meta { return rangeMeta(voidWeightedDensityNames, a, []int{1}, []int{0}, nil) },
		plain: func(v []T) (T, error) {
			return usePhases(v[1:5], func(p Phases[T]) (T, error) { return VoidWeightedDensity(v[0], p) })
		},
		grad: func(a []float64) []float64 { return []float64{a[2] - a[1], 1.0 - a[0], a[0], 0, 0} },
	}
}

// VoidWeightedDensityU is VoidWeightedDensity with a Measured for each real input.
func VoidWeightedDensityU[T Float](alpha Measured[T], phases MeasuredPhases[T]) (Result[T], error) {
	return voidWeightedDensityU[T]().run(cat([]Measured[T]{alpha}, phases.parts()), nil, false)
}

// VoidWeightedDensityPropagate takes the 5 values and standard deviations and a correlation matrix.
func VoidWeightedDensityPropagate[T Float](values, stdDevs []T, corr [][]float64) (Result[T], error) {
	return voidWeightedDensityU[T]().propagate(values, stdDevs, corr)
}

var momentumDensityNames = cat([]string{"x", "alpha"}, phaseNames)

func momentumDensityU[T Float]() ufunc[T] {
	return ufunc[T]{
		names: momentumDensityNames,
		meta:  func(a []float64) Meta { return rangeMeta(momentumDensityNames, a, []int{2}, []int{0, 1}, nil) },
		plain: func(v []T) (T, error) {
			return usePhases(v[2:6], func(p Phases[T]) (T, error) { return MomentumDensity(v[0], v[1], p) })
		},
		grad: func(a []float64) []float64 {
			s, d := inverseMomentumDensity(a[0], a[1], a[2], a[3])
			k := -1.0 / (s * s)
			return []float64{k * d[0], k * d[1], k * d[2], k * d[3], 0, 0}
		},
	}
}

// MomentumDensityU is MomentumDensity with a Measured for each real input.
func MomentumDensityU[T Float](x, alpha Measured[T], phases MeasuredPhases[T]) (Result[T], error) {
	return momentumDensityU[T]().run(cat([]Measured[T]{x, alpha}, phases.parts()), nil, false)
}

// MomentumDensityPropagate takes the 6 values and standard deviations and a correlation matrix.
func MomentumDensityPropagate[T Float](values, stdDevs []T, corr [][]float64) (Result[T], error) {
	return momentumDensityU[T]().propagate(values, stdDevs, corr)
}

var accelerationNames = []string{
	"mass_flux", "x_in", "alpha_in", "rho_liquid_in", "rho_gas_in", "mu_liquid_in", "mu_gas_in",
	"x_out", "alpha_out", "rho_liquid_out", "rho_gas_out", "mu_liquid_out", "mu_gas_out",
}

func accelerationPressureChangeU[T Float]() ufunc[T] {
	return ufunc[T]{
		names: accelerationNames,
		meta:  func(a []float64) Meta { return rangeMeta(accelerationNames, a, []int{3, 9}, []int{1, 2, 7, 8}, nil) },
		plain: func(v []T) (T, error) {
			pin, err := NewPhases(v[3], v[4], v[5], v[6])
			if err != nil {
				return 0, err
			}
			pout, err := NewPhases(v[9], v[10], v[11], v[12])
			if err != nil {
				return 0, err
			}
			return AccelerationPressureChange(v[0], v[1], v[2], pin, v[7], v[8], pout)
		},
		grad: func(a []float64) []float64 {
			g := a[0]
			sIn, dIn := inverseMomentumDensity(a[1], a[2], a[3], a[4])
			sOut, dOut := inverseMomentumDensity(a[7], a[8], a[9], a[10])
			return []float64{
				2.0 * g * (sOut - sIn),
				-g * g * dIn[0], -g * g * dIn[1], -g * g * dIn[2], -g * g * dIn[3],
				0, 0,
				g * g * dOut[0], g * g * dOut[1], g * g * dOut[2], g * g * dOut[3],
				0, 0,
			}
		},
	}
}

// AccelerationPressureChangeU is AccelerationPressureChange with a Measured for each real input.
func AccelerationPressureChangeU[T Float](massFlux, xIn, alphaIn Measured[T], phasesIn MeasuredPhases[T], xOut, alphaOut Measured[T], phasesOut MeasuredPhases[T]) (Result[T], error) {
	return accelerationPressureChangeU[T]().run(cat([]Measured[T]{massFlux, xIn, alphaIn}, phasesIn.parts(), []Measured[T]{xOut, alphaOut}, phasesOut.parts()), nil, false)
}

// AccelerationPressureChangePropagate takes the 13 values and standard deviations and a correlation matrix.
func AccelerationPressureChangePropagate[T Float](values, stdDevs []T, corr [][]float64) (Result[T], error) {
	return accelerationPressureChangeU[T]().propagate(values, stdDevs, corr)
}

var homogeneousAccelerationNames = []string{
	"mass_flux", "x_in", "rho_liquid_in", "rho_gas_in", "mu_liquid_in", "mu_gas_in",
	"x_out", "rho_liquid_out", "rho_gas_out", "mu_liquid_out", "mu_gas_out",
}

func homogeneousAccelerationPressureChangeU[T Float]() ufunc[T] {
	return ufunc[T]{
		names: homogeneousAccelerationNames,
		meta: func(a []float64) Meta {
			return rangeMeta(homogeneousAccelerationNames, a, []int{2, 7}, []int{1, 6}, nil)
		},
		plain: func(v []T) (T, error) {
			pin, err := NewPhases(v[2], v[3], v[4], v[5])
			if err != nil {
				return 0, err
			}
			pout, err := NewPhases(v[7], v[8], v[9], v[10])
			if err != nil {
				return 0, err
			}
			return HomogeneousAccelerationPressureChange(v[0], v[1], pin, v[6], pout)
		},
		grad: func(a []float64) []float64 {
			g := a[0]
			sIn, dIn := inverseHomogeneousDensity(a[1], a[2], a[3])
			sOut, dOut := inverseHomogeneousDensity(a[6], a[7], a[8])
			out := make([]float64, 11)
			out[0] = 2.0 * g * (sOut - sIn)
			out[1], out[2], out[3] = -g*g*dIn[0], -g*g*dIn[1], -g*g*dIn[2]
			out[6], out[7], out[8] = g*g*dOut[0], g*g*dOut[1], g*g*dOut[2]
			return out
		},
	}
}

// HomogeneousAccelerationPressureChangeU is HomogeneousAccelerationPressureChange with a Measured for each real input.
func HomogeneousAccelerationPressureChangeU[T Float](massFlux, xIn Measured[T], phasesIn MeasuredPhases[T], xOut Measured[T], phasesOut MeasuredPhases[T]) (Result[T], error) {
	return homogeneousAccelerationPressureChangeU[T]().run(cat([]Measured[T]{massFlux, xIn}, phasesIn.parts(), []Measured[T]{xOut}, phasesOut.parts()), nil, false)
}

// HomogeneousAccelerationPressureChangePropagate takes the 11 values and standard deviations and a correlation matrix.
func HomogeneousAccelerationPressureChangePropagate[T Float](values, stdDevs []T, corr [][]float64) (Result[T], error) {
	return homogeneousAccelerationPressureChangeU[T]().propagate(values, stdDevs, corr)
}

var hydrostaticNames = cat([]string{"alpha"}, phaseNames, []string{"g", "sin_angle"})

func hydrostaticGradientU[T Float]() ufunc[T] {
	return ufunc[T]{
		names: hydrostaticNames,
		meta: func(a []float64) Meta {
			return rangeMeta(hydrostaticNames, a, []int{1}, []int{0, 6}, map[int]float64{6: -1})
		},
		plain: func(v []T) (T, error) {
			return usePhases(v[1:5], func(p Phases[T]) (T, error) { return HydrostaticGradient(v[0], p, v[5], v[6]) })
		},
		grad: func(a []float64) []float64 {
			alpha, rl, rg, g, s := a[0], a[1], a[2], a[5], a[6]
			density := alpha*rg + (1.0-alpha)*rl
			return []float64{(rg - rl) * g * s, (1.0 - alpha) * g * s, alpha * g * s, 0, 0, density * s, density * g}
		},
	}
}

// HydrostaticGradientU is HydrostaticGradient with a Measured for each real input.
func HydrostaticGradientU[T Float](alpha Measured[T], phases MeasuredPhases[T], g, sinAngle Measured[T]) (Result[T], error) {
	return hydrostaticGradientU[T]().run(cat([]Measured[T]{alpha}, phases.parts(), []Measured[T]{g, sinAngle}), nil, false)
}

// HydrostaticGradientPropagate takes the 7 values and standard deviations and a correlation matrix.
func HydrostaticGradientPropagate[T Float](values, stdDevs []T, corr [][]float64) (Result[T], error) {
	return hydrostaticGradientU[T]().propagate(values, stdDevs, corr)
}

var velocityNames = cat([]string{"x", "alpha"}, phaseNames, []string{"mass_flux"})

func velocityU[T Float](f func(T, T, Phases[T], T) (T, error), grad func(a []float64) []float64) ufunc[T] {
	return ufunc[T]{
		names: velocityNames,
		meta:  func(a []float64) Meta { return rangeMeta(velocityNames, a, []int{2}, []int{0, 1}, nil) },
		plain: func(v []T) (T, error) {
			return usePhases(v[2:6], func(p Phases[T]) (T, error) { return f(v[0], v[1], p, v[6]) })
		},
		grad: grad,
	}
}

func gasVelocityU[T Float]() ufunc[T] {
	return velocityU(GasVelocity[T], func(a []float64) []float64 {
		x, alpha, rg, g := a[0], a[1], a[3], a[6]
		v := g * x / (rg * alpha)
		return []float64{g / (rg * alpha), -v / alpha, 0, -v / rg, 0, 0, x / (rg * alpha)}
	})
}

func liquidVelocityU[T Float]() ufunc[T] {
	return velocityU(LiquidVelocity[T], func(a []float64) []float64 {
		x, alpha, rl, g := a[0], a[1], a[2], a[6]
		v := g * (1.0 - x) / (rl * (1.0 - alpha))
		return []float64{-g / (rl * (1.0 - alpha)), v / (1.0 - alpha), -v / rl, 0, 0, 0, (1.0 - x) / (rl * (1.0 - alpha))}
	})
}

// GasVelocityU is GasVelocity with a Measured for each real input.
func GasVelocityU[T Float](x, alpha Measured[T], phases MeasuredPhases[T], massFlux Measured[T]) (Result[T], error) {
	return gasVelocityU[T]().run(cat([]Measured[T]{x, alpha}, phases.parts(), []Measured[T]{massFlux}), nil, false)
}

// GasVelocityPropagate takes the 7 values and standard deviations and a correlation matrix.
func GasVelocityPropagate[T Float](values, stdDevs []T, corr [][]float64) (Result[T], error) {
	return gasVelocityU[T]().propagate(values, stdDevs, corr)
}

// LiquidVelocityU is LiquidVelocity with a Measured for each real input.
func LiquidVelocityU[T Float](x, alpha Measured[T], phases MeasuredPhases[T], massFlux Measured[T]) (Result[T], error) {
	return liquidVelocityU[T]().run(cat([]Measured[T]{x, alpha}, phases.parts(), []Measured[T]{massFlux}), nil, false)
}

// LiquidVelocityPropagate takes the 7 values and standard deviations and a correlation matrix.
func LiquidVelocityPropagate[T Float](values, stdDevs []T, corr [][]float64) (Result[T], error) {
	return liquidVelocityU[T]().propagate(values, stdDevs, corr)
}
