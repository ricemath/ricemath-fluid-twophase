"""Generate the PHP wrapper, the C declarations and the function table of the PHP page.

The input is the two C headers of the capi crate and docs/pages/functions.md.
The output is php/src/declarations.h, php/src/FluidTwophase.php and the part of
php/README.md between the two marker comments.

Use: python3 -I tools/gen_php.py [--check]
"""

from __future__ import annotations

import re
import sys
from dataclasses import dataclass
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from gen_java_uncertain import camel

ROOT = Path(__file__).resolve().parent.parent
HEADERS = (
    ROOT / "capi" / "include" / "ricemath_fluidtwophase.h",
    ROOT / "capi" / "include" / "ricemath_fluid_twophase_uncertain.h",
)
FUNCTIONS_PAGE = ROOT / "docs" / "pages" / "functions.md"
DECLARATIONS = ROOT / "php" / "src" / "declarations.h"
WRAPPER = ROOT / "php" / "src" / "FluidTwophase.php"
README = ROOT / "php" / "README.md"
BEGIN = "<!-- functions:begin (made by tools/gen_php.py, do not edit) -->"
END = "<!-- functions:end -->"
HAND = frozenset({"error_kind", "error_kind_name", "version", "note_text"})
PREFIX = re.compile(r"^rm_fluid_?twophase_")
SUFFIXES = (
    ("_propagate_f32", "propagate_f32"),
    ("_propagate", "propagate"),
    ("_f32_u", "measured_f32"),
    ("_u", "measured"),
    ("_f32", "f32"),
)
PHP_SUFFIX = {
    "plain": "",
    "f32": "F32",
    "measured": "Measured",
    "measured_f32": "MeasuredF32",
    "propagate": "Propagate",
    "propagate_f32": "PropagateF32",
}
PHASES_NEW_ROW = (
    "| `phasesNew` | rho_liquid (in kg/m³); rho_gas (in kg/m³); mu_liquid (in Pa s); "
    "mu_gas (in Pa s) | A `Phases` value, no unit | double, float |"
)
HEAD = "<?php\n// DO NOT EDIT: made by tools/gen_php.py from the C headers.\n"


@dataclass(frozen=True)
class Param:
    """One parameter of a C function."""

    ctype: str
    name: str


@dataclass(frozen=True)
class Func:
    """One C function of a header."""

    name: str
    ret: str
    params: tuple[Param, ...]


def split_statements(text: str) -> list[str]:
    """Split C text into statements at semicolons outside braces."""
    out: list[str] = []
    depth = 0
    current: list[str] = []
    for char in text:
        if char == "{":
            depth += 1
        elif char == "}":
            depth -= 1
        if char == ";" and depth == 0:
            out.append(" ".join("".join(current).split()))
            current = []
        else:
            current.append(char)
    return [s for s in out if s]


def statements_of(text: str) -> list[str]:
    """Return the declarations of a header, without comments and preprocessor lines."""
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.DOTALL)
    keep = [
        line
        for line in text.splitlines()
        if not line.lstrip().startswith("#")
        and line.strip() not in ('extern "C" {', "}")
    ]
    return split_statements("\n".join(keep))


def parse_param(text: str) -> Param:
    """Parse one parameter such as `const double *values`."""
    match = re.fullmatch(r"(.*?)(\w+)", text.strip())
    if match is None:
        message = f"cannot parse the parameter: {text}"
        raise ValueError(message)
    return Param(match.group(1).strip(), match.group(2))


def parse_func(statement: str) -> Func | None:
    """Return the function of a statement, or None for a type."""
    match = re.fullmatch(r"(.*?)\b(rm_\w+)\((.*)\)", statement)
    if match is None:
        return None
    args = match.group(3).strip()
    params = () if args == "void" else tuple(parse_param(a) for a in args.split(","))
    return Func(match.group(2), match.group(1).strip(), params)


def read_headers() -> tuple[list[str], list[Func]]:
    """Return the type declarations (each one time) and the functions of both headers."""
    types: list[str] = []
    funcs: list[Func] = []
    for path in HEADERS:
        for statement in statements_of(path.read_text(encoding="utf-8")):
            func = parse_func(statement)
            if func is not None:
                if not (
                    func.name.endswith(("_ratio", "_i64"))
                    and func.name != "rm_fluidtwophase_slip_ratio"
                ):
                    funcs.append(func)
            elif statement.startswith("typedef") and statement not in types:
                types.append(statement)
    return types, funcs


