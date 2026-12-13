"""Check the user pages of the repository (standard library only).

Run: python3 -I tools/check_pages.py [--self-test]

docs/pages/functions.md needs a "###" header and an "In plain words" paragraph for each public
function of the crate root. Each other page that has the line "<!-- user-page -->" needs the
Languages line, the footer and "## Release notes". It may hold no banned text outside a last
"## Technical notes" section. It must repeat the exact "In plain words" paragraph of each function
that it documents. It may leave out a function only with a line "Not in this language: <names>".
"""

import pathlib
import re
import sys
import tempfile

BASE = "https://github.com/ricemath/ricemath-fluid-twophase/blob/main/"
UC = BASE + "docs/pages/under-construction.md#"
LANGUAGES = "**Languages:** " + " | ".join(
    [
        f"[Rust]({BASE}README.md)",
        f"[Go]({BASE}go/README.md)",
        f"[Python]({BASE}python/README.md)",
        f"[JavaScript and TypeScript]({BASE}wasm/js/README.md)",
        f"[C]({BASE}docs/c-api.md)",
        f"[R (under construction)]({UC}r)",
        f"[Perl]({BASE}docs/perl.md)",
        f"[Java (under construction)]({UC}java)",
        f"[Ada (under construction)]({UC}ada)",
        f"[Kotlin (under construction)]({UC}kotlin)",
        f"[Fortran (under construction)]({UC}fortran)",
        f"[MATLAB and Octave]({BASE}docs/matlab.md)",
        f"[C# and .NET (under construction)]({UC}csharp)",
        f"[Excel]({BASE}docs/excel.md)",
        f"[PHP (under construction)]({UC}php)",
        f"[Swift (under construction)]({UC}swift)",
        f"[Visual Basic (under construction)]({UC}vb)",
    ]
)
MARK = "<!-- user-page -->"
FOOTER = (
    "---\n"
    "**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, "
    "who makes this library.\n\n"
    "Copyright (c) 2026 Kevin J. Rice. Licensed under the "
    f"[MIT licence]({BASE}LICENSE-MIT) or the "
    f"[Apache Licence 2.0]({BASE}LICENSE-APACHE), at your option.\n\n" + MARK
)
BANNED = [
    "factory-progress",
    "dev-0",
    "PLAN.md",
    "mutants",
    "lint standard",
    "fixture",
    "route O",
    "route X",
    "not yet published",
    "names no overlap",
]
PAGES = ["README.md", "python/README.md", "wasm/js/README.md", "go/README.md"]
PAGES += ["docs/*.md", "docs/pages/*.md"]
NO_NOTES = ("functions.md", "under-construction.md")
PLAIN = re.compile(r"\*\*In plain words:\*\*[ \t]*(.*?)(?:\n[ \t]*\n|\Z)", re.DOTALL)


def norm(name: str) -> str:
    """Return a name without case, backticks and underscores."""
    return name.replace("_", "").replace("`", "").lower()


def crate_functions(root: pathlib.Path) -> set[str]:
    """Return the names of the public functions at the crate root (src/lib.rs)."""
    text = (root / "src" / "lib.rs").read_text(encoding="utf-8")
    names: set[str] = set()
    for block in re.findall(r"^pub use [\w:]+::\{(.*?)\};", text, re.DOTALL | re.MULTILINE):
        words = re.findall(r"[A-Za-z_0-9]+", block)
        names.update(w for w in words if re.fullmatch(r"[a-z_0-9]+", w))
    names.update(re.findall(r"^pub use [\w:]+::([a-z_0-9]+);", text, re.MULTILINE))
    return names


def sections(text: str) -> dict[str, str | None]:
    """Map each normalised ### or #### header name to its plain-words paragraph or None."""
    out: dict[str, str | None] = {}
    parts = re.split(r"^#{3,4}[ \t]+(.+)$", text, flags=re.MULTILINE)
    for i in range(1, len(parts), 2):
        word = re.split(r"[\s(]", parts[i].strip().replace("`", ""))[0]
        match = PLAIN.search(parts[i + 1].split("\n## ")[0])
        out[norm(word)] = " ".join(match.group(1).split()) if match else None
    return out


def lookup(table: dict, name: str) -> str | None:
    """Return the key of a function in a table, with an optional New prefix, or None."""
    key = norm(name)
    for candidate in (key, key[3:] if key.startswith("new") else key):
        if candidate in table:
            return candidate
    return None


def page_files(root: pathlib.Path) -> list[pathlib.Path]:
    """Return the page files that exist, without duplicates."""
    seen: list[pathlib.Path] = []
    for pattern in PAGES:
        seen.extend(p for p in sorted(root.glob(pattern)) if p.is_file() and p not in seen)
    return seen


def check_functions_page(root: pathlib.Path, funcs: set[str]) -> list[str]:
    """Check that functions.md has a header and a plain-words paragraph for each function."""
    path = root / "docs" / "pages" / "functions.md"
    if not path.is_file():
        return ["docs/pages/functions.md: the page is missing"]
    table = sections(path.read_text(encoding="utf-8"))
    errors = []
    for name in sorted(funcs):
        key = lookup(table, name)
        if key is None:
            errors.append(f"docs/pages/functions.md: no ### header for function {name}")
        elif not table[key]:
            errors.append(f"docs/pages/functions.md: no In plain words paragraph for {name}")
    return errors


