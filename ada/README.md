# Ada package tree (`Ricemath_Fluid_Twophase`)

The plain calls are native Ada 2022 and need no other library.

The package `Ricemath_Fluid_Twophase.Measured` imports 49 C functions of the C library `ricemath-fluid-twophase-capi`.
The packages that depend on `Measured` (for example `Ricemath_Fluid_Twophase.Void_Slip`) need the same library when a
program links them, even for plain calls.

Link line, from the repository root after `cargo build --release -p ricemath-fluid-twophase-capi`:

```sh
gprbuild -P your_project.gpr -largs -L target/release -lricemath_fluid_twophase_capi -lm -ldl -lpthread
```

See [the Ada page](../docs/ada.md) for the full description.
