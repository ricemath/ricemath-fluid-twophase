using System.Text.RegularExpressions;

namespace RiceMath.FluidTwophase.Tests;

internal static class CoverageTest
{
    private static readonly string[] Exceptions = { "error_kind", "error_kind_name" };

    private static string? Find(string variable, string relative)
    {
        string? given = Environment.GetEnvironmentVariable(variable);
        if (!string.IsNullOrEmpty(given))
        {
            return given;
        }

        for (var dir = new DirectoryInfo(AppContext.BaseDirectory); dir != null; dir = dir.Parent)
        {
            string candidate = Path.Combine(dir.FullName, relative);
            if (File.Exists(candidate))
            {
                return candidate;
            }
        }

        return null;
    }

    private static string Pascal(string name) =>
        string.Concat(name.Split('_').Select(p => char.ToUpperInvariant(p[0]) + p[1..]));

    internal static void Run()
    {
        string? header = Find("RICEMATH_FLUID_TWOPHASE_HEADER", "capi/include/ricemath_fluidtwophase.h");
        string? readme = Find("RICEMATH_FLUID_TWOPHASE_README", "csharp/README.md");
        Check.That(header != null && readme != null, "the header and the README are found");
        if (header == null || readme == null)
        {
            return;
        }

        string text = File.ReadAllText(header);
        string page = File.ReadAllText(readme);
        var names = new SortedSet<string>(StringComparer.Ordinal);
        foreach (Match m in Regex.Matches(text, @"rm_fluidtwophase_(\w+)\(", RegexOptions.None, TimeSpan.FromSeconds(10)))
        {
            string name = m.Groups[1].Value;
            names.Add(name.EndsWith("_f32", StringComparison.Ordinal) ? name[..^4] : name);
        }

        Check.That(names.Count > 50, "the header lists functions: " + names.Count);
        foreach (string name in names)
        {
            string numberBase = Regex.Replace(name, "_(ratio|i64)$", "", RegexOptions.None, TimeSpan.FromSeconds(1));
            if (numberBase != name && names.Contains(numberBase))
            {
                string ending = name[numberBase.Length..];
                Check.That(page.Contains("`*" + ending + "`: the forms of this language come with its own task", StringComparison.Ordinal),
                    "README names the reason for " + name);
                continue;
            }

            bool single = text.Contains("rm_fluidtwophase_" + name + "_f32(", StringComparison.Ordinal);
            var methods = typeof(FluidTwophase).GetMethods().Where(m => m.Name == Pascal(name)).ToList();
            if (methods.Count > 0)
            {
                Check.That(!single || methods.Any(m => m.ReturnType == typeof(float) || m.ReturnType == typeof(PhasesF32)), name + " has a float form");
                continue;
            }

            Check.That(Array.IndexOf(Exceptions, name) >= 0, "the function " + name + " has neither a method nor an entry in the exception list");
            Check.That(page.Contains("`" + Pascal(name) + "`", StringComparison.Ordinal), "README names the reason for " + name);
        }

        Console.WriteLine("CoverageTest done");
    }
}
