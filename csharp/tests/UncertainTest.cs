using System.Globalization;
using System.Reflection;

namespace RiceMath.FluidTwophase.Tests;

/// <summary>Tests of the overloads with measured inputs: plain calls stay unchanged, the reference table, warnings and errors.</summary>
internal static class UncertainTest
{
    private static string Pascal(string name) =>
        string.Concat(name.Split('_').Select(p => char.ToUpperInvariant(p[0]) + p[1..]));

    private static bool Close(double a, double b) => Math.Abs(a - b) <= 1e-9 * Math.Max(1.0, Math.Abs(b));

    private static string? Root()
    {
        string? readme = Environment.GetEnvironmentVariable("RICEMATH_FLUID_TWOPHASE_README");
        string root = string.IsNullOrEmpty(readme) ? Directory.GetCurrentDirectory() : Path.GetDirectoryName(Path.GetDirectoryName(readme))!;
        return File.Exists(Path.Combine(root, "tests/data/uncertain_reference.tsv")) ? root : null;
    }

    /// <summary>Compiles and runs plain calls with double and float arguments; no overload may be ambiguous.</summary>
    private static void PlainCalls()
    {
        double a = FluidTwophase.ThomVoidFraction(0.3, 20.0);
        float b = FluidTwophase.ThomVoidFraction(0.3f, 20.0f);
        Phases water = FluidTwophase.PhasesNew(1000.0, 1.0, 1.0e-3, 1.0e-5);
        PhasesF32 waterF = FluidTwophase.PhasesNew(1000.0f, 1.0f, 1.0e-3f, 1.0e-5f);
        double c = FluidTwophase.HomogeneousVoidFraction(0.5, water);
        float d = FluidTwophase.HomogeneousVoidFraction(0.5f, waterF);
        Check.That(a is > 0.0 and < 1.0 && b is > 0.0f and < 1.0f && c is > 0.0 and < 1.0 && d is > 0.0f and < 1.0f, "plain calls with double and float run");
        var r = FluidTwophase.ThomVoidFraction(Measured.Exact(0.3), Measured.Exact(20.0));
        Check.That(BitConverter.DoubleToInt64Bits(r.Value) == BitConverter.DoubleToInt64Bits(a), "the value of the uncertain result has the bits of the plain result");
        Check.That(r.StdDev == 0.0, "all inputs exact give std_dev 0");
        var h = FluidTwophase.HomogeneousVoidFraction(Measured.Exact(0.5), Measured.Exact(1000.0), Measured.Exact(1.0), Measured.Exact(1.0e-3), Measured.Exact(1.0e-5));
        Check.That(BitConverter.DoubleToInt64Bits(h.Value) == BitConverter.DoubleToInt64Bits(c), "a phases function gives the plain bits");
    }

    private static void Replay(string root)
    {
        int rows = 0;
        foreach (string line in File.ReadLines(Path.Combine(root, "tests/data/uncertain_reference.tsv")))
        {
            if (line.Length == 0 || line[0] == '#')
            {
                continue;
            }

            string[] f = line.Split('\t');
            int n = int.Parse(f[1], CultureInfo.InvariantCulture);
            double[] x = Enumerable.Range(0, n).Select(i => double.Parse(f[2 + i], CultureInfo.InvariantCulture)).ToArray();
            double[] s = x.Select(v => Math.Abs(v * 0.01)).ToArray();
            MethodInfo? m = typeof(FluidTwophase).GetMethods().SingleOrDefault(
                q => q.Name == Pascal(f[0]) && q.ReturnType == typeof(MeasuredResult) && q.GetParameters().Length == n);
            Check.That(m != null, f[0] + " has an overload with measured inputs");
            if (m == null)
            {
                continue;
            }

            var r = (MeasuredResult)m.Invoke(null, Enumerable.Range(0, n).Select(i => (object)new Measured(x[i], s[i])).ToArray())!;
            rows++;
            Check.That(Close(r.Value, double.Parse(f[2 + n], CultureInfo.InvariantCulture)), f[0] + " value " + r.Value);
            double variance = 0.0;
            for (int i = 0; i < n; i++)
            {
                double g = double.Parse(f[3 + n + i], CultureInfo.InvariantCulture);
                Check.That(Close(r.Gradient![i], g), f[0] + " gradient " + i + ": " + r.Gradient[i] + " want " + g);
                variance += g * s[i] * (g * s[i]);
            }

            Check.That(Close(r.StdDev, Math.Sqrt(variance)), f[0] + " std_dev " + r.StdDev);
        }

        Check.That(rows > 50, "the reference table is replayed: " + rows + " rows");
    }

