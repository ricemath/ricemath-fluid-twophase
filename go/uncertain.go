package fluidtwophase

import (
	"errors"
	"fmt"
	"math"
)

// Measured is a real input with its standard deviation (the unit of Value).
type Measured[T Float] struct{ Value, StdDev T }

// NewMeasured makes a measured number. A negative, infinite or NaN stdDev gives *BadStdDevError.
func NewMeasured[T Float](value, stdDev T) (Measured[T], error) {
	if !isFinite(stdDev) || stdDev < 0 {
		return Measured[T]{}, &BadStdDevError{}
	}
	return Measured[T]{Value: value, StdDev: stdDev}, nil
}

// Exact makes a number with standard deviation 0.
func Exact[T Float](value T) Measured[T] { return Measured[T]{Value: value} }

// BadStdDevError reports a standard deviation that is negative, infinite or NaN.
type BadStdDevError struct{ Input string }

func (e *BadStdDevError) Error() string {
	if e.Input == "" {
		return "std_dev is negative, infinite or NaN"
	}
	return "std_dev of input " + e.Input + " is negative, infinite or NaN"
}

// Is reports whether target is ErrInvalidInput.
func (e *BadStdDevError) Is(target error) bool { return target == ErrInvalidInput }

// BadCorrelationError reports a correlation matrix that is not valid.
type BadCorrelationError struct{ Reason string }

func (e *BadCorrelationError) Error() string { return "correlation matrix " + e.Reason }

// Is reports whether target is ErrInvalidInput.
func (e *BadCorrelationError) Is(target error) bool { return target == ErrInvalidInput }

// UnavailableError reports an output that has no correct standard deviation.
type UnavailableError struct{ Reason string }

func (e *UnavailableError) Error() string { return "unavailable: " + e.Reason }

// Is reports whether target is ErrNoValue.
func (e *UnavailableError) Is(target error) bool { return target == ErrNoValue }

// WarningKindNearLimit marks a nominal value within two standard deviations of a range or a seam.
const WarningKindNearLimit = "near_limit"

// Warning names an input and the kind of the warning.
type Warning struct{ Kind, Input string }

// String returns "near_limit: input".
func (w Warning) String() string { return w.Kind + ": " + w.Input }

// Result is one output with its standard deviation and the full gradient (one entry per input,
// also for an exact input). When Err is not nil the output is unavailable: Value and StdDev are NaN.
type Result[T Float] struct {
	Value, StdDev T
	Gradient      []T
	Warning       *Warning
	Err           error
}

// String returns "value +/- std_dev", then the warning or the error when there is one.
func (r Result[T]) String() string {
	s := fmt.Sprintf("%v +/- %v", r.Value, r.StdDev)
	if r.Warning != nil {
		s += " (warning: " + r.Warning.String() + ")"
	}
	if r.Err != nil {
		s += " (" + r.Err.Error() + ")"
	}
	return s
}

// Meta names the inputs of one function and gives their valid ranges [Lo, Hi]. Nil Lo or Hi means unbounded.
type Meta struct {
	Names  []string
	Lo, Hi []float64
}

const corrTol = 1e-12

// CheckCorrelation checks a square correlation matrix: finite, symmetric, unit diagonal, positive semidefinite.
func CheckCorrelation(r [][]float64) error {
	n := len(r)
	bad := func(reason string) error { return &BadCorrelationError{Reason: reason} }
	for i := range r {
		if len(r[i]) != n {
			return bad("is not square")
		}
	}
	for i := 0; i < n; i++ {
		for j := 0; j < n; j++ {
			if math.IsNaN(r[i][j]) || math.IsInf(r[i][j], 0) {
				return bad("has a value that is not finite")
			}
			if r[i][j] != r[j][i] {
				return bad("is not symmetric")
			}
		}
		if r[i][i] != 1 {
			return bad("has a diagonal other than 1")
		}
	}
	l := make([][]float64, n)
	for i := range l {
		l[i] = make([]float64, n)
	}
	for j := 0; j < n; j++ {
		s := r[j][j]
		for k := 0; k < j; k++ {
			s -= l[j][k] * l[j][k]
		}
		if s < -corrTol {
			return bad("is not positive semidefinite")
		}
		d := math.Sqrt(math.Max(s, 0))
		for i := j + 1; i < n; i++ {
			t := r[i][j]
			for k := 0; k < j; k++ {
				t -= l[i][k] * l[j][k]
			}
			if d > corrTol {
				l[i][j] = t / d
			} else if math.Abs(t) > 1e-9 {
				return bad("is not positive semidefinite")
			}
		}
		l[j][j] = d
	}
	return nil
}

