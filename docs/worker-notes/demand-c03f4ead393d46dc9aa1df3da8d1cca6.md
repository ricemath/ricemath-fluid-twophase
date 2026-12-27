Investigate reported C# read-only build failure on the assigned checkout.
Read project rules and inspect gate/build configuration.
Make a minimal correction and run focused checks; full gate excluded by session budget.
CodeGraph has no indexed project source; inspected C# scripts directly after the required query.
C# project and package replay share the default Roslyn compiler server; investigating isolation of compilation for sandboxed builds.
Regression test failed in all three MSBuild modes before the fix; disabled shared compilation in C# props and added the check to the C# gate entry point.
Isolation regression passes (3/3); native release library built successfully. Direct C# build and fixture replay are running; bibliography check follows the build.
Direct C# build passed with zero warnings/errors; all console checks passed including 9,174 fixture rows. Citation tests passed 7/7 and bibliography check passed. Testing packaged consumer next, with NuGet cache kept in target/.
