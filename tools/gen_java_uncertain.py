"""Writes the generated uncertainty overloads of java/.../FluidTwophase.java.

The table of functions is capi/src/uncertain_list.rs (written by tools/gen_capi_uncertain.py).
For each function it writes a same-name method with one Measured per input and a method ending in
Propagate with arrays and a correlation matrix. Both call the C _propagate function.
Run: python3 -I tools/gen_java_uncertain.py [--check]
"""

import re
import sys
from itertools import starmap
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
TARGET = ROOT / "java/src/main/java/com/ricemath/fluidtwophase/FluidTwophase.java"
BEGIN = "    // BEGIN GENERATED UNCERTAIN OVERLOADS (python3 -I tools/gen_java_uncertain.py)\n"
END = "    // END GENERATED UNCERTAIN OVERLOADS\n"
ROW = re.compile(r"ricemath_fluid_twophase::\w+::(\w+)_propagate, (\d+), \[([^\]]*)\]\);")


def camel(snake: str) -> str:
    """Return the lower camel case form of a snake case name."""
    head, *tail = snake.split("_")
    return head + "".join(p[:1].upper() + p[1:] for p in tail)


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
    """Return the Java text of the two methods of one function."""
    java = camel(name)
    literal = "new String[] {" + ", ".join(f'"{n}"' for n in names) + "}"
    params = [camel(n) for n in names]
    docs = "".join(
        f"     * @param {p} the measured input {{@code {n}}}\n"
        for p, n in zip(params, names, strict=True)
    )
    signature = ", ".join(f"Measured {p}" for p in params)
    args = ", ".join(params)
    return (
        "\n    /**\n"
        "     * Propagates the uncertainty of the inputs through "
        f"{{@code {name}}} with independent inputs.\n"
        "     * The inputs are in the order of the plain method; "
        "a phases value is its four properties.\n"
        "     *\n"
        f"{docs}"
        "     * @return the value, the standard deviation, the gradient and the warnings\n"
        "     * @throws FluidTwophaseException when the C library rejects an input "
        "or the output is unavailable\n"
        "     */\n"
        f"    public static MeasuredResult {java}({signature}) {{\n"
        f'        return Propagation.propagate("{name}", {literal},\n'
        f"            new Measured[] {{{args}}}, true);\n"
        "    }\n"
        "\n    /**\n"
        f"     * Propagates the uncertainty of the inputs through {{@code {name}}}.\n"
        "     *\n"
        "     * @param values the nominal inputs in the order of the plain method\n"
        "     * @param stdDevs the standard deviation of each input\n"
        "     * @param correlation the correlation matrix, or null for independent inputs\n"
        "     * @return the value, the standard deviation, the gradient and the warnings\n"
        "     * @throws FluidTwophaseException when the C library rejects an input "
        "or the output is unavailable\n"
        "     */\n"
        f"    public static MeasuredResult {java}Propagate(double[] values, "
        "double[] stdDevs, double[][] correlation) {\n"
        f'        return Propagation.propagate("{name}", {literal},\n'
        "            values, stdDevs, correlation, true);\n"
        "    }\n"
    )


def build() -> str:
    """Return the text of FluidTwophase.java with the generated block."""
    text = TARGET.read_text()
    body = "".join(starmap(method, rows()))
    block = BEGIN + body + END
    if BEGIN in text:
        head, rest = text.split(BEGIN, 1)
        tail = rest.split(END, 1)[1]
        return head + block + tail
    stripped = text.rstrip()
    if not stripped.endswith("}"):
        msg = "FluidTwophase.java does not end with a brace"
        raise SystemExit(msg)
    return stripped[:-1].rstrip() + "\n\n" + block + "}\n"


def check_names() -> None:
    """Fail when a function has no plain Java method."""
    text = TARGET.read_text()
    for name, _ in rows():
        if f"public static double {camel(name)}(" not in text:
            msg = f"no plain Java method for {name}"
            raise SystemExit(msg)


if __name__ == "__main__":
    check_names()
    out = build()
    if "--check" in sys.argv:
        sys.exit(0 if TARGET.read_text() == out else 1)
    TARGET.write_text(out)
