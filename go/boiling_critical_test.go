package fluidtwophase

import (
	"errors"
	"math"
	"strings"
	"testing"

	"ricemath.com/fluid-twophase/internal/fixture"
)

// extraCall dispatches a function name of the boiling and critical fixtures.
func extraCall[T Float](name string, a []T) (T, bool, error) {
	var y T
	var err error
	switch name {
	case "thom_void_fraction":
		y, err = ThomVoidFraction(a[0], a[1])
	case "thom_boiling_superheat":
		y, err = ThomBoilingSuperheat(a[0], a[1])
	case "cooper_pool_boiling_htc":
		y, err = CooperPoolBoilingHTC(a[0], a[1], a[2], a[3])
	case "chen_enhancement_factor":
		y, err = ChenEnhancementFactor(a[0])
	case "chen_suppression_factor":
		y, err = ChenSuppressionFactor(a[0])
	case "nusselt_vertical_condensation_htc":
		y, err = NusseltVerticalCondensationHTC(a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7])
	case "shah_condensation_htc":
		y, err = ShahCondensationHTC(a[0], a[1], a[2])
	case "critical_pressure_ratio_leung":
		y, err = CriticalPressureRatioLeung(a[0])
	case "critical_mass_flux_leung":
		y, err = CriticalMassFluxLeung(a[0], a[1], a[2])
	case "critical_slip_ratio_fauske":
		y, err = CriticalSlipRatioFauske(a[0], a[1])
	case "critical_slip_ratio_moody":
		y, err = CriticalSlipRatioMoody(a[0], a[1])
	case "fitting_multiplier_homogeneous":
		y, err = FittingMultiplierHomogeneous(a[0], a[1], a[2])
	case "fitting_multiplier_chisholm":
		y, err = FittingMultiplierChisholm(a[0], a[1], a[2], a[3])
	default:
		return 0, false, nil
	}
	return y, true, err
}

// replayExtra replays one fixture file with the Rust rule of its row: the boiling file
// bound is k*eps*scale; the critical file bound is a relative 1e-12 (Leung) or 1e-14.
func replayExtra[T Float](t *testing.T, file string, boiling bool) (values, errorRows int) {
	t.Helper()
	table, err := fixture.Read("testdata/fixtures/" + file)
	if err != nil {
		t.Fatal(err)
	}
	for _, row := range table.Rows {
		name := row[table.Col("function")]
		a := args[T](table, row)
		y, known, err := extraCall(name, a)
		if !known {
			continue
		}
		at := file + " " + name + " " + row[table.Col("args")]
		if want, ok := strings.CutPrefix(row[table.Col("error")], "InvalidInput:"); ok {
			var input *InvalidInputError
			checkTest(t, errors.As(err, &input) && input.Name == want, "%s: expected %s, got %v", at, want, err)
			errorRows++
			continue
		}
		if err != nil {
			t.Errorf("%s: unexpected error %v", at, err)
			continue
		}
		o := num(row[table.Col("o")])
		var bound float64
		switch {
		case boiling:
			bound = num(row[table.Col("k")]) * eps[T]() * num(row[table.Col("scale")])
		case strings.HasPrefix(name, "critical_pressure") || strings.HasPrefix(name, "critical_mass"):
			bound = 1e-12 * math.Abs(o)
		default:
			bound = 1e-14 * math.Abs(o)
		}
		checkTest(t, within(math.Abs(float64(y)-o), bound), "%s: got %g want %g bound %g", at, y, o, bound)
		values++
	}
	return values, errorRows
}

func TestBoilingCondensationReplayF64(t *testing.T) {
	v, e := replayExtra[float64](t, "boiling_condensation.tsv", true)
	checkTest(t, v > 0 && e > 0, "rows %d error rows %d", v, e)
}

func TestBoilingCondensationReplayF32(t *testing.T) {
	v, e := replayExtra[float32](t, "boiling_condensation_f32.tsv", true)
	checkTest(t, v > 0 && e > 0, "rows %d error rows %d", v, e)
}

func TestCriticalFittingsReplay(t *testing.T) {
	v, e := replayExtra[float64](t, "critical_fittings.tsv", false)
	checkTest(t, v >= 80 && e >= 40, "rows %d error rows %d", v, e)
}

func TestLeungWOneGivesExpMinusHalf(t *testing.T) {
	r, err := CriticalPressureRatioLeung(1.0)
	checkTest(t, err == nil && within(math.Abs(r-math.Exp(-0.5)), 1e-12*r), "got %g, %v", r, err)
}

func TestChisholmBOneEqualsHomogeneous(t *testing.T) {
	for _, x := range []float64{0, 0.2, 0.5, 1} {
		h, e1 := FittingMultiplierHomogeneous(x, 800.0, 20.0)
		c, e2 := FittingMultiplierChisholm(x, 800.0, 20.0, 1.0)
		checkTest(t, e1 == nil && e2 == nil && within(math.Abs(h-c), 1e-14*h), "x=%g: %g %g", x, h, c)
	}
}

func TestFauskeAndMoodyDiffer(t *testing.T) {
	f, e1 := CriticalSlipRatioFauske(1000.0, 1.0)
	m, e2 := CriticalSlipRatioMoody(1000.0, 1.0)
	checkTest(t, e1 == nil && e2 == nil && f > 3*m, "fauske %g moody %g", f, m)
}

func TestThomVoidFractionLimits(t *testing.T) {
	for x, want := range map[float64]float64{0: 0, 1: 1} {
		y, err := ThomVoidFraction(x, 5.0)
		checkTest(t, err == nil && y == want, "x=%g: %g, %v", x, y, err)
	}
	_, err := NusseltVerticalCondensationHTC(1.0, 2.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0)
	checkTest(t, errors.Is(err, ErrInvalidInput), "gas denser than liquid: %v", err)
}
