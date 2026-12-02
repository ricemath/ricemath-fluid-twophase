package fluidtwophase

import "math"

// abs and conversions are exact where representable; sqrt is correctly rounded
// for float64 and float32, matching Rust libm for finite nonnegative inputs.
// cbrt and powf use Go math algorithms rather than Rust libm, computing in
// float64 even for float32. Their results agree within fixture tolerances;
// identical bits are not promised. NaN payloads are not preserved in general.
func abs[T Float](x T) T           { return T(math.Abs(float64(x))) }
func sqrt[T Float](x T) T          { return T(math.Sqrt(float64(x))) }
func cbrt[T Float](x T) T          { return T(math.Cbrt(float64(x))) }
func powf[T Float](x, p T) T       { return T(math.Pow(float64(x), float64(p))) }
func fromF64[T Float](v float64) T { return T(v) }
func toF64[T Float](v T) float64   { return float64(v) }
func isNaN[T Float](x T) bool      { return math.IsNaN(float64(x)) }
func isFinite[T Float](x T) bool   { return !isNaN(x) && !math.IsInf(float64(x), 0) }

func is32[T Float]() bool {
	v := 16777217.0
	return float64(T(v)) != v
}

func epsilon[T Float]() T {
	if is32[T]() {
		return fromF64[T](0x1p-23)
	}
	return fromF64[T](0x1p-52)
}

// Comparisons deliberately select the second operand for NaNs and equal values.
func fmin[T Float](x, other T) T {
	if x < other {
		return x
	}
	return other
}

func fmax[T Float](x, other T) T {
	if x > other {
		return x
	}
	return other
}

func checkFinite[T Float](name string, v T) error {
	if !isFinite(v) {
		return &InvalidInputError{Name: name, Reason: "must be finite"}
	}
	return nil
}

func checkNonNegative[T Float](name string, v T) error {
	if err := checkFinite(name, v); err != nil {
		return err
	}
	if v < 0 {
		return &InvalidInputError{Name: name, Reason: "must be at least 0"}
	}
	return nil
}

func checkPositive[T Float](name string, v T) error {
	if err := checkNonNegative(name, v); err != nil {
		return err
	}
	if v == 0 {
		return &InvalidInputError{Name: name, Reason: "must be greater than 0"}
	}
	return nil
}

func checkBetween[T Float](name string, v T, lo, hi float64) error {
	if err := checkFinite(name, v); err != nil {
		return err
	}
	if !(v >= fromF64[T](lo) && v <= fromF64[T](hi)) {
		return &InvalidInputError{Name: name, Reason: "outside its interval"}
	}
	return nil
}

func checkFraction[T Float](name string, v T, open bool) error {
	if err := checkBetween(name, v, 0, 1); err != nil {
		return err
	}
	if open && (v <= 0 || v >= 1) {
		return &InvalidInputError{Name: name, Reason: "must be greater than 0 and less than 1"}
	}
	return nil
}
