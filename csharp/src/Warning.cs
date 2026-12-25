namespace RiceMath.FluidTwophase;

/// <summary>A note on a result: the name, and the input that caused it (empty when none).</summary>
/// <param name="Name">The name, for example near_limit or unavailable.</param>
/// <param name="Input">The name of the input.</param>
public readonly record struct Warning(string Name, string Input)
{
    /// <inheritdoc/>
    public override string ToString() => Input.Length == 0 ? Name : Name + " (" + Input + ")";
}
