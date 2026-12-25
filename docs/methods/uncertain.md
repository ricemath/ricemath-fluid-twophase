# Methods of `uncertain`

Each section says what the function calculates, the equation, the steps of the code, the range and the errors, and the derivation or the source. Form: docs/bibliography/README.md.

## Measured::new

- **Calculates:** a measured number: a value and its standard deviation.
- **Equation:** Measured = (value, std_dev), std_dev finite and >= 0, in the unit of value.
- **Steps in the code:**
  1. If `std_dev` is finite and >= 0, store the pair.
  2. Otherwise return `UncertainError::BadStdDev`.
- **Range and errors:** Error: `BadStdDev` for a negative, infinite or NaN `std_dev`.
- **Definition:** A measured number is the pair of its two numbers; the check is the rule of the type.

## Measured::exact

- **Calculates:** a number with no uncertainty.
- **Equation:** Measured = (value, 0).
- **Steps in the code:**
  1. Store `value` and a standard deviation of 0.
- **Range and errors:** No error.
- **Definition:** An exact number is a measured number with a standard deviation of 0.

## Measured accessors

- **Calculates:** the stored value or standard deviation of a measured number.
- **Equation:** value() and std_dev() return the stored numbers.
- **Steps in the code:**
  1. Return the stored field.
- **Range and errors:** No error.
- **Definition:** An accessor returns a stored field.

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
