# Methods of `phases`

Each section says what the function calculates, the equation, the steps of the code, the range and the errors, and the derivation or the source. Form: docs/bibliography/README.md.

## Phases::new

- **Calculates:** a checked set of the liquid and gas properties.
- **Equation:** Phases = (rho_liquid, rho_gas, mu_liquid, mu_gas), in one unit set.
- **Steps in the code:**
  1. Check that `rho_liquid`, `rho_gas`, `mu_liquid`, `mu_gas` are finite and > 0, in that order.
  2. Check `rho_gas < rho_liquid`, then `mu_gas <= mu_liquid`.
  3. Store the four values unchanged.
- **Range and errors:** Error: `InvalidInput` names the first bad input; `rho_gas` for `rho_gas >= rho_liquid`; `mu_gas` for `mu_gas > mu_liquid`.
- **Definition:** A `Phases` value is the tuple of the four numbers. The checks are the rules of the type; there is no equation.

## Phases accessors

- **Calculates:** one stored property of a `Phases` value.
- **Equation:** rho_liquid(), rho_gas(), mu_liquid(), mu_gas() each return the stored number.
- **Steps in the code:**
  1. Return the stored field.
- **Range and errors:** No error: the values were checked by `Phases::new`.
- **Definition:** An accessor returns a stored field. There is no equation.
