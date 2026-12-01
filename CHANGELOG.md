# Changelog

## Unreleased

- Repository seeded from the ricemath-fluid-particles seed (gate, rules, licences) with lint standard v1.
- Shared API: the sealed `Float` trait (f32, f64, libm), `Error` with the input checks, and the
  `Phases` type (densities and viscosities of the two phases, checked once).
- `homogeneous_void_fraction`, `homogeneous_density`, `mcadams_viscosity`, `lockhart_martinelli_xtt`
  and `slip_void_fraction`, with unit tests and the replay of every fixture row (f64 and f32).
- Stub modules and specs for the other 26 functions; fixtures for all of them with an mpmath oracle, an
  independent mpmath route and `fluids` or numpy values; fixture, spec and lint checks in the gate.
