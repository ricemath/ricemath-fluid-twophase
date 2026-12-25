/// Doubles a number.
///
/// # References
///
/// - Kind: definition. Method: `docs/methods/sample.md#double`.
pub fn double(x: f64) -> f64 {
    x + x
}

/// Cubes a number with a fitted factor.
///
/// # References
///
/// - Kind: published. Method: `docs/methods/sample.md#fitted`.
/// - formula: Smith (1990), A fitted cube; locator missing; not read by anyone here.
/// - Status: open gap; the source is not closed yet (docs/missing-citations.txt).
pub fn fitted(x: f64) -> f64 {
    1.5 * x * x * x
}

/// Doubles a number, in bulk form.
///
/// # References
///
/// - Same method as `double`; see its References.
pub fn double_u(x: f64) -> f64 {
    double(x)
}
