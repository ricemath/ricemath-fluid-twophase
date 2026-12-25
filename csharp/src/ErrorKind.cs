namespace RiceMath.FluidTwophase;

/// <summary>The category of an error of the C library.</summary>
public enum ErrorKind
{
    /// <summary>An input is not finite or is outside its range.</summary>
    InvalidInput = 1,

    /// <summary>No finite result exists for these inputs.</summary>
    NoValue = 2,

    /// <summary>A required pointer was null.</summary>
    NullPointer = 3,

    /// <summary>The library stopped on an internal panic.</summary>
    Panic = 4,

    /// <summary>The library reported a code that this binding does not know.</summary>
    UnknownError = 5,

    /// <summary>The output is unavailable: the result jumps at a seam of its formula.</summary>
    Unavailable = 6,
}
