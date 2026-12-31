"""Write the generated Kotlin wrapper files and the function table of kotlin/README.md.

The Kotlin package is a thin layer over the Java classes in java/src/main/java. This tool reads
the Java sources, the C headers, the replay table of the Java tests and docs/pages/functions.md.
It writes the wrapper files, the replay dispatch of the tests, kotlin/not-in-this-package.tsv and
the part of the page between two marker comments.
Run: python3 -I tools/gen_kotlin.py [--check]
"""

import re
import sys
from dataclasses import dataclass, field
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
JAVA_DIR = ROOT / "java/src/main/java/com/ricemath/fluidtwophase"
MAIN_DIR = ROOT / "kotlin/src/main/kotlin/com/ricemath/fluidtwophase/kotlin"
TEST_DIR = ROOT / "kotlin/src/test/kotlin"
PAGE = ROOT / "kotlin/README.md"
TSV = ROOT / "kotlin/not-in-this-package.tsv"
BEGIN = "<!-- BEGIN GENERATED FUNCTIONS (python3 -I tools/gen_kotlin.py) -->"
END = "<!-- END GENERATED FUNCTIONS -->"
HEADER = (
    "// DO NOT EDIT: written by tools/gen_kotlin.py from the Java sources.\n"
    "// Run python3 -I tools/gen_kotlin.py to write it again.\n\n"
)
PACKAGE = "package com.ricemath.fluidtwophase.kotlin\n\n"
JAVA_IMPORT = "import com.ricemath.fluidtwophase.FluidTwophase as JavaFluidTwophase\n\n"
TYPES = {
    "double": "Double",
    "float": "Float",
    "double[]": "DoubleArray",
    "double[][]": "Array<DoubleArray>?",
    "String": "String",
}
METHOD = re.compile(
    r"/\*\*((?:(?!\*/).)*?)\*/\s*public static (\S+) (\w+)\(([^)]*)\) \{", re.DOTALL
)
CONSTANT = re.compile(
    r"/\*\*((?:(?!\*/).)*?)\*/\s*public static final double (\w+) = ([0-9.]+);",
    re.DOTALL,
)
FORM_FILES = {
    "double": "Functions.kt",
    "float": "FunctionsF32.kt",
    "measured": "FunctionsMeasured.kt",
}
RUST_ONLY = (
    "batch_kernel",
    "homogeneous_density_batch",
    "homogeneous_void_fraction_batch",
    "mcadams_viscosity_batch",
    "slip_void_fraction_batch",
)
NOT_IN_PACKAGE = {
    "rm_fluidtwophase_error_kind": (
        "the C function turns a status number into a kind number; Kotlin gives ErrorKind"
    ),
    "rm_fluidtwophase_error_kind_name": (
        "the C function names a kind number; use ErrorKind.name"
    ),
    "rm_fluidtwophase_note_text": (
        "the C function names a note number; the Java package gives each note as a Warning"
    ),
}


@dataclass
class Method:
    """One public static method of the Java class."""

    name: str
    returns: str
    params: list[tuple[str, str]]
    doc: str
    param_docs: dict[str, str] = field(default_factory=dict)

    @property
    def form(self) -> str:
        """Return the form of the method: double, float, measured or propagate."""
        types = {t for t, _ in self.params}
        if self.name.endswith("Propagate") and "double[]" in types:
            return "propagate"
        if "Measured" in types:
            return "measured"
        if types & {"float", "PhasesF32"} or self.returns == "PhasesF32":
            return "float"
        return "double"

    @property
    def base(self) -> str:
        """Return the name of the function without the Propagate ending."""
        return self.name.removesuffix("Propagate")


def kotlin_type(java_type: str) -> str:
    """Return the Kotlin type of a Java type."""
    return TYPES.get(java_type, java_type)


