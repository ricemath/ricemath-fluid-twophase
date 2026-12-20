//! Critical flow and two-phase fitting methods.
//!
//! Prerequisite skeleton registered for the critical flow and two-phase fittings expansion.
//! No public function exists yet; the planned functions are listed in
//! `spec/critical_fittings.yaml`:
//! - Leung (1986) omega critical pressure ratio and critical mass flux,
//! - Fauske and Moody critical slip ratios,
//! - the homogeneous fitting multiplier and the Chisholm B-form fitting multiplier.
//!
//! Future functions follow the crate conventions: generic over the sealed [`crate::Float`]
//! trait (`f32` and `f64`), `no_std`, no allocation, transcendental math through `libm`, and
//! `Result<T, crate::Error>` for invalid input. They are checked against the reference values in
//! `tests/fixtures/critical_fittings.tsv`, made by `tools/oracle/gen_critical_fittings.py`
//! (mpmath at 50 digits).
