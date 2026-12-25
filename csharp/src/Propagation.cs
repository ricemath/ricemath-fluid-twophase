namespace RiceMath.FluidTwophase;

/// <summary>The checks and conversions that the generated Propagate methods share.</summary>
internal static class Propagation
{
    internal delegate int Call(double[] values, double[] stdDevs, double[]? corr, out double value, out double stdDev, out int note, Span<double> grad, ref NativeDetail detail);

    internal static MeasuredResult Run(string output, string[] names, ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation, Call call)
    {
        Check(names, values, stdDevs, correlation);
        double[] grad = new double[names.Length];
        var detail = default(NativeDetail);
        int status = call(values.ToArray(), stdDevs.ToArray(), Flatten(correlation), out double value, out double stdDev, out int note, grad, ref detail);
        if (status != 0)
        {
            throw FluidTwophaseException.FromNative(status, in detail);
        }

        return MeasuredResult.FromNote(value, stdDev, note, grad, names, output);
    }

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