def clean(text: str) -> str:
    """Return javadoc text in KDoc form."""
    text = re.sub(r"\{@code ([^}]*)\}", r"`\1`", text)
    return " ".join(text.split())


def parse_doc(raw: str) -> tuple[str, dict[str, str], str]:
    """Return the description, the parameter texts and the return text of a javadoc block."""
    lines = [re.sub(r"^\s*\*? ?", "", row).rstrip() for row in raw.strip().splitlines()]
    text = "\n".join(lines)
    head, *tags = re.split(r"\n@", text)
    params = {}
    returns = ""
    for tag in tags:
        word, _, rest = tag.partition(" ")
        if word == "param":
            pname, _, ptext = rest.partition(" ")
            params[pname] = clean(ptext)
        elif word == "return":
            returns = clean(rest)
    return clean(head), params, returns


def java_methods() -> list[Method]:
    """Return the public static methods of FluidTwophase.java."""
    text = (JAVA_DIR / "FluidTwophase.java").read_text(encoding="utf-8")
    found = []
    for raw, returns, name, arguments in METHOD.findall(text):
        params = [
            tuple(a.strip().rsplit(" ", 1)) for a in arguments.split(",") if a.strip()
        ]
        doc, pdocs, _ = parse_doc(raw)
        found.append(Method(name, returns, params, doc, pdocs))
    return found


def kdoc(method: Method) -> str:
    """Return the KDoc block of a wrapper function."""
    rows = ["/**", f" * {method.doc}", " *"]
    rows.extend(
        f" * @param {n} {method.param_docs.get(n, n)}" for _, n in method.params
    )
    rows.extend(
        (
            " * @return the result of the Java method of the same name",
            " * @throws FluidTwophaseException when the C library rejects an input",
            " */",
        )
    )
    return "\n".join(rows)


def signature(method: Method) -> str:
    """Return the Kotlin signature of a wrapper function, without the body."""
    parts = []
    for jtype, name in method.params:
        ktype = kotlin_type(jtype)
        default = " = null" if jtype == "double[][]" else ""
        parts.append(f"{name}: {ktype}{default}")
    return f"fun {method.name}({', '.join(parts)}): {kotlin_type(method.returns)}"


def wrapper(method: Method) -> str:
    """Return the Kotlin source of one wrapper function."""
    names = ", ".join(n for _, n in method.params)
    return f"{kdoc(method)}\n{signature(method)} =\n    JavaFluidTwophase.{method.name}({names})\n"


def constants() -> str:
    """Return the Kotlin source of the constants of the Java class."""
    text = (JAVA_DIR / "FluidTwophase.java").read_text(encoding="utf-8")
    out = []
    for raw, name, value in CONSTANT.findall(text):
        doc = clean(re.sub(r"^\s*\*? ?", "", raw, flags=re.MULTILINE))
        out.append(f"/** {doc} */\nconst val {name}: Double = {value}\n")
    return "\n".join(out)


def wrapper_files(methods: list[Method]) -> dict[Path, str]:
    """Return the text of each generated wrapper file."""
    groups: dict[str, list[Method]] = {"double": [], "float": [], "measured": []}
    for method in methods:
        form = "measured" if method.form == "propagate" else method.form
        groups[form].append(method)
    files = {}
    for form, name in FORM_FILES.items():
        body = "\n".join(wrapper(m) for m in groups[form])
        extra = constants() + "\n" if form == "double" else ""
        files[MAIN_DIR / name] = HEADER + PACKAGE + JAVA_IMPORT + extra + body
    return files


def replay_entries() -> list[tuple[str, str]]:
    """Return the (method name, argument kinds) rows of the Java replay table."""
    text = (
        ROOT / "java/src/test/java/com/ricemath/fluidtwophase/ReplayTable.java"
    ).read_text(encoding="utf-8")
    return re.findall(r'"(\w+):([dp]+)"', text)


