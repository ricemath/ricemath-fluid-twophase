package fluidtwophase

// Phases holds liquid and gas densities (kg/m^3 in SI) and dynamic viscosities
// (Pa s in SI), without transforming them. NewPhases checks finite positive
// values, rhoGas < rhoLiquid, and muGas <= muLiquid, returning InvalidInputError.
// Use NewPhases before passing properties to correlations; the zero value is invalid.
type Phases[T Float] struct {
	rhoLiquid, rhoGas T
	muLiquid, muGas   T
}

// NewPhases stores the four properties unchanged, in one consistent unit system
// (SI: kg/m^3 for density, Pa s for dynamic viscosity). It returns
// InvalidInputError for the first nonfinite or nonpositive argument, in argument
// order, then for rhoGas >= rhoLiquid, then for muGas > muLiquid.
func NewPhases[T Float](rhoLiquid, rhoGas, muLiquid, muGas T) (Phases[T], error) {
	if err := checkPositive("rho_liquid", rhoLiquid); err != nil {
		return Phases[T]{}, err
	}
	if err := checkPositive("rho_gas", rhoGas); err != nil {
		return Phases[T]{}, err
	}
	if err := checkPositive("mu_liquid", muLiquid); err != nil {
		return Phases[T]{}, err
	}
	if err := checkPositive("mu_gas", muGas); err != nil {
		return Phases[T]{}, err
	}
	if rhoGas >= rhoLiquid {
		return Phases[T]{}, &InvalidInputError{Name: "rho_gas", Reason: "must be less than rho_liquid"}
	}
	if muGas > muLiquid {
		return Phases[T]{}, &InvalidInputError{Name: "mu_gas", Reason: "must be at most mu_liquid"}
	}
	return Phases[T]{rhoLiquid: rhoLiquid, rhoGas: rhoGas, muLiquid: muLiquid, muGas: muGas}, nil
}

// RhoLiquid returns the stored liquid density unchanged (kg/m^3 in SI); no errors.
func (p Phases[T]) RhoLiquid() T { return p.rhoLiquid }

// RhoGas returns the stored gas density unchanged (kg/m^3 in SI); no errors.
func (p Phases[T]) RhoGas() T { return p.rhoGas }

// MuLiquid returns the stored liquid dynamic viscosity unchanged (Pa s in SI); no errors.
func (p Phases[T]) MuLiquid() T { return p.muLiquid }

// MuGas returns the stored gas dynamic viscosity unchanged (Pa s in SI); no errors.
func (p Phases[T]) MuGas() T { return p.muGas }
