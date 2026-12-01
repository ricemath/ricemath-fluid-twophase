# TWOPH-FRICTION-GRADIENT-MSH

Implement `friction_gradient` and `muller_steinhagen_heck_gradient` in `src/gradient.rs` from the stub method (Darcy form as `f * G * (G / rho) / (2 * D)`, MSH as `(a + 2*(b-a)*x) * cbrt(1-x) + b*(x*x*x)`), with input checks in argument order and `value` on the result.

Prove them with `tests/gradient.rs`: fixture replay (45/15 and 104/9 for f64 and f32) plus the route P limits. Set `status: implemented` in `spec/gradient.yaml` only. No other files.

Next: write the test and the two functions, then `cargo test --offline --test gradient` and `tools/gate.sh`.

`cargo test --offline --locked --test gradient`: 8 passed (replay f64/f32 counts 45/15 and 104/9, route P ends, equal gradients, Darcy form, f32 1e18 finite, error names). Clippy `-D warnings` clean. Next: `tools/gate.sh`.

`tools/gate.sh` exited 0. Last line: GATE GREEN. Replay, route P, doctests and `--no-default-features` passed. No fixture row failed. Spec status is `implemented`. Done.
