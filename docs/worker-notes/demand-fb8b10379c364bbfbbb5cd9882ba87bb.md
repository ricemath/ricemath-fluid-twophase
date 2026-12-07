# demand-fb8b10379c364bbfbbb5cd9882ba87bb (bloat fix)
Post-check: tests/sverif.rs adds 405 lines, budget 400.
Plan: compact the D4 tests (module aliases, fewer rustfmt splits) with no check removed.
Then run cargo fmt, cargo test --test sverif and tools/gate.sh.
