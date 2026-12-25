package fluidtwophase

import (
	"errors"
	"math"
	"testing"
)

// Given the basic functions, when the U and Propagate forms run, then the nominal value has the
// bits of the plain call and each gradient component agrees with a central difference.
func TestBasicUValueAndGradient(t *testing.T) {
	vals := []float64{0.3, 800, 5, 2e-4, 1.5e-5, 2.5}
	type fn struct {
		name  string
		n     int
		plain func(v []float64) (float64, error)
		prop  propFn
	}
	ph := func(v []float64) Phases[float64] {
		p, err := NewPhases(v[1], v[2], v[3], v[4])
		if err != nil {
			t.Fatalf("phases: %v", err)
		}
		return p
	}
	fns := []fn{
		{"slip", 6, func(v []float64) (float64, error) { return SlipVoidFraction(v[0], ph(v), v[5]) }, SlipVoidFractionPropagate[float64]},
		{"hvf", 5, func(v []float64) (float64, error) { return HomogeneousVoidFraction(v[0], ph(v)) }, HomogeneousVoidFractionPropagate[float64]},
		{"hd", 5, func(v []float64) (float64, error) { return HomogeneousDensity(v[0], ph(v)) }, HomogeneousDensityPropagate[float64]},
		{"mu", 5, func(v []float64) (float64, error) { return McadamsViscosity(v[0], ph(v)) }, McadamsViscosityPropagate[float64]},
		{"xtt", 5, func(v []float64) (float64, error) { return LockhartMartinelliXtt(v[0], ph(v)) }, LockhartMartinelliXttPropagate[float64]},
	}
	for _, f := range fns {
		v := append([]float64(nil), vals[:f.n]...)
		sd := make([]float64, f.n)
		for i := range sd {
			sd[i] = v[i] * 0.01
		}
		r, err := f.prop(v, sd, nil)
		want, wantErr := f.plain(v)
		if wantErr != nil {
			t.Fatalf("%s: plain: %v", f.name, wantErr)
		}
		if err != nil || math.Float64bits(r.Value) != math.Float64bits(want) || r.StdDev <= 0 || len(r.Gradient) != f.n {
			t.Fatalf("%s: %v %v", f.name, r, err)
		}
		for i := range v {
			h := v[i] * 1e-6
			up := append([]float64(nil), v...)
			dn := append([]float64(nil), v...)
			up[i] += h
			dn[i] -= h
			a, errUp := f.plain(up)
			b, errDn := f.plain(dn)
			if errUp != nil || errDn != nil {
				t.Fatalf("%s: finite difference: %v %v", f.name, errUp, errDn)
			}
			fd := (a - b) / (2 * h)
			if math.Abs(fd-r.Gradient[i]) > 1e-5*math.Max(math.Abs(fd), math.Abs(want)/v[i]) {
				t.Errorf("%s input %d: gradient %g, difference %g", f.name, i, r.Gradient[i], fd)
			}
		}
		// all inputs exact: zero uncertainty
		z, err := f.prop(v, make([]float64, f.n), nil)
		if err != nil || z.StdDev != 0 {
			t.Errorf("%s exact: %v %v", f.name, z, err)
		}
	}
}

// Given invalid inputs, when a basic U function runs, then the typed error names the input.
func TestBasicUDiagnostics(t *testing.T) {
	m := func(v float64) Measured[float64] { return Measured[float64]{Value: v, StdDev: v * 0.01} }
	p, err := NewMeasuredPhases(m(800), m(5), m(2e-4), m(1.5e-5))
	if err != nil {
		t.Fatal(err)
	}
	_, err = HomogeneousDensityU(m(1.5), p)
	var in *InvalidInputError
	if !errors.As(err, &in) || in.Name != "x" {
		t.Fatalf("x range: %v", err)
	}
	_, err = SlipVoidFractionU(m(0.3), p, Measured[float64]{Value: -1, StdDev: 0.1})
	if !errors.As(err, &in) || in.Name != "slip" {
		t.Fatalf("slip: %v", err)
	}
	// x = 0: the Xtt value is not finite, so the result is unavailable
	r, err := LockhartMartinelliXttU(Measured[float64]{Value: 0, StdDev: 0.01}, p)
	var no *NoValueError
	var un *UnavailableError
	if err == nil || !math.IsNaN(r.Value) || (!errors.As(err, &no) && !errors.As(err, &un) && !errors.As(err, &in)) {
		t.Fatalf("xtt at x=0: %v %v", r, err)
	}
	_, err = McadamsViscosityPropagate([]float64{0.3, 800, 5, 2e-4, 1.5e-5}, []float64{-1, 0, 0, 0, 0}, nil)
	var bs *BadStdDevError
	if !errors.As(err, &bs) || bs.Input != "x" {
		t.Fatalf("bad std dev: %v", err)
	}
}