def read_counts() -> dict[str, tuple[int, str]]:
    """Return the input count and the input names of each propagate function."""
    text = HEADERS[1].read_text(encoding="utf-8")
    found = re.findall(r"/\* (\w+): N = (\d+): ([^*]*?) \*/", text)
    return {name: (int(n), names) for name, n, names in found}


def classify(name: str) -> tuple[str, str]:
    """Return the base name and the form of a C function name."""
    bare = PREFIX.sub("", name)
    if bare in HAND:
        return bare, "hand"
    for suffix, form in SUFFIXES:
        if bare.endswith(suffix):
            return bare.removesuffix(suffix), form
    return bare, "plain"


def php_type(param: Param, form: str) -> str:
    """Return the PHP type of an input parameter."""
    if "phases" in param.ctype:
        return "MeasuredPhases" if form.startswith("measured") else "Phases"
    if param.ctype.startswith("rm_measured"):
        return "Measured"
    return "float"


def php_inputs(func: Func, form: str) -> list[str]:
    """Return the PHP parameter declarations of a plain or measured function."""
    params = func.params[:-2]
    return [f"{php_type(p, form)} ${camel(p.name)}" for p in params]


def method_text(func: Func, counts: dict[str, tuple[int, str]]) -> str:
    """Return the PHP method of one C function."""
    base, form = classify(func.name)
    method = camel(base) + PHP_SUFFIX[form]
    f32 = "true" if form.endswith("f32") else "false"
    if form.startswith("propagate"):
        count, names = counts[base]
        head = f"public static function {method}(array $values, array $stdDevs, "
        head += "?array $corr = null, bool $gradient = false): MeasuredResult"
        call = f"Native::propagate('{func.name}', {f32}, {count}, "
        call += "$values, $stdDevs, $corr, $gradient)"
        doc = f"Call `{func.name}` with {count} inputs in this order: {names}."
    else:
        args = ", ".join(f"${camel(p.name)}" for p in func.params[:-2])
        if form.startswith("measured"):
            kind, ret = "measured", "MeasuredResult"
        elif base == "phases_new":
            kind, ret = "phasesOut", "Phases"
        else:
            kind, ret = "real", "float"
        head = f"public static function {method}({', '.join(php_inputs(func, form))}): {ret}"
        call = f"Native::{kind}('{func.name}', {f32}, [{args}])"
        doc = f"Call `{func.name}`."
    return f"    /** {doc} */\n    {head}\n    {{\n        return {call};\n    }}\n"


def wrapper_text(funcs: list[Func], counts: dict[str, tuple[int, str]]) -> str:
    """Return the text of php/src/FluidTwophase.php."""
    body = [method_text(f, counts) for f in funcs if classify(f.name)[1] != "hand"]
    text = HEAD + "declare(strict_types=1);\n\nnamespace RiceMath\\FluidTwophase;\n\n"
    text += "/** One static method for each function of the C library. */\n"
    text += "final class FluidTwophase\n{\n" + "\n".join(body) + "}\n"
    return text


def declarations_text(types: list[str], headers: list[str]) -> str:
    """Return the text of php/src/declarations.h."""
    lines = ["/* DO NOT EDIT: made by tools/gen_php.py from the C headers. */"]
    lines += [t + ";" for t in types]
    lines += [s + ";" for s in headers]
    return "\n".join(lines) + "\n"


def prototypes() -> list[str]:
    """Return the function prototypes of both headers as one-line statements."""
    out: list[str] = []
    for path in HEADERS:
        out += [
            s
            for s in statements_of(path.read_text(encoding="utf-8"))
            if parse_func(s) is not None
        ]
    return out


def page_sections() -> dict[str, str]:
    """Return the text of each `### name` section of docs/pages/functions.md."""
    text = FUNCTIONS_PAGE.read_text(encoding="utf-8")
    parts = re.split(r"^### `(\w+)`\n", text, flags=re.MULTILINE)
    return {parts[i]: parts[i + 1].split("\n## ")[0] for i in range(1, len(parts), 2)}


def paragraph(section: str, label: str) -> str:
    """Return the paragraph that starts with a bold label, or an empty text."""
    match = re.search(
        rf"\*\*{re.escape(label)}\*\*.*?(?:\n[ \t]*\n|\Z)", section, re.DOTALL
    )
    return match.group(0).strip() if match else ""


def unit_of(line: str) -> str:
    """Return `name (unit)` for one bullet of the input list."""
    match = re.match(r"- `(\w+)`: (.*)", line)
    if match is None:
        return ""
    unit = re.search(r"(no unit|in [^.]*?)(?:\.|$)", match.group(2))
    if unit:
        return f"{match.group(1)} ({unit.group(1)})"
    return f"{match.group(1)} (a value of the type Phases)"


