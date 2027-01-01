# C library

The stateless C API uses caller-owned output and error detail storage.
See [the C API page](../docs/c-api.md) for the declarations and error contract.

## Number types

Plain names take `double`; `_f32` names take and return `float`.
`martinelli_parameter_f32(4, 1)` writes `2`.
`_ratio` names take `rm_ratio { int64_t num; int64_t den; }`;
`martinelli_parameter_ratio({4, 1}, {1, 1})` writes double `2`.
An exact form returns a reduced ratio: `equilibrium_quality_ratio({1, 1},
{0, 1}, {3, 1})` writes `{1, 3}`. Results outside the ratio fields give an error.
`_i64` names take `int64_t`: `equilibrium_quality_i64(1, 0, 3)` writes `{1, 3}`.
These examples omit the output pointer and optional detail pointer for brevity;
[the page](../docs/c-api.md#number-types) shows complete calls.

C silently changes integers above 2^53 when converting them to double. The
integer form detects that loss for rounded calculations. An `int32_t` fits
without loss. A zero denominator is invalid. Rounded ratio calculations convert
noninteger ratios once to double; their outputs are double. Phase inputs have
corresponding `_ratio` and `_i64` structs, with the same four fields.

[Functions without additional forms](../docs/c-number-form-omissions.md) have
no existing scalar C adapter for their input or result. They keep their present
forms without allocating storage in the library.
