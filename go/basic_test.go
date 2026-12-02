package fluidtwophase

import (
	"errors"
	"math"
	"testing"
)

// Given each fixture type, replay all five functions with unchanged O/X/P rules.
func TestBasicReplay(t *testing.T) {
	t.Run("f64", replayBasic[float64])
	t.Run("f32", replayBasic[float32])
}

func replayBasic[T Float](t *testing.T) {
	t.Helper()
	for _, tc := range []struct {
		name         string
		f            func(T, Phases[T]) (T, error)
		rows, errors int
	}{
		{"homogeneous_void_fraction", HomogeneousVoidFraction[T], 81, 21},
		{"homogeneous_density", HomogeneousDensity[T], 81, 21},
		{"mcadams_viscosity", McadamsViscosity[T], 81, 21},
		{"lockhart_martinelli_xtt", LockhartMartinelliXtt[T], 81, 25},
	} {
		r := replayQuality(t, tc.name, tc.f)
		if r.rows != tc.rows || r.errorRows != tc.errors {
			t.Errorf("%s: %+v", tc.name, r)
		}
	}
	r := replaySlip(t, "slip_void_fraction", SlipVoidFraction[T])
	if r.rows != 205 || r.errorRows != 25 {
		t.Errorf("slip: %+v", r)
	}
}

func basicPhases[T Float](t *testing.T) Phases[T] {
	t.Helper()
	p, err := NewPhases(T(958.35), T(0.5975), T(2.82e-4), T(1.227e-5))
	if err != nil {
		t.Fatal(err)
	}
	return p
}

func TestHomogeneousRelations(t *testing.T) {
	p := basicPhases[float64](t)
	for _, x := range []float64{1e-6, 0.01, 0.3, 0.9, 0.999} {
		a, ea := HomogeneousVoidFraction(x, p)
		rho, er := HomogeneousDensity(x, p)
		weighted := float64(a*p.RhoGas()) + float64((1-a)*p.RhoLiquid())
		s1, e1 := SlipVoidFraction(x, p, 1.5)
		s2, e2 := SlipVoidFraction(x, p, 3)
		if ea != nil || er != nil || e1 != nil || e2 != nil ||
			!within(math.Abs(weighted-rho), 64*eps[float64]()*p.RhoLiquid()) || !(s2 < s1 && s1 < a) {
			t.Errorf("x=%g: alpha=%g rho=%g weighted=%g slips=%g,%g errors=%v,%v,%v,%v", x, a, rho, weighted, s1, s2, ea, er, e1, e2)
		}
	}
}

func TestMcadamsViscosityBoundsAndLockhartMartinelliXtt(t *testing.T) {
	p := basicPhases[float64](t)
	last := math.MaxFloat64
	for _, x := range []float64{1e-9, 1e-3, 0.1, 0.5, 0.9, 1} {
		mu, em := McadamsViscosity(x, p)
		xtt, ex := LockhartMartinelliXtt(x, p)
		if em != nil || ex != nil || !(mu >= p.MuGas() && mu <= p.MuLiquid() && xtt < last) {
			t.Errorf("x=%g mu=%g xtt=%g errors=%v,%v", x, mu, xtt, em, ex)
		}
		last = xtt
	}
	_, err := LockhartMartinelliXtt(0, p)
	if !errors.Is(err, ErrNoValue) {
		t.Errorf("x=0: %v", err)
	}
	_, err = HomogeneousDensity(1.5, p)
	if !isError("InvalidInput:x", err) {
		t.Errorf("x=1.5: %v", err)
	}
}

func TestLockhartMartinelliXttF32AgreesWithF64(t *testing.T) {
	p32, err := NewPhases(float32(1260), float32(20.2), float32(2.4e-4), float32(1.1e-5))
	if err != nil {
		t.Fatal(err)
	}
	p64, err := NewPhases(float64(p32.RhoLiquid()), float64(p32.RhoGas()), float64(p32.MuLiquid()), float64(p32.MuGas()))
	if err != nil {
		t.Fatal(err)
	}
	for _, x := range []float32{1e-6, 0.05, 0.5, 0.95} {
		a, ea := LockhartMartinelliXtt(x, p32)
		b, eb := LockhartMartinelliXtt(float64(x), p64)
		if ea != nil || eb != nil || !within(math.Abs(float64(a)-b), 64*eps[float32]()*b) {
			t.Errorf("x=%g: %g vs %g, errors=%v,%v", x, a, b, ea, eb)
		}
	}
}

func TestBasicEndsOfTheQuality(t *testing.T) {
	p := basicPhases[float64](t)
	for _, tc := range []struct {
		f       func(float64, Phases[float64]) (float64, error)
		x, want float64
	}{
		{HomogeneousVoidFraction[float64], 0, 0},
		{HomogeneousVoidFraction[float64], 1, 1},
		{HomogeneousDensity[float64], 0, 958.35},
		{McadamsViscosity[float64], 1, 1.227e-5},
		{LockhartMartinelliXtt[float64], 1, 0},
	} {
		got, err := tc.f(tc.x, p)
		if err != nil || math.Float64bits(got) != math.Float64bits(tc.want) {
			t.Errorf("x=%g got=%g want=%g error=%v", tc.x, got, tc.want, err)
		}
	}
	_, err := SlipVoidFraction(0.5, p, 0)
	if !isError("InvalidInput:slip", err) {
		t.Errorf("slip=0: %v", err)
	}
	_, err = SlipVoidFraction(math.NaN(), p, 0)
	if !isError("InvalidInput:x", err) {
		t.Errorf("quality checked first: %v", err)
	}
}

func TestSlipVoidFractionOneIsHomogeneous(t *testing.T) {
	p, err := NewPhases(float32(1260), float32(20.2), float32(2.4e-4), float32(1.1e-5))
	if err != nil {
		t.Fatal(err)
	}
	for _, x := range []float32{0, 1e-6, 0.1, 0.5, 0.9, 1} {
		a, ea := SlipVoidFraction(x, p, 1)
		b, eb := HomogeneousVoidFraction(x, p)
		if ea != nil || eb != nil || math.Float32bits(a) != math.Float32bits(b) {
			t.Errorf("x=%g: %g vs %g, errors=%v,%v", x, a, b, ea, eb)
		}
	}
}
