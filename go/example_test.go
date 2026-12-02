package fluidtwophase_test

import (
	"errors"
	"fmt"

	fluidtwophase "github.com/ricemath/ricemath-fluid-twophase-rust/go"
)

func ExampleSlipVoidFraction() {
	// docs:start
	phases, err := fluidtwophase.NewPhases(958.35, 0.5975, 0.000282, 1.227e-05)
	if err != nil {
		panic(err)
	}
	alpha, err := fluidtwophase.SlipVoidFraction(0.0, phases, 1.0)
	if err != nil {
		panic(err)
	}
	fmt.Printf("slip void fraction: %.10g\n", alpha)
	// docs:end

	// Output:
	// slip void fraction: 0
}

func ExampleMartinelliParameter() {
	x, err := fluidtwophase.MartinelliParameter(0.0, 1e-30)
	if err != nil {
		panic(err)
	}
	fmt.Printf("Martinelli parameter: %.10g\n", x)
	// Output:
	// Martinelli parameter: 0
}

func ExampleDriftFluxQuality() {
	phases, err := fluidtwophase.NewPhases(958.35, 0.5975, 0.000282, 1.227e-05)
	if err != nil {
		panic(err)
	}
	x, err := fluidtwophase.DriftFluxQuality(0.0, phases, 50.0, 1.0, 0.0)
	if err != nil {
		panic(err)
	}
	fmt.Printf("drift-flux quality: %.10g\n", x)
	// Output:
	// drift-flux quality: 0
}

func ExampleFrictionGradient() {
	gradient, err := fluidtwophase.FrictionGradient(0.01, 0.0, 0.01, 1.0)
	if err != nil {
		panic(err)
	}
	fmt.Printf("friction gradient: %.10g Pa/m\n", gradient)
	// Output:
	// friction gradient: 0 Pa/m
}

func Example_errors() {
	// docs:start
	phases, err := fluidtwophase.NewPhases(958.35, 0.5975, 0.000282, 1.227e-05)
	if err != nil {
		panic(err)
	}
	_, err = fluidtwophase.HomogeneousVoidFraction(-0.1, phases)
	fmt.Printf("invalid input: %t\n", errors.Is(err, fluidtwophase.ErrInvalidInput))
	var detail *fluidtwophase.InvalidInputError
	if errors.As(err, &detail) {
		fmt.Printf("field: %s; reason: %s\n", detail.Name, detail.Reason)
	}
	fmt.Printf("error: %v\n", err)
	// docs:end

	// Output:
	// invalid input: true
	// field: x; reason: outside its interval
	// error: invalid input x: outside its interval
}
