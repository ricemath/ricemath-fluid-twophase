# TWOPH-NUGET-PACKAGE-IS-BUILT

The library already packs with NativeStage and a workflow that publishes with a key. This task replaces that with NativeDir, csharp/pack.sh, and a nuget.yml that only builds, tests, and uploads the artifact nuget-package.

I will set the csproj version, authors, and NativeDir; add csharp/pack.sh (metadata check, then the C# fixture replay from the local package); point tools/gate.sh at that script; replace nuget.yml with the given workflow; and stop the changelog from saying the workflow publishes.

Next: write those files while the release C library builds, then run bash csharp/pack.sh.
The first pack doubled the native path. PackagePath now includes the file name, and the nupkg has runtimes/linux-x64/native/libricemath_fluid_twophase_capi.so. Running the full pack script next.
- 2026-12-28T03:24:09Z launcher: no commit for 67 s; 571 s elapsed. Files changed so far: CHANGELOG.md, Cargo.toml, csharp/src/RiceMath.FluidTwophase.csproj, docs/worker-notes/demand-ca14dae131e44e62b2dd7f8abcef35f1.md, tools/gate.sh.
- 2026-12-28T03:25:12Z launcher: no commit for 60 s; 634 s elapsed. Files changed so far: CHANGELOG.md, Cargo.toml, csharp/src/RiceMath.FluidTwophase.csproj, docs/worker-notes/demand-ca14dae131e44e62b2dd7f8abcef35f1.md, tools/gate.sh.
- 2026-12-28T03:29:25Z launcher: no commit for 60 s; 887 s elapsed. Files changed so far: .github/workflows/nuget.yml, CHANGELOG.md, Cargo.toml, csharp/pack.sh, csharp/src/RiceMath.FluidTwophase.csproj, docs/worker-notes/demand-ca14dae131e44e62b2dd7f8abcef35f1.md, tests/nuget_package.rs, tools/gate.sh.
