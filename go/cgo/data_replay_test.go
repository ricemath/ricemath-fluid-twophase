//go:build cgo

package fluidtwophasecgo

import (
	"errors"
	"math"
	"testing"

	pure "github.com/ricemath/ricemath-fluid-twophase-rust/go"
	"github.com/ricemath/ricemath-fluid-twophase-rust/go/internal/fixture"
)

// dataCases are the 16 functions whose oracle rows are in tests/data/.
// quality is the argument index of the quality (or first) input for the NaN check.
var dataCases = []struct {
	name                 string
	quality              int
	go64, c64, go32, c32 any
}{
	{"chisholm_b_coefficient", 0, pure.ChisholmBCoefficient[float64], ChisholmBCoefficient, pure.ChisholmBCoefficient[float32], ChisholmBCoefficientF32},
	{"chisholm_b_multiplier", 0, pure.ChisholmBMultiplier[float64], ChisholmBMultiplier, pure.ChisholmBMultiplier[float32], ChisholmBMultiplierF32},
	{"chisholm_b_gradient", 0, pure.ChisholmBGradient[float64], ChisholmBGradient, pure.ChisholmBGradient[float32], ChisholmBGradientF32},
	{"drift_flux_quality", 0, pure.DriftFluxQuality[float64], DriftFluxQuality, pure.DriftFluxQuality[float32], DriftFluxQualityF32},
	{"total_superficial_velocity", 0, pure.TotalSuperficialVelocity[float64], TotalSuperficialVelocity, pure.TotalSuperficialVelocity[float32], TotalSuperficialVelocityF32},
	{"gronnerud_multiplier", 0, pure.GronnerudMultiplier[float64], GronnerudMultiplier, pure.GronnerudMultiplier[float32], GronnerudMultiplierF32},
	{"gronnerud_gradient", 0, pure.GronnerudGradient[float64], GronnerudGradient, pure.GronnerudGradient[float32], GronnerudGradientF32},
	{"acceleration_pressure_change", 1, pure.AccelerationPressureChange[float64], AccelerationPressureChange, pure.AccelerationPressureChange[float32], AccelerationPressureChangeF32},
	{"homogeneous_acceleration_pressure_change", 1, pure.HomogeneousAccelerationPressureChange[float64], HomogeneousAccelerationPressureChange, pure.HomogeneousAccelerationPressureChange[float32], HomogeneousAccelerationPressureChangeF32},
	{"gregory_scott_void_fraction", 0, pure.GregoryScottVoidFraction[float64], GregoryScottVoidFraction, pure.GregoryScottVoidFraction[float32], GregoryScottVoidFractionF32},
	{"nicklin_wilkes_davidson_void_fraction", 0, pure.NicklinWilkesDavidsonVoidFraction[float64], NicklinWilkesDavidsonVoidFraction, pure.NicklinWilkesDavidsonVoidFraction[float32], NicklinWilkesDavidsonVoidFractionF32},
	{"dix_void_fraction", 0, pure.DixVoidFraction[float64], DixVoidFraction, pure.DixVoidFraction[float32], DixVoidFractionF32},
	{"rouhani_axelsson_2_void_fraction", 0, pure.RouhaniAxelsson2VoidFraction[float64], RouhaniAxelsson2VoidFraction, pure.RouhaniAxelsson2VoidFraction[float32], RouhaniAxelsson2VoidFractionF32},
	{"fauske_void_fraction", 0, pure.FauskeVoidFraction[float64], FauskeVoidFraction, pure.FauskeVoidFraction[float32], FauskeVoidFractionF32},
	{"huq_loth_void_fraction", 0, pure.HuqLothVoidFraction[float64], HuqLothVoidFraction, pure.HuqLothVoidFraction[float32], HuqLothVoidFractionF32},
	{"baroczy_void_fraction", 0, pure.BaroczyVoidFraction[float64], BaroczyVoidFraction, pure.BaroczyVoidFraction[float32], BaroczyVoidFractionF32},
}

var dataFiles = []string{"acceleration", "chisholm_b", "drift_2", "flow_2", "gronnerud", "void_slip_2"}

// dataRows reads every tests/data/ table of one precision.
func dataRows(t *testing.T, f32 bool) []*fixture.Table {
	t.Helper()
	tables := make([]*fixture.Table, 0, len(dataFiles))
	for _, base := range dataFiles {
		file := base + ".tsv"
		if f32 {
			file = base + "_f32.tsv"
		}
		table, err := fixture.Read("../../tests/data/" + file)
		if err != nil {
			t.Fatal(err)
		}
		tables = append(tables, table)
	}
	return tables
}

// Given every tests/data/ row of the 16 functions, both precisions meet the
// oracle bound (or agree with pure Go where a row has no oracle value),
// and errors carry the same typed fields.
func TestDataAgreement(t *testing.T) {
	for _, precision := range []struct {
		name string
		eps  float64
		f32  bool
	}{
		{"float64", 0x1p-52, false}, {"float32", 0x1p-23, true},
	} {
		t.Run(precision.name, func(t *testing.T) {
			counts := map[string]int{}
			for _, table := range dataRows(t, precision.f32) {
				for _, row := range table.Rows {
					name := row[table.Col("function")]
					for _, tc := range dataCases {
						if tc.name != name {
							continue
						}
						counts[name]++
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
						if row[table.Col("error")] != "-" || row[table.Col("o")] != "" {
							checkRow(t, table, row, precision.eps, goValue, cValue, goErr, cErr)
							continue
						}
						if goErr != nil || cErr != nil || math.Abs(goValue-cValue) > 4*precision.eps*math.Abs(goValue) {
							t.Errorf("%s %s: Go %g %v; cgo %g %v", name, row[table.Col("args")], goValue, goErr, cValue, cErr)
						}
					}
				}
			}
			for _, tc := range dataCases {
				if counts[tc.name] == 0 {
					t.Errorf("no rows for %s", tc.name)
				}
			}
		})
	}
}

// Given every wrapped function, 31 + 16 = 47 functions are replayed.
func TestEveryFunctionReplayed(t *testing.T) {
	if n := len(agreementCases) + len(dataCases); n != 47 {
		t.Fatalf("%d functions replayed, want 47", n)
	}
}

// Given a NaN quality (or first input) on a valid row, each new cgo function
// returns an error that matches ErrInvalidInput, in both precisions.
func TestNewFunctionsRejectNaNQuality(t *testing.T) {
	for _, f32 := range []bool{false, true} {
		good := map[string][]float64{}
		for _, table := range dataRows(t, f32) {
			for _, row := range table.Rows {
				name := row[table.Col("function")]
				if _, seen := good[name]; seen || row[table.Col("error")] != "-" {
					continue
				}
				a, err := fixture.Floats(row[table.Col("args")], " ")
				if err != nil {
					t.Fatal(err)
				}
				good[name] = a
			}
		}
		for _, tc := range dataCases {
			a, ok := good[tc.name]
			if !ok {
				t.Errorf("no good row for %s", tc.name)
				continue
			}
			a = append([]float64(nil), a...)
			a[tc.quality] = math.NaN()
			fn := tc.c64
			if f32 {
				fn = tc.c32
			}
			if _, err := callRow(fn, a, true); !errors.Is(err, pure.ErrInvalidInput) {
				t.Errorf("%s (f32 %v): NaN quality gave %v, want ErrInvalidInput", tc.name, f32, err)
			}
		}
	}
}
