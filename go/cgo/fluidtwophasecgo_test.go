//go:build cgo

package fluidtwophasecgo

import (
	"errors"
	"math"
	"reflect"
	"strings"
	"sync"
	"testing"

	pure "github.com/ricemath/ricemath-fluid-twophase-rust/go"
	"github.com/ricemath/ricemath-fluid-twophase-rust/go/internal/fixture"
)

var agreementCases = []struct {
	name                 string
	go64, c64, go32, c32 any
}{
	{"homogeneous_void_fraction", pure.HomogeneousVoidFraction[float64], HomogeneousVoidFraction, pure.HomogeneousVoidFraction[float32], HomogeneousVoidFractionF32},
	{"homogeneous_density", pure.HomogeneousDensity[float64], HomogeneousDensity, pure.HomogeneousDensity[float32], HomogeneousDensityF32},
	{"mcadams_viscosity", pure.McadamsViscosity[float64], McadamsViscosity, pure.McadamsViscosity[float32], McadamsViscosityF32},
	{"lockhart_martinelli_xtt", pure.LockhartMartinelliXtt[float64], LockhartMartinelliXtt, pure.LockhartMartinelliXtt[float32], LockhartMartinelliXttF32},
	{"slip_void_fraction", pure.SlipVoidFraction[float64], SlipVoidFraction, pure.SlipVoidFraction[float32], SlipVoidFractionF32},
	{"zivi_void_fraction", pure.ZiviVoidFraction[float64], ZiviVoidFraction, pure.ZiviVoidFraction[float32], ZiviVoidFractionF32},
	{"chisholm_void_fraction", pure.ChisholmVoidFraction[float64], ChisholmVoidFraction, pure.ChisholmVoidFraction[float32], ChisholmVoidFractionF32},
	{"smith_void_fraction", pure.SmithVoidFraction[float64], SmithVoidFraction, pure.SmithVoidFraction[float32], SmithVoidFractionF32},
	{"armand_void_fraction", pure.ArmandVoidFraction[float64], ArmandVoidFraction, pure.ArmandVoidFraction[float32], ArmandVoidFractionF32},
	{"lockhart_martinelli_void_fraction", pure.LockhartMartinelliVoidFraction[float64], LockhartMartinelliVoidFraction, pure.LockhartMartinelliVoidFraction[float32], LockhartMartinelliVoidFractionF32},
	{"martinelli_parameter", pure.MartinelliParameter[float64], MartinelliParameter, pure.MartinelliParameter[float32], MartinelliParameterF32},
	{"chisholm_liquid_multiplier", pure.ChisholmLiquidMultiplier[float64], ChisholmLiquidMultiplier, pure.ChisholmLiquidMultiplier[float32], ChisholmLiquidMultiplierF32},
	{"chisholm_gas_multiplier", pure.ChisholmGasMultiplier[float64], ChisholmGasMultiplier, pure.ChisholmGasMultiplier[float32], ChisholmGasMultiplierF32},
	{"lockhart_martinelli_gradient", pure.LockhartMartinelliGradient[float64], LockhartMartinelliGradient, pure.LockhartMartinelliGradient[float32], LockhartMartinelliGradientF32},
	{"equilibrium_quality", pure.EquilibriumQuality[float64], EquilibriumQuality, pure.EquilibriumQuality[float32], EquilibriumQualityF32},
	{"two_phase_froude_number", pure.TwoPhaseFroudeNumber[float64], TwoPhaseFroudeNumber, pure.TwoPhaseFroudeNumber[float32], TwoPhaseFroudeNumberF32},
	{"two_phase_weber_number", pure.TwoPhaseWeberNumber[float64], TwoPhaseWeberNumber, pure.TwoPhaseWeberNumber[float32], TwoPhaseWeberNumberF32},
	{"friction_gradient", pure.FrictionGradient[float64], FrictionGradient, pure.FrictionGradient[float32], FrictionGradientF32},
	{"muller_steinhagen_heck_gradient", pure.MullerSteinhagenHeckGradient[float64], MullerSteinhagenHeckGradient, pure.MullerSteinhagenHeckGradient[float32], MullerSteinhagenHeckGradientF32},
	{"superficial_gas_velocity", pure.SuperficialGasVelocity[float64], SuperficialGasVelocity, pure.SuperficialGasVelocity[float32], SuperficialGasVelocityF32},
	{"superficial_liquid_velocity", pure.SuperficialLiquidVelocity[float64], SuperficialLiquidVelocity, pure.SuperficialLiquidVelocity[float32], SuperficialLiquidVelocityF32},
	{"slip_quality", pure.SlipQuality[float64], SlipQuality, pure.SlipQuality[float32], SlipQualityF32},
	{"slip_ratio", pure.SlipRatio[float64], SlipRatio, pure.SlipRatio[float32], SlipRatioF32},
	{"friedel_multiplier", pure.FriedelMultiplier[float64], FriedelMultiplier, pure.FriedelMultiplier[float32], FriedelMultiplierF32},
	{"void_weighted_density", pure.VoidWeightedDensity[float64], VoidWeightedDensity, pure.VoidWeightedDensity[float32], VoidWeightedDensityF32},
	{"momentum_density", pure.MomentumDensity[float64], MomentumDensity, pure.MomentumDensity[float32], MomentumDensityF32},
	{"hydrostatic_gradient", pure.HydrostaticGradient[float64], HydrostaticGradient, pure.HydrostaticGradient[float32], HydrostaticGradientF32},
	{"gas_velocity", pure.GasVelocity[float64], GasVelocity, pure.GasVelocity[float32], GasVelocityF32},
	{"liquid_velocity", pure.LiquidVelocity[float64], LiquidVelocity, pure.LiquidVelocity[float32], LiquidVelocityF32},
	{"drift_flux_void_fraction", pure.DriftFluxVoidFraction[float64], DriftFluxVoidFraction, pure.DriftFluxVoidFraction[float32], DriftFluxVoidFractionF32},
	{"rouhani_axelsson_void_fraction", pure.RouhaniAxelssonVoidFraction[float64], RouhaniAxelssonVoidFraction, pure.RouhaniAxelssonVoidFraction[float32], RouhaniAxelssonVoidFractionF32},
}

