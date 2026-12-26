# Methods of `uncertain`

Each section says what the function calculates, the equation, the steps of the code, the range and the errors, and the derivation or the source. Form: docs/bibliography/README.md.

## MeasuredPhases::new

- **Calculates:** the four phase properties, each with an uncertainty.
- **Equation:** MeasuredPhases = four Measured numbers and the nominal `Phases`.
- **Steps in the code:**
  1. Call `Phases::new` with the four nominal values.
  2. Return the error of that call, or store the four measured numbers and the nominal `Phases`.
- **Range and errors:** The error of `Phases::new` for the nominal values.
- **Definition:** The type pairs the checked nominal properties with their uncertainties. There is no equation.

## MeasuredPhases accessors

- **Calculates:** the nominal phase properties of a `MeasuredPhases` value.
- **Equation:** phases() returns the stored nominal `Phases`.
- **Steps in the code:**
  1. Return the stored `Phases`.
- **Range and errors:** No error.
- **Definition:** An accessor returns a stored field.
