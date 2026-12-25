namespace RiceMath.FluidTwophase;

/// <summary>The checks and conversions that the generated Propagate methods share.</summary>
internal static class Propagation
{
    internal static void Check(string[] names, ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
    {
        int n = names.Length;
        if (values.Length != n)
        {
            throw FluidTwophaseException.Invalid(-1, "values", "expected " + n + " inputs");
        }

        if (stdDevs.Length != n)
        {
            throw FluidTwophaseException.Invalid(1, "std_devs", "expected " + n + " standard deviations");
        }

        foreach (double s in stdDevs)
        {
            Measured.Check(s);
        }

        if (correlation != null && (correlation.GetLength(0) != n || correlation.GetLength(1) != n))
        {
            throw FluidTwophaseException.Invalid(2, "corr", "expected a " + n + " by " + n + " matrix");
        }
    }

    internal static double[]? Flatten(double[,]? matrix)
    {
        if (matrix == null)
        {
            return null;
        }

        var flat = new double[matrix.Length];
        int n = matrix.GetLength(0);
        for (int i = 0; i < n; i++)
        {
            for (int j = 0; j < n; j++)
            {
                flat[(i * n) + j] = matrix[i, j];
            }
        }

        return flat;
    }
}