def check_text(rel: str, name: str, text: str) -> list[str]:
    """Check the Languages line, footer, release notes and banned text of one page."""
    errors = []
    if LANGUAGES not in text:
        errors.append(f"{rel}: the Languages line is missing or changed")
    if FOOTER not in text:
        errors.append(f"{rel}: the footer text is missing or changed")
    if name not in NO_NOTES and "## Release notes" not in text:
        errors.append(f"{rel}: the section ## Release notes is missing")
    body = text.split("\n## Technical notes")[0]
    errors.extend(f"{rel}: banned text '{word}'" for word in BANNED if word in body)
    return errors


def check_functions(rel: str, text: str, funcs: set[str], reference: dict) -> list[str]:
    """Check the functions that one page documents or leaves out."""
    table = sections(text)
    left_out: dict[str, int] = {}
    for line in re.findall(r"^Not in this language:(.*)$", text, re.MULTILINE):
        left_out.update(dict.fromkeys(norm(n) for n in re.findall(r"[A-Za-z_0-9]+", line)))
    errors = []
    for name in sorted(funcs):
        key = lookup(table, name)
        if key is None:
            if lookup(left_out, name) is None:
                errors.append(f"{rel}: function {name} is missing and not left out by a line")
        elif table[key] != reference.get(norm(name)):
            errors.append(f"{rel}: the In plain words paragraph of {name} differs")
    return errors


def check(root: pathlib.Path) -> list[str]:
    """Return the faults of all pages under root."""
    funcs = crate_functions(root)
    errors = check_functions_page(root, funcs)
    ref_path = root / "docs" / "pages" / "functions.md"
    reference = sections(ref_path.read_text(encoding="utf-8")) if ref_path.is_file() else {}
    for path in page_files(root):
        text = path.read_text(encoding="utf-8")
        if MARK not in text:
            continue
        rel = path.relative_to(root).as_posix()
        errors.extend(check_text(rel, path.name, text))
        if path.name != "under-construction.md":
            errors.extend(check_functions(rel, text, funcs, reference))
    return errors


def self_test() -> int:
    """Run each fault case on a small tree and return the exit code."""
    plain = {"rafter_length": "Tells you how long to cut.", "roof_area": "Tells you the area."}
    lib = "pub use roof::{rafter_length, roof_area, Roof, ROOF_K};\n"
    head = [LANGUAGES, ""]
    body = [f"### `{n}`\n\n**In plain words:** {p}\n\n**Inputs:** none\n" for n, p in plain.items()]
    good = "\n".join(head + body + [FOOTER, ""])
    first = f"### rafterLength\n\n**In plain words:** {plain['rafter_length']}\n\n"
    second = f"### RoofArea\n\n**In plain words:** {plain['roof_area']}\n\n"
    notes = "## Release notes\n\n"
    other = "\n".join(head) + "\n" + notes + first + second + FOOTER + "\n"
    cut = "\n".join(head) + "\n" + notes + first
    cases = [
        ("good", good, other, 0),
        ("missing function", good.replace("### `roof_area`", "### `x`"), other, 1),
        ("changed words", good, other.replace("how long", "how short"), 1),
        ("missing footer", good, other.replace(FOOTER, ""), 1),
        ("banned text", good, other.replace(notes, notes + "See PLAN.md.\n\n"), 1),
        ("missing languages", good, other.replace(LANGUAGES, ""), 1),
        ("missing release notes", good, other.replace(notes, ""), 1),
        ("left out", good, cut + "Not in this language: roof_area\n\n" + FOOTER + "\n", 0),
        ("not left out", good, cut + FOOTER + "\n", 1),
        ("technical notes", good, other + "\n## Technical notes\n\nfixture\n", 0),
    ]
    failed = 0
    for label, functions_page, go_page, want in cases:
        with tempfile.TemporaryDirectory() as tmp:
            root = pathlib.Path(tmp)
            files = {"src/lib.rs": lib, "docs/pages/functions.md": functions_page}
            files["go/README.md"] = go_page
            for rel, content in files.items():
                (root / rel).parent.mkdir(parents=True, exist_ok=True)
                (root / rel).write_text(content, encoding="utf-8")
            got = len(check(root))
            if (got == 0) != (want == 0):
                print(f"self-test FAILED: {label}: {got} faults, wanted {want}")
                failed += 1
    print("self-test failed" if failed else "self-test ok")
    return 1 if failed else 0


def main(argv: list[str]) -> int:
    """Run the self-test or check the repository."""
    if "--self-test" in argv:
        return self_test()
    errors = check(pathlib.Path(__file__).resolve().parent.parent)
    for error in errors:
        print(f"check_pages: {error}")
    print("check_pages: ok" if not errors else f"check_pages: {len(errors)} fault(s)")
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