func number(t testing.TB, text string) float64 {
	t.Helper()
	value, ok, err := fixture.Float(text)
	if err != nil || !ok {
		t.Fatalf("number %q: %v", text, err)
	}
	return value
}

// callRow expands the fixture's four phase fields into the public Go type.
func callRow(f any, a []float64, cgo bool) (float64, error) {
	fn := reflect.ValueOf(f)
	inputs := make([]reflect.Value, fn.Type().NumIn())
	offset := 0
	for i := range inputs {
		typ := fn.Type().In(i)
		if typ.Kind() == reflect.Struct {
			var p any
			var err error
			if typ == reflect.TypeFor[pure.Phases[float32]]() {
				ctor := pure.NewPhases[float32]
				if cgo {
					ctor = NewPhasesF32
				}
				p, err = ctor(float32(a[offset]), float32(a[offset+1]), float32(a[offset+2]), float32(a[offset+3]))
			} else {
				ctor := pure.NewPhases[float64]
				if cgo {
					ctor = NewPhases
				}
				p, err = ctor(a[offset], a[offset+1], a[offset+2], a[offset+3])
			}
			if err != nil {
				return 0, err
			}
			inputs[i] = reflect.ValueOf(p)
			offset += 4
		} else {
			inputs[i] = reflect.ValueOf(a[offset]).Convert(typ)
			offset++
		}
	}
	out := fn.Call(inputs)
	if !out[1].IsNil() {
		return 0, out[1].Interface().(error)
	}
	return out[0].Float(), nil
}

func sameError(a, b error) bool {
	if a == nil || b == nil {
		return a == nil && b == nil
	}
	var ai, bi *pure.InvalidInputError
	if errors.As(a, &ai) {
		return errors.As(b, &bi) && ai.Name == bi.Name && ai.Reason == bi.Reason
	}
	var an, bn *pure.NoValueError
	return errors.As(a, &an) && errors.As(b, &bn) && an.Reason == bn.Reason
}

// Given every wrapped function and fixture row, both precisions meet the oracle
// bound and agree within twice that bound, including typed error fields.
func TestFixtureAgreement(t *testing.T) {
	for _, precision := range []struct {
		file string
		eps  float64
		f32  bool
	}{
		{"values.tsv", 0x1p-52, false}, {"values_f32.tsv", 0x1p-23, true},
	} {
		t.Run(precision.file, func(t *testing.T) {
			table, err := fixture.Read("../../tests/fixtures/" + precision.file)
			if err != nil {
				t.Fatal(err)
			}
			equal, values := 0, 0
			for _, tc := range agreementCases {
				count := 0
				for _, row := range table.Rows {
					if row[table.Col("function")] != tc.name {
						continue
					}
					count++
					a, err := fixture.Floats(row[table.Col("args")], " ")
					if err != nil {
						t.Fatal(err)
					}
					goFn, cFn := tc.go64, tc.c64
					if precision.f32 {
						goFn, cFn = tc.go32, tc.c32
					}
					goValue, goErr := callRow(goFn, a, false)
					cValue, cErr := callRow(cFn, a, true)
					checkRow(t, table, row, precision.eps, goValue, cValue, goErr, cErr)
					if goErr == nil && cErr == nil {
						values++
						if math.Float64bits(goValue) == math.Float64bits(cValue) {
							equal++
						}
					}
				}
				if count == 0 {
					t.Errorf("no rows for %s", tc.name)
				}
			}
			t.Logf("equal bits: %d/%d successful rows", equal, values)
		})
	}
}

