using System.Globalization;
using System.Reflection;

namespace RiceMath.FluidTwophase.Tests;

internal static class ReplayTest
{
    private static double Real(string bits) =>
        BitConverter.Int64BitsToDouble(long.Parse(bits, NumberStyles.HexNumber, CultureInfo.InvariantCulture));

    private static string? Compare(string[] c)
    {
        bool single = c[1] == "f32";
        string[] entry = ReplayTable.Entries[int.Parse(c[2], CultureInfo.InvariantCulture)].Split(':');
        string[] input = c[4].Length == 0 ? Array.Empty<string>() : c[4].Split(' ');
        int next = 0;
        var types = new List<Type>();
        var values = new List<object>();
        foreach (char kind in entry[1])
        {
            if (kind == 'd')
            {
                double v = Real(input[next++]);
                types.Add(single ? typeof(float) : typeof(double));
                values.Add(single ? (object)(float)v : v);
            }
            else
            {
                double[] p = new double[4];
                for (int i = 0; i < 4; i++)
                {
                    p[i] = Real(input[next++]);
                }

                if (single)
                {
                    types.Add(typeof(PhasesF32));
                    values.Add(new PhasesF32((float)p[0], (float)p[1], (float)p[2], (float)p[3]));
                }
                else
                {
                    types.Add(typeof(Phases));
                    values.Add(new Phases(p[0], p[1], p[2], p[3]));
                }
            }
        }

        if (next != input.Length)
        {
            return "extra arguments";
        }

        MethodInfo? method = typeof(FluidTwophase).GetMethod(entry[0], types.ToArray());
        if (method == null)
        {
            return "no method " + entry[0];
        }

        long status = long.Parse(c[6], CultureInfo.InvariantCulture);
        string field = c[7] == "-" ? string.Empty : c[7];
        object? result = null;
        FluidTwophaseException? error = null;
        try
        {
            result = method.Invoke(null, values.ToArray());
        }
        catch (TargetInvocationException e) when (e.InnerException is FluidTwophaseException f)
        {
            error = f;
        }

        if (status != 0)
        {
            if (error == null)
            {
                return "want an error, got a result";
            }

            if ((int)error.Kind != (int)(status & 0xFF) || error.InputPosition != (int)(status >> 8) - 1 || error.Field != field)
            {
                return "want status " + status + " field " + field + ", got " + error.Kind + " " + error.InputPosition + " " + error.Field;
            }

            return null;
        }

        if (error != null)
        {
            return "unexpected error " + error.Message;
        }

        if (c[5] == "-")
        {
            return null;
        }

        double expected = Real(c[5]);
        if (single)
        {
            return BitConverter.SingleToInt32Bits((float)result!) == BitConverter.SingleToInt32Bits((float)expected) ? null : "f32 result bits differ";
        }

        return BitConverter.DoubleToInt64Bits((double)result!) == BitConverter.DoubleToInt64Bits(expected) ? null : "f64 result bits differ: " + result + " vs " + expected;
    }

    internal static void Run()
    {
        string? path = Environment.GetEnvironmentVariable("RICEMATH_FLUID_TWOPHASE_RESULTS");
        Check.That(!string.IsNullOrEmpty(path), "RICEMATH_FLUID_TWOPHASE_RESULTS names the results file");
        if (string.IsNullOrEmpty(path))
        {
            return;
        }

        int rows = 0;
        int differences = 0;
        int end = -1;
        bool[,] seen = new bool[2, ReplayTable.Entries.Length];
        foreach (string line in File.ReadLines(path))
        {
            if (line.StartsWith("END ", StringComparison.Ordinal))
            {
                end = int.Parse(line[4..].Trim(), CultureInfo.InvariantCulture);
                continue;
            }

            string[] c = line.Split('\t');
            Check.That(c.Length == 8 && c[0] == "R", "a result line has eight columns: " + line);
            rows++;
            seen[c[1] == "f32" ? 1 : 0, int.Parse(c[2], CultureInfo.InvariantCulture)] = true;
            string? problem = Compare(c);
            if (problem != null)
            {
                differences++;
                if (differences <= 10)
                {
                    Console.Error.WriteLine(c[3] + " " + c[1] + " " + ReplayTable.Entries[int.Parse(c[2], CultureInfo.InvariantCulture)] + ": " + problem);
                }
            }
        }

        Check.That(rows > 0, "the stream has result lines");
        Check.That(rows == end, "the row count " + rows + " equals END " + end);
        Check.That(differences == 0, differences + " rows differ from the native results");
        for (int p = 0; p < 2; p++)
        {
            for (int id = 0; id < ReplayTable.Entries.Length; id++)
            {
                Check.That(seen[p, id], "precision " + p + " covers " + ReplayTable.Entries[id]);
            }
        }

        Console.WriteLine("replayed " + rows + " rows");
    }
}
