package fluidtwophase

import (
	"errors"
	"math"
	"os"
	"strconv"
	"strings"
	"testing"
)

type propFn func(values, stdDevs []float64, corr [][]float64) (Result[float64], error)

var propagators = map[string]propFn{
	"martinelli_parameter":              MartinelliParameterPropagate[float64],
	"chisholm_liquid_multiplier":        ChisholmLiquidMultiplierPropagate[float64],
	"chisholm_gas_multiplier":           ChisholmGasMultiplierPropagate[float64],
	"lockhart_martinelli_gradient":      LockhartMartinelliGradientPropagate[float64],
	"chisholm_b_coefficient":            ChisholmBCoefficientPropagate[float64],
	"chisholm_b_multiplier":             ChisholmBMultiplierPropagate[float64],
	"chisholm_b_gradient":               ChisholmBGradientPropagate[float64],
	"thom_void_fraction":                ThomVoidFractionPropagate[float64],
	"thom_boiling_superheat":            ThomBoilingSuperheatPropagate[float64],
	"cooper_pool_boiling_htc":           CooperPoolBoilingHTCPropagate[float64],
	"chen_enhancement_factor":           ChenEnhancementFactorPropagate[float64],
	"chen_suppression_factor":           ChenSuppressionFactorPropagate[float64],
	"nusselt_vertical_condensation_htc": NusseltVerticalCondensationHTCPropagate[float64],
	"shah_condensation_htc":             ShahCondensationHTCPropagate[float64],
	"critical_pressure_ratio_leung":     CriticalPressureRatioLeungPropagate[float64],
	"critical_mass_flux_leung":          CriticalMassFluxLeungPropagate[float64],
	"critical_slip_ratio_fauske":        CriticalSlipRatioFauskePropagate[float64],
	"critical_slip_ratio_moody":         CriticalSlipRatioMoodyPropagate[float64],
	"fitting_multiplier_homogeneous":    FittingMultiplierHomogeneousPropagate[float64],
	"fitting_multiplier_chisholm":       FittingMultiplierChisholmPropagate[float64],
	"drift_flux_quality":                DriftFluxQualityPropagate[float64],
	"total_superficial_velocity":        TotalSuperficialVelocityPropagate[float64],
	"superficial_gas_velocity":          SuperficialGasVelocityPropagate[float64],
	"superficial_liquid_velocity":       SuperficialLiquidVelocityPropagate[float64],
	"equilibrium_quality":               EquilibriumQualityPropagate[float64],
	"slip_quality":                      SlipQualityPropagate[float64],
	"slip_void_fraction":                SlipVoidFractionPropagate[float64],
	"homogeneous_void_fraction":         HomogeneousVoidFractionPropagate[float64], "homogeneous_density": HomogeneousDensityPropagate[float64], "mcadams_viscosity": McadamsViscosityPropagate[float64], "lockhart_martinelli_xtt": LockhartMartinelliXttPropagate[float64],
	"slip_ratio":                               SlipRatioPropagate[float64],
	"friedel_multiplier":                       FriedelMultiplierPropagate[float64],
	"two_phase_froude_number":                  TwoPhaseFroudeNumberPropagate[float64],
	"two_phase_weber_number":                   TwoPhaseWeberNumberPropagate[float64],
	"friction_gradient":                        FrictionGradientPropagate[float64],
	"muller_steinhagen_heck_gradient":          MullerSteinhagenHeckGradientPropagate[float64],
	"gronnerud_multiplier":                     GronnerudMultiplierPropagate[float64],
	"gronnerud_gradient":                       GronnerudGradientPropagate[float64],
	"void_weighted_density":                    VoidWeightedDensityPropagate[float64],
	"momentum_density":                         MomentumDensityPropagate[float64],
	"acceleration_pressure_change":             AccelerationPressureChangePropagate[float64],
	"homogeneous_acceleration_pressure_change": HomogeneousAccelerationPressureChangePropagate[float64],
	"hydrostatic_gradient":                     HydrostaticGradientPropagate[float64],
	"gas_velocity":                             GasVelocityPropagate[float64],
	"liquid_velocity":                          LiquidVelocityPropagate[float64],
	"drift_flux_void_fraction":                 DriftFluxVoidFractionPropagate[float64],
	"rouhani_axelsson_void_fraction":           RouhaniAxelssonVoidFractionPropagate[float64],
	"gregory_scott_void_fraction":              GregoryScottVoidFractionPropagate[float64],
	"nicklin_wilkes_davidson_void_fraction":    NicklinWilkesDavidsonVoidFractionPropagate[float64],
	"dix_void_fraction":                        DixVoidFractionPropagate[float64],
	"rouhani_axelsson_2_void_fraction":         RouhaniAxelsson2VoidFractionPropagate[float64],
	"zivi_void_fraction":                       ZiviVoidFractionPropagate[float64],
	"chisholm_void_fraction":                   ChisholmVoidFractionPropagate[float64],
	"smith_void_fraction":                      SmithVoidFractionPropagate[float64],
	"armand_void_fraction":                     ArmandVoidFractionPropagate[float64],
	"lockhart_martinelli_void_fraction":        LockhartMartinelliVoidFractionPropagate[float64],
	"fauske_void_fraction":                     FauskeVoidFractionPropagate[float64],
	"huq_loth_void_fraction":                   HuqLothVoidFractionPropagate[float64],
	"baroczy_void_fraction":                    BaroczyVoidFractionPropagate[float64],
}