func checkRow(t *testing.T, table *fixture.Table, row []string, eps, goValue, cValue float64, goErr, cErr error) {
	t.Helper()
	at := row[table.Col("function")] + " " + row[table.Col("args")]
	if !sameError(goErr, cErr) {
		t.Errorf("%s: Go %v; cgo %v", at, goErr, cErr)
		return
	}
	want := row[table.Col("error")]
	if want != "-" {
		var input *pure.InvalidInputError
		if name, ok := strings.CutPrefix(want, "InvalidInput:"); ok {
			if !errors.As(cErr, &input) || input.Name != name {
				t.Errorf("%s: want %s, got %v", at, want, cErr)
			}
		} else if !errors.Is(cErr, pure.ErrNoValue) {
			t.Errorf("%s: want NoValue, got %v", at, cErr)
		}
		return
	}
	if goErr != nil {
		t.Errorf("%s: unexpected error %v", at, goErr)
		return
	}
	oracle := number(t, row[table.Col("o")])
	bound := number(t, row[table.Col("k")]) * eps * number(t, row[table.Col("scale")])
	if !(math.Abs(goValue-oracle) <= bound && math.Abs(cValue-oracle) <= bound && math.Abs(goValue-cValue) <= 2*bound) {
		t.Errorf("%s: Go %g, cgo %g, oracle %g, bound %g", at, goValue, cValue, oracle, bound)
	}
}

// Given eight simultaneous callers, each call retains its own output and detail.
func TestConcurrentCalls(t *testing.T) {
	var wg sync.WaitGroup
	start := make(chan struct{})
	for i := range 8 {
		wg.Add(1)
		go func() {
			defer wg.Done()
			<-start
			p, err := pure.NewPhases(1000.0, float64(i+1), 0.001, 0.00001)
			if err != nil {
				t.Error(err)
				return
			}
			for j := range 100 {
				x := float64(i+1) / 10
				if j%2 == 0 {
					x = -float64(i + 1)
				}
				want, wantErr := pure.SlipVoidFraction(x, p, float64(i+1))
				got, gotErr := SlipVoidFraction(x, p, float64(i+1))
				if got != want || !sameError(gotErr, wantErr) {
					t.Errorf("caller %d: %g %v; want %g %v", i, got, gotErr, want, wantErr)
				}
				want32, err32 := pure.HomogeneousDensity(float32(x), pure.Phases[float32]{})
				got32, cErr32 := HomogeneousDensityF32(float32(x), pure.Phases[float32]{})
				if got32 != want32 || !sameError(cErr32, err32) {
					t.Errorf("caller %d: f32 detail mismatch", i)
				}
			}
		}()
	}
	close(start)
	wg.Wait()
}

// firstGood reads benchmark arguments from the shared oracle, outside timing.
func firstGood(b *testing.B, name string) []float64 {
	b.Helper()
	table, err := fixture.Read("../../tests/fixtures/values.tsv")
	if err != nil {
		b.Fatal(err)
	}
	for _, row := range table.Rows {
		if row[table.Col("function")] == name && row[table.Col("error")] == "-" {
			a, err := fixture.Floats(row[table.Col("args")], " ")
			if err != nil {
				b.Fatal(err)
			}
			return a
		}
	}
	b.Fatalf("no good row for %s", name)
	return nil
}

var benchmarkValue float64

func benchDrift(b *testing.B, f func(float64, pure.Phases[float64], float64, float64, float64) (float64, error)) {
	a := firstGood(b, "drift_flux_void_fraction")
	p, err := pure.NewPhases(a[1], a[2], a[3], a[4])
	if err != nil {
		b.Fatal(err)
	}
	b.ResetTimer()
	for range b.N {
		y, err := f(a[0], p, a[5], a[6], a[7])
		if err != nil {
			b.Fatal(err)
		}
		benchmarkValue = y
	}
}

func benchSlip(b *testing.B, f func(float64, pure.Phases[float64], float64) (float64, error)) {
	a := firstGood(b, "slip_void_fraction")
	p, err := pure.NewPhases(a[1], a[2], a[3], a[4])
	if err != nil {
		b.Fatal(err)
	}
	b.ResetTimer()
	for range b.N {
		y, err := f(a[0], p, a[5])
		if err != nil {
			b.Fatal(err)
		}
		benchmarkValue = y
	}
}

func BenchmarkDriftFluxVoidFractionGo(b *testing.B) {
	benchDrift(b, pure.DriftFluxVoidFraction[float64])
}
func BenchmarkDriftFluxVoidFractionCgo(b *testing.B) { benchDrift(b, DriftFluxVoidFraction) }
func BenchmarkSlipVoidFractionGo(b *testing.B)       { benchSlip(b, pure.SlipVoidFraction[float64]) }
func BenchmarkSlipVoidFractionCgo(b *testing.B)      { benchSlip(b, SlipVoidFraction) }
