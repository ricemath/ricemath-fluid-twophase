"""Write the Swift wrapper files and the function table of the Swift page (standard library only).

Run: python3 -I tools/gen_swift.py [--check]

The C headers in capi/include are the only source of the function list. The words of the page come
from docs/pages/functions.md and the units come from java/README.md. With --check the program
writes nothing and exits 1 when a generated file differs.
"""

import re
import sys
from dataclasses import dataclass
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from gen_java_uncertain import camel

ROOT = Path(__file__).resolve().parent.parent
HEADERS = ("ricemath_fluidtwophase.h", "ricemath_fluid_twophase_uncertain.h")
SOURCES = ROOT / "swift" / "Sources" / "RiceMathFluidTwophase"
TESTS = ROOT / "swift" / "tests" / "RiceMathFluidTwophaseTests"
PAGE = ROOT / "swift" / "README.md"
BEGIN = "<!-- functions:begin -->"
END = "<!-- functions:end -->"
BANNER = (
    "// DO NOT EDIT. Written by python3 -I tools/gen_swift.py from the C headers.\n"
)
MISC = {"error_kind", "error_kind_name", "version", "note_text"}
DETAIL = "rm_fluidtwophase_error_detail"
DECL = re.compile(r"^(const char \*|int32_t )(rm_\w+)\(([^)]*)\);", re.MULTILINE)
COUNT = re.compile(r"/\* \w+: N = (\d+)[^\n]*\*/\n(?:int32_t )(rm_\w+)\(")


@dataclass
class Param:
    """One parameter of a C function."""

    ctype: str
    name: str


@dataclass
class Func:
    """One C function."""

    name: str
    params: list[Param]


@dataclass
class Form:
    """The f64 and f32 forms of a plain function with their measured forms."""

    base: str
    plain: dict[bool, Func]
    measured: dict[bool, Func]
    propagate: dict[bool, Func]


def parse_params(text: str) -> list[Param]:
    """Parse the parameter list of a C declaration."""
    params = []
    for raw in text.split(","):
        item = raw.strip()
        if item and item != "void":
            match = re.fullmatch(r"(.*?)(\w+)", item)
            if match is None:
                message = f"cannot read the parameter: {item}"
                raise ValueError(message)
            params.append(Param(match.group(1).strip(), match.group(2)))
    return params


def read_headers() -> tuple[list[Func], dict[str, int]]:
    """Return the functions of both headers and the input count of each propagate call."""
    text = "\n".join(
        (ROOT / "capi" / "include" / h).read_text(encoding="utf-8") for h in HEADERS
    )
    funcs = [Func(m.group(2), parse_params(m.group(3))) for m in DECL.finditer(text)]
    counts = {m.group(2): int(m.group(1)) for m in COUNT.finditer(text)}
    return funcs, counts


def group(funcs: list[Func]) -> dict[str, Form]:
    """Group the functions by base name."""
    forms: dict[str, Form] = {}
    patterns = (
        ("plain", re.compile(r"rm_fluidtwophase_(\w+?)(_f32)?")),
        ("propagate", re.compile(r"rm_fluidtwophase_(\w+?)_propagate(_f32)?")),
        ("measured", re.compile(r"rm_fluid_twophase_(\w+?)(_f32)?_u")),
    )
    for func in funcs:
        if (
            func.name.endswith(("_ratio", "_i64"))
            and func.name != "rm_fluidtwophase_slip_ratio"
        ):
            continue
        for kind, pattern in patterns:
            match = pattern.fullmatch(func.name)
            if kind == "plain" and (match is None or match.group(1) in MISC):
                continue
            if kind == "plain" and match and match.group(1).endswith("_propagate"):
                continue
            if match is None:
                continue
            base = match.group(1)
            form = forms.setdefault(base, Form(base, {}, {}, {}))
            getattr(form, kind)[match.group(2) is not None] = func
            break
    return forms


def kinds(func: Func) -> str:
    """Return d for a number and p for a phases value, one letter for each input."""
    return "".join("p" if "phases" in p.ctype else "d" for p in func.params[:-2])


def swift_types(*, single: bool, measured: bool) -> tuple[str, str, str]:
    """Return the Swift types of a number, of a phases value and of a result."""
    tail = "F32" if single else ""
    if measured:
        return f"Measured{tail}", f"MeasuredPhases{tail}", f"MeasuredResult{tail}"
    number = "Float" if single else "Double"
    return number, f"Phases{tail}", number


