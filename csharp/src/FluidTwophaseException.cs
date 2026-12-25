using System.Text;

namespace RiceMath.FluidTwophase;

/// <summary>The C library rejected an input. It carries the error kind and the fields of the C error detail.</summary>
public sealed class FluidTwophaseException : Exception
{
    private const uint SetExpected = 1;
    private const uint SetFound = 2;
    private const uint SetIndex = 4;
    private const uint SetExpectedValue = 8;
    private const uint SetFoundValue = 16;

    /// <summary>Initializes a new instance of the <see cref="FluidTwophaseException"/> class.</summary>
    public FluidTwophaseException()
        : this(ErrorKind.UnknownError, -1, string.Empty, string.Empty, null, null, null, null, null)
    {
    }

    /// <summary>Initializes a new instance of the <see cref="FluidTwophaseException"/> class.</summary>
    /// <param name="message">The message.</param>
    public FluidTwophaseException(string message)
        : this(ErrorKind.UnknownError, -1, string.Empty, message, null, null, null, null, null)
    {
    }

    /// <summary>Initializes a new instance of the <see cref="FluidTwophaseException"/> class.</summary>
    /// <param name="message">The message.</param>
    /// <param name="innerException">The cause.</param>
    public FluidTwophaseException(string message, Exception innerException)
        : base(message, innerException)
    {
        this.Kind = ErrorKind.UnknownError;
        this.InputPosition = -1;
        this.Field = string.Empty;
        this.Reason = message;
    }

    private FluidTwophaseException(
        ErrorKind kind,
        int inputPosition,
        string field,
        string reason,
        ulong? expected,
        ulong? found,
        ulong? index,
        double? expectedValue,
        double? foundValue)
        : base(Describe(kind, field, reason))
    {
        this.Kind = kind;
        this.InputPosition = inputPosition;
        this.Field = field;
        this.Reason = reason;
        this.Expected = expected;
        this.Found = found;
        this.Index = index;
        this.ExpectedValue = expectedValue;
        this.FoundValue = foundValue;
    }

    /// <summary>Gets the category reported by the C library.</summary>
    public ErrorKind Kind { get; }

    /// <summary>Gets the zero-based position of the bad input, or -1 when no input is named.</summary>
    public int InputPosition { get; }

    /// <summary>Gets the name of the bad input field, or an empty string.</summary>
    public string Field { get; }

    /// <summary>Gets the explanation of the C library, or an empty string.</summary>
    public string Reason { get; }

    /// <summary>Gets the expected count or size, or null.</summary>
    public ulong? Expected { get; }

    /// <summary>Gets the observed count or size, or null.</summary>
    public ulong? Found { get; }

    /// <summary>Gets the failing element index, or null.</summary>
    public ulong? Index { get; }

    /// <summary>Gets the expected real value, or null.</summary>
    public double? ExpectedValue { get; }

    /// <summary>Gets the observed real value, or null.</summary>
    public double? FoundValue { get; }

    internal static FluidTwophaseException Invalid(int position, string field, string reason) =>
        new(ErrorKind.InvalidInput, position, field, reason, null, null, null, null, null);

    internal static FluidTwophaseException Unavailable(string output, string input) =>
        new(
            ErrorKind.Unavailable,
            -1,
            output,
            input.Length == 0 ? "output is unavailable" : "output is unavailable because of " + input,
            null,
            null,
            null,
            null,
            null);

    internal static FluidTwophaseException FromNative(int status, in NativeDetail detail)
    {
        int code = status & 0xFF;
        ErrorKind kind = code is >= 1 and <= 6 ? (ErrorKind)code : ErrorKind.UnknownError;
        int position = (status >>> 8) - 1;
        uint set = detail.Set;
        return new FluidTwophaseException(
            kind,
            position,
            Text(detail.Field),
            Text(detail.Reason),
            (set & SetExpected) != 0 ? detail.Expected : null,
            (set & SetFound) != 0 ? detail.Found : null,
            (set & SetIndex) != 0 ? detail.Index : null,
            (set & SetExpectedValue) != 0 ? detail.ExpectedValue : null,
            (set & SetFoundValue) != 0 ? detail.FoundValue : null);
    }

    private static string Describe(ErrorKind kind, string field, string reason) =>
        kind + (field.Length == 0 ? string.Empty : " in " + field) + (reason.Length == 0 ? string.Empty : ": " + reason);

    private static string Text(ReadOnlySpan<byte> buffer)
    {
        int end = buffer.IndexOf((byte)0);
        return Encoding.UTF8.GetString(end < 0 ? buffer : buffer[..end]);
    }
}
