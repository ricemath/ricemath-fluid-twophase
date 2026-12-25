namespace RiceMath.FluidTwophase;

/// <summary>A measured number: a value and its standard deviation (the unit of the value; a difference for a temperature).</summary>
/// <param name="Value">The nominal value.</param>
/// <param name="StdDev">The standard deviation. Zero means an exact input. It must be finite and not negative.</param>
public readonly record struct Measured(double Value, double StdDev)
{
    /// <summary>Gets the standard deviation, checked at construction.</summary>
    public double StdDev { get; init; } = Check(StdDev);

    /// <summary>Makes an exact input: the standard deviation is zero.</summary>
    /// <param name="x">The value.</param>
    /// <returns>The measured number.</returns>
    public static Measured Exact(double x) => new(x, 0.0);

    internal static double Check(double stdDev)
    {
        if (!(stdDev >= 0.0) || double.IsInfinity(stdDev))
        {
            throw FluidTwophaseException.Invalid(-1, "std_dev", "std_dev must be finite and not negative");
        }

        return stdDev;
    }
}
