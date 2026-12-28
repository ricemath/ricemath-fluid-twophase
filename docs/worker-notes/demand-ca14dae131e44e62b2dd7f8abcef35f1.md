# TWOPH-NUGET-PACKAGE-IS-BUILT

The library already packs with NativeStage and a workflow that publishes with a key. This task replaces that with NativeDir, csharp/pack.sh, and a nuget.yml that only builds, tests, and uploads the artifact nuget-package.

I will set the csproj version, authors, and NativeDir; add csharp/pack.sh (metadata check, then the C# fixture replay from the local package); point tools/gate.sh at that script; replace nuget.yml with the given workflow; and stop the changelog from saying the workflow publishes.

Next: write those files while the release C library builds, then run bash csharp/pack.sh.
