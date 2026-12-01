# Trace the correlation citations and the crate licence

Find the author and year recorded for each two-phase flow correlation (Lockhart-Martinelli, Chisholm, Friedel, Zivi, Smith and others) and the licence of the crate (MIT OR Apache-2.0).

## Find the source of a correlation

| Recorded source | Relation | Spec |
|---|---|---|
| Lockhart and Martinelli (1949); McAdams and others (1942) | Xtt; mixture viscosity | [basic](../../spec/basic.yaml) |
| Zivi (1964); Chisholm (1973); Smith (1969); Armand (1946); Butterworth (1975) | Slip and void fraction | [void_slip](../../spec/void_slip.yaml) |
| Zuber and Findlay (1965); Rouhani and Axelsson (1970); Steiner, VDI Heat Atlas (1993) | Drift flux | [void_drift](../../spec/void_drift.yaml) |
| Chisholm (1967) | Two-phase multipliers | [chisholm](../../spec/chisholm.yaml) |
| Friedel (1979) | Liquid-only friction multiplier | [friedel](../../spec/friedel.yaml) |
| Muller-Steinhagen and Heck (1986) | Frictional pressure gradient | [gradient](../../spec/gradient.yaml) |
| Collier and Thome, Convective Boiling and Condensation | Separated flow and flow quantities | [separated](../../spec/separated.yaml), [flow](../../spec/flow.yaml) |

## Know what was verified

Every citation is recorded as `read: none` with locator `missing`: no paper or book text was read. These are attributions of commonly quoted forms, not verified readings of the original publications. Check the original before you rely on a coefficient.

## Check the licence and third-party material

The licence is MIT OR Apache-2.0: [LICENSE-MIT](../../LICENSE-MIT), [LICENSE-APACHE](../../LICENSE-APACHE), [Cargo.toml](../../Cargo.toml) and [NOTICE](../../NOTICE). [PROVENANCE.md](../../PROVENANCE.md) lists mpmath, numpy and `fluids` as validation sources and records no upstream code port.

## Related

[Accuracy and validation](accuracy-and-validation.md), [guide index](index.md).
