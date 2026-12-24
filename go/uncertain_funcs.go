package fluidtwophase

import "math"

// ufunc describes one in-scope function for the shared propagation code: the plain call, the
// partial derivatives in float64 at the nominal point, the input names and ranges, and the seams.
type ufunc[T Float] struct {
	names []string
	// meta returns the ranges of the inputs for the nominal values a (nil: all inputs from 0 to infinity).
	meta  func(a []float64) Meta
	plain func(v []T) (T, error)
	grad  func(a []float64) []float64
	// gradF is used instead of grad when set; f is the plain value as float64 (NaN after a plain error).
	gradF func(a []float64, f float64) []float64
	seams func(v []T, a []float64) []Seam[T]
	// seamsU is used for seams that need the standard deviations (checked) and the correlation matrix.
	seamsU func(a, u []float64, corr [][]float64) []Seam[T]
}

func (f ufunc[T]) run(m []Measured[T], corr [][]float64, strict bool) (Result[T], error) {
	n := len(f.names)
	if len(m) != n {
		return unavailable[T](n, &InvalidInputError{Name: "inputs", Reason: "wrong number of inputs"}), &InvalidInputError{Name: "inputs", Reason: "wrong number of inputs"}
	}
	v := make([]T, n)
	a := make([]float64, n)
	for i := range m {
		v[i] = m[i].Value
		a[i] = float64(m[i].Value)
	}
	var meta Meta
	if f.meta != nil {
		meta = f.meta(a)
	} else {
		meta = rangeMeta(f.names, a, nil, nil, nil)
	}
	val, perr := f.plain(v)
	var g []float64
	if f.gradF != nil {
		fv := math.NaN()
		if perr == nil {
			fv = float64(val)
		}
		g = f.gradF(a, fv)
	} else {
		g = f.grad(a)
	}
	gt := make([]T, n)
	for i := range g {
		gt[i] = T(g[i])
	}
	var seams []Seam[T]
	if f.seams != nil && perr == nil {
		seams = f.seams(v, a)
	}
	if perr == nil {
		seams = f.checkedSeams(m, a, corr, seams)
	}
	res := PropagateOutput(m, corr, meta, Side[T]{Value: val, Gradient: gt}, perr, seams)
	if res.Err == nil && strict {
		for i := range g {
			if math.IsNaN(g[i]) || math.IsInf(g[i], 0) {
				res = unavailable[T](n, &UnavailableError{Reason: "no finite single slope for input " + f.names[i]})
				break
			}
		}
	}
	return res, Classify([]Result[T]{res})
}

// checkedSeams replaces the seams with those that need the standard deviations, when these inputs
// and the correlation matrix are valid.
func (f ufunc[T]) checkedSeams(m []Measured[T], a []float64, corr [][]float64, seams []Seam[T]) []Seam[T] {
	n := len(f.names)
	if f.seamsU == nil || ValidateStdDevs(m, f.names) != nil ||
		(corr != nil && (len(corr) != n || CheckCorrelation(corr) != nil)) {
		return seams
	}
	u := make([]float64, n)
	for i := range m {
		u[i] = float64(m[i].StdDev)
	}
	return f.seamsU(a, u, corr)
}

func (f ufunc[T]) propagate(values, stdDevs []T, corr [][]float64) (Result[T], error) {
	n := len(f.names)
	if len(values) != n || len(stdDevs) != n {
		e := &InvalidInputError{Name: "inputs", Reason: "wrong number of inputs"}
		return unavailable[T](n, e), e
	}
	m := make([]Measured[T], n)
	for i := range m {
		m[i] = Measured[T]{Value: values[i], StdDev: stdDevs[i]}
	}
	return f.run(m, corr, true)
}

// rangeMeta builds the ranges of the inputs: 0 to infinity by default. phases lists the index of each
// block of four phase inputs (rho_liquid, rho_gas, mu_liquid, mu_gas); unit lists inputs with the range
// 0 to 1; lows sets other lower limits.
func rangeMeta(names []string, a []float64, phases, unit []int, lows map[int]float64) Meta {
	lo := make([]float64, len(names))
	hi := make([]float64, len(names))
	for i := range hi {
		hi[i] = math.Inf(1)
	}
	for _, p := range phases {
		lo[p] = a[p+1]
		hi[p+1] = a[p]
		lo[p+2] = a[p+3]
		hi[p+3] = a[p+2]
	}
	for _, i := range unit {
		hi[i] = 1
	}
	for i, v := range lows {
		lo[i] = v
	}
	return Meta{Names: names, Lo: lo, Hi: hi}
}

// MeasuredPhases holds the four phase properties, each with a standard deviation.
type MeasuredPhases[T Float] struct {
	nominal                            Phases[T]
	RhoLiquid, RhoGas, MuLiquid, MuGas Measured[T]
}

// NewMeasuredPhases checks the nominal values as NewPhases does.
func NewMeasuredPhases[T Float](rhoLiquid, rhoGas, muLiquid, muGas Measured[T]) (MeasuredPhases[T], error) {
	p, err := NewPhases(rhoLiquid.Value, rhoGas.Value, muLiquid.Value, muGas.Value)
	if err != nil {
		return MeasuredPhases[T]{}, err
	}
	return MeasuredPhases[T]{p, rhoLiquid, rhoGas, muLiquid, muGas}, nil
}

// Phases returns the nominal values as a plain Phases.
func (p MeasuredPhases[T]) Phases() Phases[T] { return p.nominal }

func (p MeasuredPhases[T]) parts() []Measured[T] {
	return []Measured[T]{p.RhoLiquid, p.RhoGas, p.MuLiquid, p.MuGas}
}

var phaseNames = []string{"rho_liquid", "rho_gas", "mu_liquid", "mu_gas"}

func cat[X any](parts ...[]X) []X {
	var out []X
	for _, p := range parts {
		out = append(out, p...)
	}
	return out
}
