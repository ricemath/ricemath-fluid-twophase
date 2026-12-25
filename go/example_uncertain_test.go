package fluidtwophase_test

import (
	"fmt"

	fluidtwophase "ricemath.com/fluid-twophase"
)

func ExampleFrictionGradientU() {
	// docs-u:start
	plain, err := fluidtwophase.FrictionGradient(0.02, 300.0, 0.05, 40.0)
	if err != nil {
		panic(err)
	}
	res, err := fluidtwophase.FrictionGradientU(
		fluidtwophase.Exact(0.02),
		fluidtwophase.Exact(300.0),
		fluidtwophase.Exact(0.05),
		fluidtwophase.Measured[float64]{Value: 40.0, StdDev: 2.0},
	)
	if err != nil {
		panic(err)
	}
	fmt.Printf("same nominal value: %t\n", res.Value == plain)
	fmt.Printf("has std_dev: %t\n", res.StdDev > 0)
	// docs-u:end

	// Output:
	// same nominal value: true
	// has std_dev: true
}