def signature(func: Func, *, single: bool, measured: bool) -> tuple[str, str]:
    """Return the Swift parameter list and the Swift result type of a call."""
    number, phases, result = swift_types(single=single, measured=measured)
    items = [
        f"{camel(p.name)}: {phases if 'phases' in p.ctype else number}"
        for p in func.params[:-2]
    ]
    if func.params[-2].ctype.startswith("rm_fluidtwophase_phases"):
        result = phases
    return ", ".join(items), result


def plain_function(base: str, func: Func, *, single: bool, measured: bool) -> str:
    """Return the Swift wrapper of one plain or measured call."""
    args, result = signature(func, single=single, measured=measured)
    out_type = func.params[-2].ctype.removesuffix("*").strip()
    scalar = out_type in ("double", "float")
    lines = [
        f"/// Calls `{func.name}`.",
        f"public func {camel(base)}({args}) throws -> {result} {{",
        f"    var out: {'Float' if single else 'Double'} = 0"
        if scalar
        else f"    var out = {out_type}()",
        f"    var detail = {DETAIL}()",
    ]
    call = []
    for param in func.params[:-2]:
        label = camel(param.name)
        if "phases" in param.ctype:
            lines.append(f"    var {label}C = {label}.c")
            call.append(f"&{label}C")
        else:
            call.append(f"{label}.c" if measured else label)
    call.extend(["&out", "&detail"])
    lines.extend(
        (
            f"    try check({func.name}({', '.join(call)}), detail)",
            "    return out" if scalar else f"    return {result}(out)",
            "}",
        )
    )
    return "\n".join(lines)


def propagate_function(base: str, func: Func, count: int, *, single: bool) -> str:
    """Return the Swift wrapper of one propagate call."""
    number = "Float" if single else "Double"
    return "\n".join(
        [
            f"/// Calls `{func.name}` with {count} inputs.",
            f"public func {camel(base)}Propagate(values: [{number}], stdDevs: [{number}],",
            f"    corr: [{number}]? = nil, gradient: Bool = false) throws",
            f"    -> Propagated<{number}> {{",
            f"    try propagateCall(values, stdDevs, corr, {count}, gradient) {{",
            f"        {func.name}($0, $1, $2, $3, $4, $5, $6, $7)",
            "    }",
            "}",
        ]
    )


def wrapper_files(forms: dict[str, Form], counts: dict[str, int]) -> dict[Path, str]:
    """Return the text of each generated file under Sources."""
    plain = [BANNER]
    measured = [BANNER]
    propagate = [BANNER]
    for form in forms.values():
        for single in (False, True):
            if single in form.plain:
                func = form.plain[single]
                plain.append(
                    plain_function(form.base, func, single=single, measured=False)
                )
            if single in form.measured:
                func = form.measured[single]
                measured.append(
                    plain_function(form.base, func, single=single, measured=True)
                )
            if single in form.propagate:
                func = form.propagate[single]
                count = counts[func.name]
                propagate.append(
                    propagate_function(form.base, func, count, single=single)
                )
    head = "import CRiceMathFluidTwophase\n"
    return {
        SOURCES / "Plain.swift": BANNER + head + "\n" + "\n\n".join(plain[1:]) + "\n",
        SOURCES / "Measured.swift": BANNER
        + head
        + "\n"
        + "\n\n".join(measured[1:])
        + "\n",
        SOURCES / "Propagate.swift": BANNER
        + head
        + "\n"
        + "\n\n".join(propagate[1:])
        + "\n",
    }


def dispatch_case(base: str, func: Func, *, single: bool) -> str:
    """Return one case of the replay switch."""
    number = "Float" if single else "Double"
    phases = "PhasesF32" if single else "Phases"
    args = []
    index = 0
    for param in func.params[:-2]:
        label = camel(param.name)
        if "phases" in param.ctype:
            fields = ["rhoLiquid", "rhoGas", "muLiquid", "muGas"]
            inner = ", ".join(
                f"{f}: {number}(a[{index + i}])" for i, f in enumerate(fields)
            )
            args.append(f"{label}: {phases}({inner})")
            index += 4
        else:
            args.append(f"{label}: {number}(a[{index}])")
            index += 1
    return (
        f'    case "{camel(base)}":\n'
        f"        try need(a, {index})\n"
        f"        return try {camel(base)}({', '.join(args)})"
    )


def dispatch_file(forms: dict[str, Form]) -> str:
    """Return the text of the generated replay switch."""
    parts = [BANNER + "import RiceMathFluidTwophase\n"]
    for single, name in ((False, "replayDouble"), (True, "replayFloat")):
        number = "Float" if single else "Double"
        cases = [
            dispatch_case(f.base, f.plain[single], single=single)
            for f in forms.values()
            if single in f.plain and f.base != "phases_new"
        ]
        parts.append(
            f"func {name}(_ name: String, _ a: [Double]) throws -> {number}? {{\n"
            "    switch name {\n"
            + "\n".join(cases)
            + "\n    default:\n        return nil\n    }\n}\n"
        )
    return "\n".join(parts)