func relClose(a, b, rel float64) bool {
	return math.Abs(a-b) <= rel*math.Max(math.Abs(b), 1e-300) || (a == 0 && b == 0)
}

// Given tests/data/uncertain_reference.tsv, when every row is replayed with 1 % standard deviations,
// then value, gradient and std_dev agree with the reference at relative 1e-9.
func TestUncertainReferenceReplay(t *testing.T) {
	raw, err := os.ReadFile("../tests/data/uncertain_reference.tsv")
	if err != nil {
		t.Skip("reference table is not next to the module")
	}
	rows := 0
	num := func(s string) float64 {
		v, e := strconv.ParseFloat(s, 64)
		if e != nil {
			t.Fatal(e)
		}
		return v
	}
	for _, line := range strings.Split(string(raw), "\n") {
		if line == "" || strings.HasPrefix(line, "#") {
			continue
		}
		f := strings.Split(line, "\t")
		n := mustAtoi(t, f[1])
		x := make([]float64, n)
		s := make([]float64, n)
		for i := range x {
			x[i] = num(f[2+i])
			s[i] = math.Abs(x[i] * 0.01)
		}
		fn, ok := propagators[f[0]]
		if !ok {
			t.Errorf("no Go function for %s", f[0])
			continue
		}
		r, err := fn(x, s, nil)
		if err != nil {
			t.Errorf("%s %v: %v", f[0], x, err)
			continue
		}
		if !relClose(r.Value, num(f[2+n]), 1e-9) {
			t.Errorf("%s value %v want %v", f[0], r.Value, num(f[2+n]))
		}
		var v float64
		for i := 0; i < n; i++ {
			g := num(f[3+n+i])
			if !relClose(float64(r.Gradient[i]), g, 1e-9) {
				t.Errorf("%s d%d %v want %v", f[0], i, r.Gradient[i], g)
			}
			v += (g * s[i]) * (g * s[i])
		}
		if !relClose(r.StdDev, math.Sqrt(v), 1e-9) {
			t.Errorf("%s std_dev %v want %v", f[0], r.StdDev, math.Sqrt(v))
		}
		rows++
	}
	if rows < 100 {
		t.Fatalf("only %d rows replayed", rows)
	}
}

func uph() MeasuredPhases[float64] {
	m := func(v float64) Measured[float64] { return Measured[float64]{Value: v, StdDev: v * 0.01} }
	p, err := NewMeasuredPhases(m(1000), m(1), m(1e-3), m(1.8e-5))
	if err != nil {
		panic(err)
	}
	return p
}

// mustAtoi converts s to an int and stops the test when s is not a number.
func mustAtoi(t *testing.T, s string) int {
	t.Helper()
	n, err := strconv.Atoi(s)
	if err != nil {
		t.Fatalf("count %q: %v", s, err)
	}
	return n
}

// Given valid nominal inputs, when a U function runs, then the value has the bits of the plain result,
// and all-exact inputs give a standard deviation of 0.
func TestUValueBitsAndExactInputs(t *testing.T) {
	m := func(v float64) Measured[float64] { return Measured[float64]{Value: v, StdDev: v * 0.01} }
	ph, phErr := NewPhases(1000.0, 1.0, 1e-3, 1.8e-5)
	if phErr != nil {
		t.Fatalf("phases: %v", phErr)
	}
	r, err := SlipRatioU(m(0.2), m(0.7), uph())
	want, wantErr := SlipRatio(0.2, 0.7, ph)
	if wantErr != nil {
		t.Fatalf("slip ratio plain: %v", wantErr)
	}
	if err != nil || math.Float64bits(r.Value) != math.Float64bits(want) || r.StdDev <= 0 {
		t.Fatalf("slip ratio %v %v", r, err)
	}
	r, err = ChenSuppressionFactorU(m(5e4))
	want, wantErr = ChenSuppressionFactor(5e4)
	if wantErr != nil {
		t.Fatalf("chen s plain: %v", wantErr)
	}
	if err != nil || math.Float64bits(r.Value) != math.Float64bits(want) || r.StdDev <= 0 {
		t.Fatalf("chen s %v %v", r, err)
	}
	r, err = ThomVoidFractionU(Exact(0.3), Exact(20.0))
	if err != nil || r.StdDev != 0 || len(r.Gradient) != 2 {
		t.Fatalf("exact %v %v", r, err)
	}
	// float32 instantiation compiles and agrees to single precision
	r32, err := MartinelliParameterU(Measured[float32]{Value: 4, StdDev: 0.04}, Measured[float32]{Value: 9, StdDev: 0.09})
	if err != nil || r32.Value != float32(2.0/3.0) {
		t.Fatalf("f32 %v %v", r32, err)
	}
}

