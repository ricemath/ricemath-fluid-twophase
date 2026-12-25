using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;

namespace RiceMath.FluidTwophase;

[InlineArray(32)]
internal struct FieldBuffer
{
    private byte first;
}

[InlineArray(128)]
internal struct ReasonBuffer
{
    private byte first;
}

/// <summary>The C error detail (208 bytes).</summary>
[StructLayout(LayoutKind.Sequential)]
internal struct NativeDetail
{
    internal int Code;
    internal uint Set;
    internal ulong Expected;
    internal ulong Found;
    internal ulong Index;
    internal double ExpectedValue;
    internal double FoundValue;
    internal FieldBuffer Field;
    internal ReasonBuffer Reason;
}