def read_plain_words() -> dict[str, str]:
    """Return the In plain words paragraph of each function in docs/pages/functions.md."""
    text = (ROOT / "docs" / "pages" / "functions.md").read_text(encoding="utf-8")
    out: dict[str, str] = {}
    parts = re.split(r"^#{3,4}[ \t]+(.+)$", text, flags=re.MULTILINE)
    plain = re.compile(
        r"\*\*In plain words:\*\*[ \t]*(.*?)(?:\n[ \t]*\n|\Z)", re.DOTALL
    )
    for i in range(1, len(parts), 2):
        word = re.split(r"[\s(]", parts[i].strip().replace("`", ""))[0]
        match = plain.search(parts[i + 1].split("\n## ")[0])
        if match:
            out[word.replace("_", "").replace("::", "").lower()] = " ".join(
                match.group(1).split()
            )
    return out


def read_units() -> dict[str, tuple[str, str]]:
    """Return the inputs and the result text of each function of the Java page."""
    text = (ROOT / "java" / "README.md").read_text(encoding="utf-8")
    text = text.split("\n## Functions\n", maxsplit=1)[-1]
    out: dict[str, tuple[str, str]] = {}
    for block in re.split(r"^### ", text, flags=re.MULTILINE)[1:]:
        name = block.splitlines()[0].strip()
        inputs = re.findall(r"^- `(\w+)`: (.*)$", block, re.MULTILINE)
        result = re.search(r"^\*\*Result:\*\* (.*)$", block, re.MULTILINE)
        cell = "; ".join(f"`{camel(n)}`: {t}" for n, t in inputs) or "none"
        out[name] = (cell, result.group(1) if result else "")
    return out


def cell(text: str) -> str:
    """Return text that is safe inside a table cell."""
    return text.replace("|", "/").replace("\n", " ").strip()


def page_block(forms: dict[str, Form]) -> str:
    """Return the table and the sections of the page."""
    words = read_plain_words()
    units = read_units()
    rows = ["| Function | Inputs | Result |", "| --- | --- | --- |"]
    sections = []
    for form in forms.values():
        name = camel(form.base)
        args, result = signature(form.plain[False], single=False, measured=False)
        inputs, output = units.get(name, ("see the signature", "see the signature"))
        rows.append(f"| `{name}` | {cell(inputs)} | {cell(output)} |")
        plain = words.get(form.base.replace("_", "").lower(), "")
        if not plain:
            message = f"docs/pages/functions.md has no plain words for {form.base}"
            raise ValueError(message)
        sections.append(
            f"### {name}\n\n**In plain words:** {plain}\n\n"
            f"**Swift:** `func {name}({args}) throws -> {result}`"
        )
    return "\n".join(rows) + "\n\n" + "\n\n".join(sections)


def page_text(forms: dict[str, Form]) -> str:
    """Return the page with the generated block replaced."""
    text = PAGE.read_text(encoding="utf-8")
    start = text.index(BEGIN) + len(BEGIN)
    stop = text.index(END)
    return text[:start] + "\n\n" + page_block(forms) + "\n\n" + text[stop:]


def main() -> int:
    """Write or check the generated files."""
    check = "--check" in sys.argv[1:]
    funcs, counts = read_headers()
    forms = group(funcs)
    files = wrapper_files(forms, counts)
    files[TESTS / "ReplayDispatch.swift"] = dispatch_file(forms)
    if PAGE.is_file() and BEGIN in PAGE.read_text(encoding="utf-8"):
        files[PAGE] = page_text(forms)
    missing = ROOT / "swift/not-in-this-package.tsv"
    lines = [
        line
        for line in missing.read_text().splitlines()
        if not line.split("\t")[0].endswith(("_ratio", "_i64"))
    ]
    lines += [
        f"{f.name}\tthe forms of this language come with its own task"
        for f in funcs
        if f.name.endswith(("_ratio", "_i64"))
        and f.name != "rm_fluidtwophase_slip_ratio"
    ]
    files[missing] = "\n".join(lines) + "\n"
    bad = 0
    for path, text in files.items():
        old = path.read_text(encoding="utf-8") if path.is_file() else None
        if old == text:
            continue
        if check:
            sys.stderr.write(f"gen_swift: {path.relative_to(ROOT)} is not current\n")
            bad = 1
        else:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text, encoding="utf-8")
    return bad


if __name__ == "__main__":
    sys.exit(main())
