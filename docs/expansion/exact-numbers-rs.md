# Exact numbers in Rust arithmetic

An exact number contains no measurement: an integer, a fraction of integers in a
formula, a number defined by a standard, or a mathematical constant. It rounds to
the float type once. The owner established this rule on 2026-12-24.

The arithmetic rules are:

a. Write a fraction as two integers and one division in the float type, such as
   `1.0 / 3.0`, never as `0.3333333333333333`.
b. Combine exact factors before rounding: `(2/3) * (9/4)` becomes `3/2`.
c. Use the fewest roundings: for `1/q`, divide by the integer (`x / 3.0`);
   otherwise multiply by one constant.
d. Use a product or `powi` for an integer exponent, `sqrt` for `1/2`, and `cbrt`
   for `1/3`. For another fixed `p/q`, use `pow` with one constant.
e. Take mathematical constants from `core::f64::consts` or `core::f32::consts`,
   or use one constant with 17 significant digits and its exact formula in a
   comment. A number defined by a standard retains all its digits. This rule
   does not authorize reading a paid standard; the repository source rules apply.
f. Write a power of ten as `1eN`, with nonnegative `N`. Divide instead of using
   a negative power of ten: `x / 1e7`.
g. A measured, fitted or chosen number is not exact. Write it as the source
   prints it and mark it `cited`.

## What the gate checks

Run `python3 -I tools/check_exact_numbers.py --self-test` for the in-memory
regressions, and `python3 -I tools/check_exact_numbers.py` for the scope check.
The gate part `tools/gate.d/15-exact-numbers.sh` runs both, in that order.

The checker recognizes decimal Rust number tokens with a decimal point, exponent
or float suffix. It removes underscores and the suffix, then uses an exact rational
value: an integer or a rational with a power-of-two denominator passes. Thus
`0.125`, `1e3` and the operands of `1.0 / 3.0` pass without marks. Integer and
base-prefixed literals, tuple indexes, ranges and integer method calls are not
subject to this decimal check.

The checker ignores strings, raw strings, character literals, line comments and
nested block comments. Lifetimes remain code. It stops at a code line whose
trimmed content is `#[cfg(test)]`. Only real line comments can supply marks:

- `// cited: <source>` exempts decimal literals on that line. Use the citation
  of the documentation for measured, fitted or chosen values.
- `// cited-begin: <source>` through `// cited-end` exempts a region of those
  values.
- `// exact-ok: <reason>` exempts a tolerance or an algorithm limit on that
  line. It must never exempt a number in a formula.
- `// exact-ok-begin: <reason>` through `// exact-ok-end` exempts only a table
  of mathematical constants under rule e. Give the formula or generator.

Each mark must start the line comment after optional whitespace. Every mark with
a colon requires nonempty text after it. A mention such as `// note: cited: x`
is not a mark. Text inside strings or block comments cannot grant an exemption.
The checker validates literal values and mark syntax; review must enforce the
meaning of each mark and arithmetic rules a through g. It does not algebraically
simplify formulas or prove citation content.

## Initial scope and deferred files

`tools/exact_scope.txt` contains **13** sorted paths. They are the passing
hand-written files among the 22 tracked Rust source files outside folders named
`generated`. No file has an initial comment declaring that a tool writes it.
Generated files stay outside this scope. A task that adds a source file with new
functions must add its path to the scope.

The following nine existing files remain outside the scope. Counts come from
running this checker on their production code, before `#[cfg(test)]`:

| Source file | Refused decimal literals |
| --- | ---: |
| `src/basic.rs` | 2 |
| `src/boiling_condensation.rs` | 48 |
| `src/chisholm.rs` | 1 |
| `src/chisholm_b_u.rs` | 2 |
| `src/friedel.rs` | 28 |
| `src/gradient.rs` | 12 |
| `src/uncertain.rs` | 2 |
| `src/void_drift.rs` | 23 |
| `src/void_slip.rs` | 26 |
| **Total** | **144** |

These files require a later task to distinguish exact fractions from sourced
measurements and algorithm limits. This task changes no existing number, result
bit or public API.
