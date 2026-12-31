# Expected-value audit for the release functions

The review covers the 14 test files below, including their replay helpers and
non-replay assertions. No non-property expected numeric value is produced by
the function it is meant to test. Cross-precision checks, inverse checks and
comparisons of related functions are route P, not independent numerical oracles.
The comments at each non-replay test now state that distinction.

| Test file | Independent expected values | Additional route P expectations |
|---|---|---|
| tests/basic.rs | `common::replay`, fixture oracle and external columns | Void-weighted density identity, viscosity bounds, monotonic Xtt, slip ordering, cross-precision agreement |
| tests/chisholm.rs | `common::replay` | Gas/liquid multiplier identity, gradient/multiplier identities, equal-gradient reduction `(2 + C) dp`, spec regime constants, error names |
| tests/flow.rs | `common::replay` | Slip inverse pairs recover input quality and slip; mass balance recovers input flux; enthalpy endpoints and named errors |
| tests/friedel.rs | `common::replay` | Single-phase limits, equal-viscosity reduction to E, defining Froude/Weber ratios, monotonicity on the tested interval, error names |
| tests/gradient.rs | `common::replay` | MSH pure-phase and equal-gradient reductions, Darcy definition and zero-flux limit, finite large-flux result, error names |
| tests/separated.rs | `common::replay` | Homogeneous momentum identity, phase velocities reconstruct superficial velocities, pure-phase limits, hydrostatic sign reversal, error names |
| tests/void_drift.rs | `common::replay` | Homogeneous limit, drift and flux ordering, phase endpoints, cross-precision agreement, input order |
| tests/void_slip.rs | `common::replay` | Bounds and endpoints, Armand factor, Smith limit, Zivi/slip identity, error names |
| tests/acceleration.rs | `tests/data/acceleration*.tsv`, parsed oracle, scale, k and error fields | Equal-state zero, reversal, separated/homogeneous identity, error order |
| tests/chisholm_b.rs | `tests/data/chisholm_b*.tsv`, parsed oracle, external, scale, k and error fields | B decreases with flux, phase limits, equal-gradient identities, error names and overflow |
| tests/drift_2.rs | `tests/data/drift_2*.tsv`, parsed oracle, external, scale, k and error fields | Void bounds, homogeneous upper bounds where applicable, liquid endpoints |
| tests/flow_2.rs | `tests/data/flow_2*.tsv`, parsed oracle, external, scale, k and error fields | Drift inverse recovers quality, homogeneous slip/drift identity, total velocity equals flux over homogeneous density |
| tests/gronnerud.rs | `tests/data/gronnerud*.tsv`, parsed oracle, external, scale, k and error fields | Zero-flux gradient, liquid limit, gradient/multiplier identity and high-Froude gas limit |
| tests/void_slip_2.rs | `tests/data/void_slip_2*.tsv`, parsed oracle, external, scale, k and error fields | Bounds and endpoints, monotonic Fauske/Baroczy, Fauske/slip identity, error names |

`d7_2_each_test_states_expected_value_provenance` rejects a test without a
replay route or a named property. Its negative example is an undocumented
self-oracle. It guards the reviewed source convention; it does not claim to
prove arbitrary Rust data flow. The replay tests themselves check independent
values. The existing route O/S agreement and fixture manifest checks continue
to check the provenance of those values.
