using System.Diagnostics;

namespace RiceMath.FluidTwophase.Tests;

internal static class LoaderTest
{
    internal static void Run()
    {
        string fileName = OperatingSystem.IsWindows() ? "ricemath_fluid_twophase_capi.dll"
            : OperatingSystem.IsMacOS() ? "libricemath_fluid_twophase_capi.dylib"
            : "libricemath_fluid_twophase_capi.so";
        string host = Environment.ProcessPath ?? "dotnet";
        var start = new ProcessStartInfo(host) { RedirectStandardOutput = true, UseShellExecute = false };
        if (Path.GetFileNameWithoutExtension(host) == "dotnet")
        {
            start.ArgumentList.Add(Path.Combine(AppContext.BaseDirectory, "RiceMath.FluidTwophase.Tests.dll"));
        }

        start.ArgumentList.Add("--loader-probe");
        start.Environment["RICEMATH_FLUID_TWOPHASE_LIB"] = Path.Combine(AppContext.BaseDirectory, "missing-file");
        start.Environment["LD_LIBRARY_PATH"] = string.Empty;
        using Process? p = Process.Start(start);
        Check.That(p != null, "the probe starts");
        if (p == null)
        {
            return;
        }

        string output = p.StandardOutput.ReadToEnd();
        p.WaitForExit();
        if (Directory.Exists(Path.Combine(AppContext.BaseDirectory, "runtimes")))
        {
            Check.That(p.ExitCode == 0, "the packaged library loads with a wrong variable: exit " + p.ExitCode);
            Console.WriteLine("LoaderTest done (package)");
            return;
        }

        Check.That(p.ExitCode == 3, "the probe fails to load: exit " + p.ExitCode);
        Check.That(output.Contains("RICEMATH_FLUID_TWOPHASE_LIB", StringComparison.Ordinal), "message names the variable");
        Check.That(output.Contains(fileName, StringComparison.Ordinal), "message names the file");
        Console.WriteLine("LoaderTest done");
    }
}
