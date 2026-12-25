using System.Globalization;

namespace RiceMath.FluidTwophase;

/// <summary>The result of a call with measured inputs: value, standard deviation, gradient and warnings.</summary>
public sealed record MeasuredResult
{
    private readonly double value;
    private readonly double stdDev;

    internal MeasuredResult(double value, double stdDev, double[]? gradient, IReadOnlyList<Warning> warnings, string output)
    {
        this.value = value;
        this.stdDev = stdDev;
        this.Gradient = gradient;
        this.Warnings = warnings;
        this.Output = output;
    }

    /// <summary>Gets the name of the output.</summary>
    public string Output { get; }

    /// <summary>Gets the partial derivatives of the value for each input, in the order of the plain call.</summary>
    public IReadOnlyList<double>? Gradient { get; }

    /// <summary>Gets the warnings, for example near_limit with the name of the input.</summary>
    public IReadOnlyList<Warning> Warnings { get; }

    /// <summary>Gets a value that tells whether the output is available.</summary>
    public bool IsAvailable => !this.Warnings.Any(w => w.Name == "unavailable");

    /// <summary>Gets the value. It has the same bits as the plain result.</summary>
    /// <exception cref="FluidTwophaseException">The output is unavailable.</exception>
    public double Value
    {
        get
        {
            this.Require();
            return this.value;
        }
    }

    /// <summary>Gets the standard deviation.</summary>
    /// <exception cref="FluidTwophaseException">The output is unavailable.</exception>
    public double StdDev
    {
        get
        {
            this.Require();
            return this.stdDev;
        }
    }

    internal static MeasuredResult FromNote(double value, double stdDev, int note, double[]? gradient, string[] inputNames, string output)
    {
        var list = new List<Warning>();
        if (note != 0)
        {
            int kind = note & 255;
            int position = (note >>> 8) - 1;
            string input = position >= 0 && position < inputNames.Length ? inputNames[position] : string.Empty;
            string name = kind switch
            {
                1 => "near_limit",
                2 => "unavailable",
                _ => "note_" + kind.ToString(CultureInfo.InvariantCulture),
            };
            list.Add(new Warning(name, input));
        }

        return new MeasuredResult(value, stdDev, gradient, list, output);
    }

    /// <summary>Shows the value, the standard deviation and the warnings.</summary>
    /// <returns>The text.</returns>
    public override string ToString()
    {
        string text = this.IsAvailable
            ? this.value.ToString("R", CultureInfo.InvariantCulture) + " ± " + this.stdDev.ToString("R", CultureInfo.InvariantCulture)
            : "unavailable";
        return this.Warnings.Count == 0 ? text : text + " warnings=[" + string.Join(", ", this.Warnings) + "]";
    }

    private void Require()
    {
        foreach (Warning w in this.Warnings)
        {
            if (w.Name == "unavailable")
            {
                throw FluidTwophaseException.Unavailable(this.Output, w.Input);
            }
        }
    }
}
