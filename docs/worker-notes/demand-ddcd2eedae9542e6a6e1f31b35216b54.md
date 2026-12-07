# demand-ddcd2eedae9542e6a6e1f31b35216b54

Resolve merge of origin/dev-001 into task/twoph-sverif-fix-r2-4-property-checks.
Conflicts: docs/sverif/report.md, tests/sverif.rs. Keep both sides (union of tests and report rows).
Then run `cargo test --test sverif`. The launcher commits (git metadata is read-only for me).

- Listed conflict markers; next: read each hunk.
- report.md resolved: D3.16-19 from dev-001, D4.1-4.3 from HEAD, F4 merged. Next: tests/sverif.rs
- sverif.rs resolved (union of R2-4 property tests and R2-3 D3 tests); cargo test --test sverif: 43 passed; clippy checked. Done.