// stdOf returns sqrt(sum g[i] g[j] u[i] u[j] r[i][j]); r nil means the identity.
// An input with u = 0 contributes nothing, even when its gradient is not finite.
func stdOf(g, u []float64, r [][]float64) float64 {
	v := 0.0
	for i := range g {
		for j := range g {
			if !(u[i] > 0 && u[j] > 0) {
				continue
			}
			c := 0.0
			if r != nil {
				c = r[i][j]
			} else if i == j {
				c = 1
			}
			v += g[i] * g[j] * u[i] * u[j] * c
		}
	}
	return math.Sqrt(math.Max(v, 0))
}

// ValidateStdDevs returns a *BadStdDevError naming the first input whose standard deviation is invalid.
func ValidateStdDevs[T Float](m []Measured[T], names []string) error {
	for i, x := range m {
		if !isFinite(x.StdDev) || x.StdDev < 0 {
			e := &BadStdDevError{}
			if i < len(names) {
				e.Input = names[i]
			}
			return e
		}
	}
	return nil
}

// Side is one branch of a formula at a seam: the output value and its full gradient.
type Side[T Float] struct {
	Value    T
	Gradient []T
}

// Seam is a formula seam. Margin holds the branch-deciding quantity minus its threshold (value and
// gradient); the seam is near when |Margin.Value| <= 2 standard deviations of that quantity.
// Other is the output on the other side of the seam.
type Seam[T Float] struct {
	Input  string
	Margin Side[T]
	Other  Side[T]
}

// SeamStepRatio is the largest output step s, as a fraction of the side uncertainty u, that is treated as continuous.
const SeamStepRatio = 0.01

func f64s[T Float](v []T) []float64 {
	out := make([]float64, len(v))
	for i, x := range v {
		out[i] = float64(x)
	}
	return out
}

func unavailable[T Float](n int, err error) Result[T] {
	nan := T(math.NaN())
	g := make([]T, n)
	for i := range g {
		g[i] = nan
	}
	return Result[T]{Value: nan, StdDev: nan, Gradient: g, Err: err}
}

// Propagate computes the standard deviation of one output. selected is the nominal side (value and
// full gradient); plainErr is the error of the plain call and is returned unchanged; corr is nil for
// the identity; seams lists the seams of the output. The error is the function error: a plain error,
// a bad standard deviation, a bad correlation matrix, or an unavailable output.
func Propagate[T Float](m []Measured[T], corr [][]float64, meta Meta, selected Side[T], plainErr error, seams []Seam[T]) (Result[T], error) {
	res := PropagateOutput(m, corr, meta, selected, plainErr, seams)
	return res, res.Err
}

