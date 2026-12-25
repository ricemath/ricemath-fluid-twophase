"""Writes the generated uncertainty overloads of csharp/src.

The table of functions is capi/src/uncertain_list.rs (written by tools/gen_capi_uncertain.py).
For each function it writes a same-name method with one Measured per input and a method ending in
Propagate with spans and a correlation matrix. Both call the C _propagate function.
Run: python3 -I tools/gen_csharp_uncertain.py [--check]
"""

import re
import sys
from itertools import starmap
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
PUBLIC = ROOT / "csharp/src/FluidTwophase.Uncertain.Generated.cs"
IMPORTS = ROOT / "csharp/src/Native.Uncertain.Generated.cs"
PLAIN = ROOT / "csharp/src/FluidTwophase.Generated.cs"
ROW = re.compile(r"ricemath_fluid_twophase::\w+::(\w+)_propagate, (\d+), \[([^\]]*)\]\);")
KEYWORDS = {"base", "params", "event", "object", "string", "ref", "out", "in", "lock", "checked", "fixed", "operator"}


def pascal(snake: str) -> str:
    """Return the upper camel case form of a snake case name."""
    return "".join(p[:1].upper() + p[1:] for p in snake.split("_"))


def camel(snake: str) -> str:
    """Return the lower camel case form, safe as a C# parameter name."""
    word = pascal(snake)
    word = word[:1].lower() + word[1:]
    return "@" + word if word in KEYWORDS else word


def rows() -> list[tuple[str, list[str]]]:
    """Return (function, input names) for every propagate function."""
    found = []
    for line in (ROOT / "capi/src/uncertain_list.rs").read_text().splitlines():
        m = ROW.search(line)
        if m:
            names = re.findall(r'"([a-z0-9_]+)"', m.group(3))
            if len(names) != int(m.group(2)):
                msg = f"input count differs for {m.group(1)}"
                raise SystemExit(msg)
            found.append((m.group(1), names))
    return found


def method(name: str, names: list[str]) -> str:
    """Return the C# text of the two methods of one function."""
    cs = pascal(name)
    literal = "{ " + ", ".join(f'"{n}"' for n in names) + " }"
    params = [camel(n) for n in names]
    docs = "".join(
        f"    /// <param name=\"{p}\">The measured input <c>{n}</c>.</param>\n"
        for p, n in zip(params, names, strict=True)
    )
    signature = ", ".join(f"Measured {p}" for p in params)
    values = ", ".join(f"{p}.Value" for p in params)
    devs = ", ".join(f"{p}.StdDev" for p in params)
    return (
        "\n    /// <summary>Propagates the uncertainty of the inputs through "
        f"<c>{name}</c>. The inputs are independent and in the order of the plain method;\n"
        "    /// a phases value is its four properties.</summary>\n"
        f"{docs}"
        "    /// <returns>The value, the standard deviation, the gradient and the warnings.</returns>\n"
        "    /// <exception cref=\"FluidTwophaseException\">The C library rejects an input.</exception>\n"
        f"    public static MeasuredResult {cs}({signature}) =>\n"
        f"        {cs}Propagate(new[] {{ {values} }}, new[] {{ {devs} }}, null);\n"
        "\n    /// <summary>Propagates the uncertainty of the inputs through "
        f"<c>{name}</c>.</summary>\n"
        "    /// <param name=\"values\">The nominal inputs in the order of the plain method.</param>\n"
        "    /// <param name=\"stdDevs\">The standard deviation of each input.</param>\n"
        "    /// <param name=\"correlation\">The correlation matrix, or null for independent inputs.</param>\n"
        "    /// <returns>The value, the standard deviation, the gradient and the warnings.</returns>\n"
        "    /// <exception cref=\"FluidTwophaseException\">The C library rejects an input.</exception>\n"
        f"    public static MeasuredResult {cs}Propagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)\n"
        "    {\n"
        f"        string[] names = new[] {literal};\n"
        "        Propagation.Check(names, values, stdDevs, correlation);\n"
        "        double[] v = values.ToArray();\n"
        "        double[] s = stdDevs.ToArray();\n"
        "        double[]? c = Propagation.Flatten(correlation);\n"
        "        double[] grad = new double[v.Length];\n"
        "        var detail = default(NativeDetail);\n"
        f"        int status = Native.{cs}Propagate(v, s, c, out double value, out double stdDev, out int note, grad, ref detail);\n"
        "        if (status != 0)\n"
        "        {\n"
        "            throw FluidTwophaseException.FromNative(status, in detail);\n"
        "        }\n"
        "\n"
        f"        return MeasuredResult.FromNote(value, stdDev, note, grad, names, \"{name}\");\n"
        "    }\n"
    )


def imp(name: str, _names: list[str]) -> str:
    """Return the P/Invoke declaration of one _propagate function."""
    return (
        f'\n    [LibraryImport(Lib, EntryPoint = "rm_fluidtwophase_{name}_propagate")]\n'
        f"    internal static partial int {pascal(name)}Propagate(double[] values, double[] stdDevs, double[]? corr, "
        "out double value, out double stdDev, out int note, Span<double> grad, ref NativeDetail detail);\n"
    )


def build() -> dict[Path, str]:
    """Return the text of both generated files."""
    head = "// Generated by python3 -I tools/gen_csharp_uncertain.py. Do not edit by hand.\n"
    public = (
        head
        + "namespace RiceMath.FluidTwophase;\n\n"
        + "public static partial class FluidTwophase\n{"
        + "".join(starmap(method, rows())).rstrip("\n")
        + "\n}\n"
    )
    imports = (
        head
        + "using System.Runtime.InteropServices;\n\n"
        + "namespace RiceMath.FluidTwophase;\n\n"
        + "internal static partial class Native\n{"
        + "".join(starmap(imp, rows())).rstrip("\n")
        + "\n}\n"
    )
    return {PUBLIC: public, IMPORTS: imports}


def check_names() -> None:
    """Fail when a function has no plain C# method."""
    text = PLAIN.read_text()
    for name, _ in rows():
        if not re.search(rf"public static \w+ {pascal(name)}\(", text):
            msg = f"no plain C# method for {name}"
            raise SystemExit(msg)


if __name__ == "__main__":
    check_names()
    out = build()
    if "--check" in sys.argv:
        sys.exit(0 if all(p.exists() and p.read_text() == t for p, t in out.items()) else 1)
    for path, text in out.items():
        path.write_text(text)
