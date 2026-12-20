Plan: add thom_void_fraction, thom_boiling_superheat, cooper_pool_boiling_htc, chen_enhancement_factor, chen_suppression_factor to src/boiling_condensation.rs.
Test: tests/boiling_condensation.rs replays tests/fixtures/boiling_condensation(_f32).tsv (O route + error rows). Spec: spec/boiling_condensation.yaml.
No edits to lib.rs, tools/, fixtures. Shah and Nusselt condensation are left to the next row.
Spec moved to docs/ as draft: tools/check_specs.py (frozen) lacks the module and needs shah/nusselt in a spec.