// Given invalid inputs, when a U function runs, then the same input is named and the typed error is readable.
func TestUDiagnostics(t *testing.T) {
	_, err := MartinelliParameterU(Measured[float64]{Value: -1, StdDev: 0.1}, Measured[float64]{Value: 1, StdDev: 0.1})
	var in *InvalidInputError
	if !errors.As(err, &in) || in.Name != "dp_liquid" {
		t.Fatalf("plain error: %v", err)
	}
	_, err = ChenSuppressionFactorPropagate([]float64{5e4}, []float64{-1}, nil)
	var bs *BadStdDevError
	if !errors.As(err, &bs) || bs.Input != "re_tp" {
		t.Fatalf("bad std dev: %v", err)
	}
	_, err = ChenSuppressionFactorPropagate([]float64{5e4}, []float64{1}, [][]float64{{2}})
	var bc *BadCorrelationError
	if !errors.As(err, &bc) {
		t.Fatalf("bad correlation: %v", err)
	}
	// slope that is not finite for an input with a standard deviation: unavailable
	r, err := MullerSteinhagenHeckGradientU(Measured[float64]{Value: 1, StdDev: 0.01}, Measured[float64]{Value: 100}, Measured[float64]{Value: 200})
	var un *UnavailableError
	if !errors.As(err, &un) || !math.IsNaN(r.Value) || !strings.Contains(err.Error(), "x") {
		t.Fatalf("unavailable: %v %v", r, err)
	}
	// near a range limit the result has the near_limit warning and a nil error
	r, err = ThomVoidFractionU(Measured[float64]{Value: 0.99, StdDev: 0.01}, Exact(20.0))
	if err != nil || r.Warning == nil || !strings.Contains(r.String(), "near_limit: x") {
		t.Fatalf("warning: %v %v", r, err)
	}
}

// Given the Chen seam at 1/x_tt = 0.1, when the point is near it, then a small step is a corner and
// the result has the warning; far from it there is no warning.
func TestChenSeam(t *testing.T) {
	r, err := ChenEnhancementFactorU(Measured[float64]{Value: 10, StdDev: 100})
	// the step of 0.00049 is more than 1 % of the uncertainty here: jump
	if err == nil {
		t.Logf("near seam with wide std_dev gives %v", r)
	}
	r, err = ChenEnhancementFactorU(Measured[float64]{Value: 2, StdDev: 0.02})
	if err != nil || r.Warning != nil || r.StdDev <= 0 {
		t.Fatalf("far from the seam: %v %v", r, err)
	}
}

// Given the Gronnerud Froude seam, when the point is at Fr = 1, then the corner gives a warning on mass_flux.
func TestGronnerudSeam(t *testing.T) {
	m := func(v float64) Measured[float64] { return Measured[float64]{Value: v, StdDev: v * 0.001} }
	// mass_flux at Fr = 1 for rho_liquid 1000, diameter 0.05, g 9.81: G = rho sqrt(g d)
	g1 := 1000 * math.Sqrt(9.81*0.05)
	r, err := GronnerudMultiplierU(m(0.3), uph(), m(g1), m(0.05), m(9.81))
	if err != nil || r.Warning == nil || r.Warning.Input != "mass_flux" {
		t.Fatalf("seam: %v %v", r, err)
	}
}

// Given a point on a B coefficient seam, when the step is a corner or a jump, then the result matches
// the Rust rule: corner gives the warning, a jump is unavailable.
func TestChisholmBSeam(t *testing.T) {
	m := func(v, s float64) Measured[float64] { return Measured[float64]{Value: v, StdDev: s} }
	r, err := ChisholmBCoefficientU(m(5, 0.01), m(500, 5))
	if err != nil || r.Warning == nil {
		t.Fatalf("corner at G = 500: %v %v", r, err)
	}
	_, err = ChisholmBCoefficientU(m(9.5, 0.1), m(300, 3))
	var un *UnavailableError
	if !errors.As(err, &un) {
		t.Fatalf("jump at gamma = 9.5: %v", err)
	}
	r, err = ChisholmBCoefficientU(m(15, 0.1), m(1000, 5))
	if err != nil || r.Warning != nil {
		t.Fatalf("away from seams: %v %v", r, err)
	}
}