    private static void WarningsAndErrors()
    {
        var near = FluidTwophase.ThomVoidFraction(new Measured(0.99, 0.01), Measured.Exact(20.0));
        Check.That(near.Warnings.Any(w => w is { Name: "near_limit", Input: "x" }), "near_limit names the input x");
        Check.That(near.ToString().Contains("near_limit (x)", StringComparison.Ordinal), "ToString shows the warning");
        Check.That(near.IsAvailable && near.Value > 0.0, "a warning does not make the result unavailable");

        var far = FluidTwophase.ThomVoidFraction(new Measured(0.5, 0.001), Measured.Exact(20.0));
        Check.That(far.Warnings.Count == 0, "no warning far from the limit");

        foreach (double bad in new[] { -1.0, double.PositiveInfinity, double.NaN })
        {
            try
            {
                _ = new Measured(1.0, bad);
                Check.That(false, "std_dev " + bad + " is an error");
            }
            catch (FluidTwophaseException e)
            {
                Check.That(e.Field == "std_dev" && e.Message.Contains("std_dev", StringComparison.Ordinal), "the error names std_dev");
            }
        }

        try
        {
            _ = FluidTwophase.ThomVoidFraction(new Measured(1.5, 0.0), Measured.Exact(20.0));
            Check.That(false, "a nominal value outside the range is an error");
        }
        catch (FluidTwophaseException e)
        {
            Check.That(e.Kind == ErrorKind.InvalidInput, "an out of range nominal value is InvalidInput");
        }

        var matrix = new double[,] { { 1.0, 0.5 }, { 0.5, 1.0 } };
        var linked = FluidTwophase.ThomVoidFractionPropagate(new[] { 0.3, 20.0 }, new[] { 0.003, 0.2 }, matrix);
        var apart = FluidTwophase.ThomVoidFractionPropagate(new[] { 0.3, 20.0 }, new[] { 0.003, 0.2 }, null);
        Check.That(linked.StdDev != apart.StdDev, "a correlation matrix changes std_dev");
        try
        {
            _ = FluidTwophase.ThomVoidFractionPropagate(new[] { 0.3 }, new[] { 0.003 }, null);
            Check.That(false, "a wrong input count is an error");
        }
        catch (FluidTwophaseException e)
        {
            Check.That(e.Kind == ErrorKind.InvalidInput, "a wrong input count is InvalidInput");
        }
    }

    /// <summary>Runs the example of csharp/README.md and compares the output with the page.</summary>
    private static void ReadmeExample(string root)
    {
        string page = File.ReadAllText(Path.Combine(root, "csharp/README.md"));
        var plain = FluidTwophase.ThomVoidFraction(0.3, 20.0);
        var r = FluidTwophase.ThomVoidFraction(new Measured(0.3, 0.003), new Measured(20.0, 0.2));
        var near = FluidTwophase.ThomVoidFraction(new Measured(0.99, 0.01), Measured.Exact(20.0));
        string[] lines =
        {
            plain.ToString("F6", CultureInfo.InvariantCulture),
            r.Value.ToString("F6", CultureInfo.InvariantCulture) + " ± " + r.StdDev.ToString("F6", CultureInfo.InvariantCulture),
            near.Value.ToString("F6", CultureInfo.InvariantCulture) + " ± " + near.StdDev.ToString("F6", CultureInfo.InvariantCulture) + " warnings=[" + string.Join(", ", near.Warnings) + "]",
        };
        foreach (string text in lines)
        {
            Check.That(page.Contains(text, StringComparison.Ordinal), "the README shows the output " + text);
        }
    }

    internal static void Run()
    {
        PlainCalls();
        WarningsAndErrors();
        string? root = Root();
        Check.That(root != null, "the repository root is found");
        if (root != null)
        {
            Replay(root);
            ReadmeExample(root);
        }

        Check.Finish("uncertain");
    }
}