def table_row(base: str, section: str, forms: list[str]) -> str:
    """Return the table line of one function."""
    if base == "phases_new":
        return PHASES_NEW_ROW
    inputs = paragraph(section, "Inputs:").splitlines()[1:]
    cells = "; ".join(u for u in (unit_of(line) for line in inputs) if u) or "none"
    result = paragraph(section, "Result:").removeprefix("**Result:**").strip()
    result = result.split(". ")[0].rstrip(".").replace("|", "/")
    return f"| `{camel(base)}` | {cells.replace('|', '/')} | {result} | {', '.join(forms)} |"


def signature_line(funcs: list[Func], base: str) -> str:
    """Return the PHP signature line of the plain form of a function."""
    for func in funcs:
        if classify(func.name) == (base, "plain"):
            args = ", ".join(php_inputs(func, "plain"))
            ret = "Phases" if base == "phases_new" else "float"
            return f"`FluidTwophase::{camel(base)}({args}): {ret}`"
    return f"`FluidTwophase::{camel(base)}(...)`"


def section_text(base: str, section: str, funcs: list[Func]) -> str:
    """Return the `###` section of one function for the page."""
    words = paragraph(section, "In plain words:") or (
        "**In plain words:** Packs the density and the viscosity of the liquid and of the gas "
        "into one checked value. You make it once and pass it to most other functions."
    )
    parts = [f"### {camel(base)}", words]
    parts += [
        p for p in (paragraph(section, "Inputs:"), paragraph(section, "Result:")) if p
    ]
    parts.append(f"**PHP:** {signature_line(funcs, base)}")
    return "\n\n".join(parts) + "\n"


def page_block(funcs: list[Func]) -> str:
    """Return the generated part of the page, from the first to the last marker."""
    sections = page_sections()
    forms: dict[str, list[str]] = {}
    for func in funcs:
        base, form = classify(func.name)
        if form != "hand":
            forms.setdefault(base, []).append(form)
    names = {"plain": "double", "f32": "float", "measured": "measured"}
    names |= {"measured_f32": "measured float", "propagate": "propagate"}
    names |= {"propagate_f32": "propagate float"}
    head = "| Function | Inputs, with units | Result | Forms |\n|---|---|---|---|\n"
    rows = [
        table_row(b, sections.get(b, ""), [names[f] for f in fs])
        for b, fs in forms.items()
    ]
    body = [section_text(b, sections.get(b, ""), funcs) for b in forms]
    return "\n".join([BEGIN, "", head + "\n".join(rows), "", "\n".join(body), END])


def readme_text(funcs: list[Func]) -> str:
    """Return the page with the generated block put in."""
    text = README.read_text(encoding="utf-8")
    start, stop = text.find(BEGIN), text.find(END)
    if start < 0 or stop < 0:
        message = "php/README.md has no function markers"
        raise ValueError(message)
    return text[:start] + page_block(funcs) + text[stop + len(END) :]


def missing_forms() -> str:
    """Record the C forms reserved for the PHP number-form task."""
    path = ROOT / "php/not-in-this-package.tsv"
    lines = [
        line
        for line in path.read_text().splitlines()
        if not line.split("\t")[0].endswith(("_ratio", "_i64"))
    ]
    for header in HEADERS:
        names = re.findall(
            r"\b(rm_fluidtwophase_\w+(?:_ratio|_i64))\(", header.read_text()
        )
        names = [name for name in names if name != "rm_fluidtwophase_slip_ratio"]
        lines += [
            f"{name}\tthe forms of this language come with its own task"
            for name in names
        ]
    return "\n".join(lines) + "\n"


def outputs() -> dict[Path, str]:
    """Return the text of each generated file."""
    types, funcs = read_headers()
    counts = read_counts()
    return {
        DECLARATIONS: declarations_text(types, prototypes()),
        WRAPPER: wrapper_text(funcs, counts),
        README: readme_text(funcs),
        ROOT / "php/not-in-this-package.tsv": missing_forms(),
    }


def main(argv: list[str]) -> int:
    """Write the files, or with --check only compare them."""
    check = "--check" in argv
    status = 0
    for path, text in outputs().items():
        current = path.read_text(encoding="utf-8") if path.is_file() else None
        if current == text:
            continue
        if check:
            print(
                f"{path.relative_to(ROOT)} is not up to date; run python3 -I tools/gen_php.py"
            )
            status = 1
        else:
            path.write_text(text, encoding="utf-8")
    return status


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