def replay_arguments(kinds: str, *, single: bool) -> str:
    """Return the Kotlin argument list that reads kinds from the array a."""
    out = []
    index = 0
    suffix = ".toFloat()" if single else ""
    for kind in kinds:
        if kind == "d":
            out.append(f"a[{index}]{suffix}")
            index += 1
        else:
            items = ", ".join(f"a[{index + i}]{suffix}" for i in range(4))
            out.append(f"{'PhasesF32' if single else 'Phases'}({items})")
            index += 4
    return ", ".join(out)


def replay_file() -> str:
    """Return the text of the generated replay dispatch of the tests."""
    entries = replay_entries()
    head = HEADER + PACKAGE
    names = ", ".join(f'"{n}"' for n, _ in entries)
    note = "/** The names of the functions that have replay data. */"
    parts = [head + f"{note}\nval replayNames = listOf({names})\n"]
    parts.extend(
        (
            "/** Calls the double form of function number [id] with the numbers [a]. */",
            "fun replayDouble(id: Int, a: DoubleArray): Double = when (id) {",
        )
    )
    parts.extend(
        f"    {i} -> {n}({replay_arguments(k, single=False)})"
        for i, (n, k) in enumerate(entries)
    )
    parts.extend(
        (
            '    else -> error("unknown function number $id")\n}\n',
            "/** Calls the float form of function number [id] with the numbers [a]. */",
            "fun replayFloat(id: Int, a: DoubleArray): Float = when (id) {",
        )
    )
    parts.extend(
        f"    {i} -> {n}({replay_arguments(k, single=True)})"
        for i, (n, k) in enumerate(entries)
    )
    parts.append('    else -> error("unknown function number $id")\n}\n')
    return "\n".join(parts)


def split_sections(text: str) -> dict[str, str]:
    """Return the body of each ### section of functions.md, by normal name."""
    parts = re.split(r"^### +(.+)$", text, flags=re.MULTILINE)
    out = {}
    for i in range(1, len(parts), 2):
        word = re.split(r"[\s(]", parts[i].strip().replace("`", ""))[0]
        out[word.replace("_", "").lower()] = parts[i + 1].split("\n## ")[0]
    return out


@dataclass
class Info:
    """The words of the page for one function."""

    plain: str
    inputs: list[str]
    result: str


def snake(name: str) -> str:
    """Return the snake case form of a lower camel case name."""
    return re.sub(r"([A-Z])", lambda m: "_" + m.group(1).lower(), name)


def info_for(method: Method, sections: dict[str, str]) -> Info:
    """Return the page words of a function from functions.md, or from the javadoc."""
    key = method.base.lower()
    body = sections.get(key) or sections.get(
        "phases::new" if key == "phasesnew" else key
    )
    if body is None:
        inputs = [
            f"`{snake(n)}`: {method.param_docs.get(n, '')}" for _, n in method.params
        ]
        return Info(
            method.doc, inputs, f"A `{kotlin_type(method.returns)}` value, no unit."
        )
    plain = re.search(
        r"\*\*In plain words:\*\*[ \t]*(.*?)(?:\n[ \t]*\n|\Z)", body, re.DOTALL
    )
    inputs = re.search(r"\*\*Inputs:\*\*\n((?:- .*\n?)+)", body)
    result = re.search(r"\*\*Result:\*\*[ \t]*(.*)", body)
    return Info(
        " ".join(plain.group(1).split()) if plain else method.doc,
        inputs.group(1).strip().splitlines() if inputs else [],
        result.group(1).strip() if result else "",
    )


def cell(text: str) -> str:
    """Return text that is safe inside one table cell."""
    return text.replace("|", "/").replace("\n", " ")


def short_inputs(lines: list[str]) -> str:
    """Return the inputs of a function as one table cell with the units."""
    out = []
    for row in lines:
        match = re.match(r"- `(\w+)`: (.*)", row)
        if match:
            out.append(
                f"`{match.group(1)}` {match.group(2).split('. ')[0].rstrip('.')}"
            )
    return cell("; ".join(out)) if out else "none"