// PropagateOutput is Propagate for one output of several: an unavailable output is returned with Err
// set, and the errors of the call itself (plain, std_dev, correlation) are also in Err. Use Classify
// to turn a set of such results into the function error.
func PropagateOutput[T Float](m []Measured[T], corr [][]float64, meta Meta, selected Side[T], plainErr error, seams []Seam[T]) Result[T] {
	n := len(m)
	if err := ValidateStdDevs(m, meta.Names); err != nil {
		return unavailable[T](n, err)
	}
	if corr != nil {
		if len(corr) != n {
			return unavailable[T](n, &BadCorrelationError{Reason: "has the wrong size"})
		}
		if err := CheckCorrelation(corr); err != nil {
			return unavailable[T](n, err)
		}
	}
	if plainErr != nil {
		return unavailable[T](n, plainErr)
	}
	if len(selected.Gradient) != n {
		return unavailable[T](n, &InvalidInputError{Name: "gradient", Reason: "length differs from the number of inputs"})
	}
	u := make([]float64, n)
	for i := range m {
		u[i] = float64(m[i].StdDev)
	}
	g := f64s(selected.Gradient)
	for i := range g {
		if (math.IsNaN(g[i]) || math.IsInf(g[i], 0)) && u[i] > 0 {
			return unavailable[T](n, &UnavailableError{Reason: "no finite single slope for input " + nameAt(meta, i)})
		}
	}
	std := stdOf(g, u, corr)
	warn := rangeWarning(m, u, meta)
	scale := 1.0
	if near := nearSeams(u, corr, seams); len(near) > 0 {
		total, err := seamStd(float64(selected.Value), g, u, corr, std, near)
		if err != nil {
			return unavailable[T](n, err)
		}
		if std > 0 {
			scale = total / std
		}
		std = total
		warn = &Warning{Kind: WarningKindNearLimit, Input: near[0].Input}
	}
	out := make([]T, n)
	for i := range g {
		out[i] = T(g[i] * scale)
	}
	if math.IsNaN(std) || math.IsInf(std, 0) {
		return unavailable[T](n, &UnavailableError{Reason: "the standard deviation is not finite"})
	}
	return Result[T]{Value: selected.Value, StdDev: T(std), Gradient: out, Warning: warn}
}

func nameAt(m Meta, i int) string {
	if i < len(m.Names) {
		return m.Names[i]
	}
	return fmt.Sprintf("#%d", i)
}

func nearSeams[T Float](u []float64, corr [][]float64, seams []Seam[T]) []Seam[T] {
	var near []Seam[T]
	for _, s := range seams {
		sd := stdOf(f64s(s.Margin.Gradient), u, corr)
		if math.Abs(float64(s.Margin.Value)) <= 2*sd {
			near = append(near, s)
		}
	}
	return near
}

// Classify gives the function error of a set of outputs: the error of the unavailable output when
// there is only one output, or when all outputs are lost. With some usable outputs it returns nil.
func Classify[T Float](rs []Result[T]) error {
	var first error
	lost := 0
	for _, r := range rs {
		if r.Err != nil {
			lost++
			if first == nil {
				first = r.Err
			}
		}
	}
	if lost > 0 && (len(rs) == 1 || lost == len(rs)) {
		var u *UnavailableError
		if errors.As(first, &u) {
			return u
		}
		return first
	}
	return nil
}

func rangeWarning[T Float](m []Measured[T], u []float64, meta Meta) *Warning {
	for i := range m {
		v := float64(m[i].Value)
		lo, hi := math.Inf(-1), math.Inf(1)
		if i < len(meta.Lo) {
			lo = meta.Lo[i]
		}
		if i < len(meta.Hi) {
			hi = meta.Hi[i]
		}
		if u[i] > 0 && (v-2*u[i] < lo || v+2*u[i] > hi) {
			return &Warning{Kind: WarningKindNearLimit, Input: nameAt(meta, i)}
		}
	}
	return nil
}

// seamStd compares the selected side and every combination of flipped near seams, each with its full
// correlated gradient. It returns u+s (u the largest side uncertainty, s the largest value step), or an
// error when s is more than SeamStepRatio*u.
func seamStd[T Float](sel float64, g, u []float64, corr [][]float64, std float64, near []Seam[T]) (float64, error) {
	maxU, step := std, 0.0
	// every non-empty subset of the near seams flips to its other side; the changes add
	for mask := 1; mask < 1<<len(near); mask++ {
		val, grad := sel, append([]float64(nil), g...)
		for k, s := range near {
			if mask>>k&1 == 1 {
				val += float64(s.Other.Value) - sel
				for i := range grad {
					grad[i] += float64(s.Other.Gradient[i]) - g[i]
				}
			}
		}
		maxU = math.Max(maxU, stdOf(grad, u, corr))
		step = math.Max(step, math.Abs(val-sel))
	}
	if step > SeamStepRatio*maxU {
		return 0, &UnavailableError{Reason: "the value jumps at the seam of input " + near[0].Input}
	}
	return maxU + step, nil
}