def page_part(methods: list[Method]) -> str:
    """Return the generated part of the page: the table and one section per function."""
    sections = split_sections(
        (ROOT / "docs/pages/functions.md").read_text(encoding="utf-8")
    )
    groups: dict[str, list[Method]] = {}
    for method in methods:
        groups.setdefault(method.base, []).append(method)
    table = [
        "| Function | Inputs, with units | Result, with unit | Forms |",
        "| --- | --- | --- | --- |",
    ]
    detail = []
    for base, items in groups.items():
        first = next((m for m in items if m.form == "double"), items[0])
        info = info_for(first, sections)
        forms = ", ".join(sorted({m.form for m in items}))
        table.append(
            f"| `{base}` | {short_inputs(info.inputs)} | {cell(info.result)} | {forms} |"
        )
        lines = [f"### {base}", "", f"**In plain words:** {info.plain}", ""]
        lines.append("**Inputs:**")
        lines.extend(info.inputs or ["- none"])
        lines.extend(["", f"**Result:** {info.result}", ""])
        lines.extend(f"**Kotlin:** `{signature(m)}`\n" for m in items)
        detail.append("\n".join(lines))
    reason = "Not in this package: the function is in the Rust library only."
    table.extend(f"| `{name}` | none | {reason} | none |" for name in RUST_ONLY)
    head = "## Functions\n\n" + "\n".join(table) + "\n\n"
    return head + "\n".join(detail)


def header_names() -> list[str]:
    """Return the names of the functions in the two C headers."""
    names = set()
    for name in ("ricemath_fluidtwophase.h", "ricemath_fluid_twophase_uncertain.h"):
        text = (ROOT / "capi/include" / name).read_text(encoding="utf-8")
        names.update(re.findall(r"\b(rm_fluidtwophase_\w+)\(", text))
    return sorted(names)


def tsv_text() -> str:
    """Return the text of kotlin/not-in-this-package.tsv."""
    rows = []
    for name in header_names():
        if name in NOT_IN_PACKAGE:
            rows.append(f"{name}\t{NOT_IN_PACKAGE[name]}")
        elif (
            name.endswith(("_ratio", "_i64")) and name != "rm_fluidtwophase_slip_ratio"
        ):
            rows.append(f"{name}\tthe forms of this language come with its own task")
        elif name.endswith("_propagate_f32"):
            reason = "the Java package has no float form of an uncertain function; Kotlin has none"
            rows.append(f"{name}\t{reason}")
    return "\n".join(rows) + "\n"


def page_text(methods: list[Method]) -> str:
    """Return the page with the generated part between the marker comments."""
    text = PAGE.read_text(encoding="utf-8")
    start = text.find(BEGIN)
    stop = text.find(END)
    if start < 0 or stop < start:
        message = "kotlin/README.md has no pair of generator marker comments"
        raise SystemExit(message)
    return text[: start + len(BEGIN)] + "\n\n" + page_part(methods) + "\n" + text[stop:]


def outputs() -> dict[Path, str]:
    """Return every file that the generator writes, with its text."""
    methods = java_methods()
    files = wrapper_files(methods)
    files[TEST_DIR / "ReplayDispatch.kt"] = replay_file()
    files[TSV] = tsv_text()
    files[PAGE] = page_text(methods)
    return files


def main(argv: list[str]) -> int:
    """Write the files, or with --check compare them and report a difference."""
    check = "--check" in argv
    bad = []
    for path, text in outputs().items():
        old = path.read_text(encoding="utf-8") if path.is_file() else None
        if old == text:
            continue
        if check:
            bad.append(path.relative_to(ROOT).as_posix())
        else:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text, encoding="utf-8")
    if bad:
        print("not current, run python3 -I tools/gen_kotlin.py: " + " ".join(bad))
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
