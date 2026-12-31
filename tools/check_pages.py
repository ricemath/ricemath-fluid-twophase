"""Check the user pages of the repository (standard library only).

Run: python3 -I tools/check_pages.py [--self-test]

docs/c-api.md and go/README.md must also name each function that
docs/pages/functions.md has a "###" header for, even when the crate root
does not export it.
docs/pages/functions.md needs a "###" header and an "In plain words"
paragraph for each public function of the crate root. Each page with the
line "<!-- user-page -->" needs the Languages line, the footer,
"## Release notes", no banned text outside a last "## Technical notes"
section, and the exact paragraph of each function that it documents.
Only a line "Not in this language: <names>" may leave a function out.
"""

import pathlib
import re
import sys
import tempfile

BASE = "https://github.com/ricemath/ricemath-fluid-twophase/blob/main/"
LINKS = [
    ("Rust", "README.md"),
    ("Go", "go/README.md"),
    ("Python", "python/README.md"),
    ("JavaScript and TypeScript", "wasm/js/README.md"),
    ("C", "docs/c-api.md"),
    ("R", "r/README.md"),
    ("Perl", "docs/perl.md"),
    ("Java", "java/README.md"),
    ("Ada", "docs/ada.md"),
    ("Kotlin", "kotlin/README.md"),
    ("Fortran", "fortran/README.md"),
    ("COBOL", "cobol/README.md"),
    ("MATLAB and Octave", "docs/matlab.md"),
    ("C# and .NET", "csharp/README.md"),
    ("Excel", "docs/excel.md"),
    ("PHP", "php/README.md"),
    ("Swift", "swift/README.md"),
    ("Visual Basic", "vb/README.md"),
]
LANGUAGES = "**Languages:** " + " | ".join(f"[{n}]({BASE}{t})" for n, t in LINKS)
MARK = "<!-- user-page -->"
FOOTER = (
    "---\n"
    "**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, "
    "who makes this library.\n\n"
    "Copyright (c) 2026 Kevin J. Rice. Licensed under the "
    f"[MIT licence]({BASE}LICENSE-MIT) or the "
    f"[Apache Licence 2.0]({BASE}LICENSE-APACHE), at your option.\n\n" + MARK
)
BANNED = ["factory-progress", "dev-0", "PLAN.md", "mutants", "lint standard", "fixture"]
BANNED += ["route O", "route X", "not yet published", "names no overlap"]
REGISTRY_ABSENCE = re.compile(
    r"\b(?:not\s+(?:yet\s+)?(?:on|in)\s+(?:NuGet|Maven Central|npm|CPAN|PyPI|crates\.io)"
    r"|not\s+(?:yet\s+)?(?:on|in)\s+(?:a\s+)?package\s+registry"
    r"|in\s+no\s+(?:package\s+)?registry)\b",
    re.IGNORECASE,
)
PAGES = ["README.md", "python/README.md", "wasm/js/README.md", "go/README.md", "r/README.md"]
PAGES += ["java/README.md", "csharp/README.md"]
PAGES += ["fortran/README.md", "cobol/README.md", "docs/*.md", "docs/pages/*.md"]
PAGES += ["docs/guide/numbers-with-an-uncertainty.md"]
PAGES += ["kotlin/README.md", "php/README.md", "swift/README.md", "vb/README.md"]
PREP = "<!-- package: in preparation -->"
PREP_PAGES = ("kotlin/README.md", "php/README.md", "swift/README.md", "vb/README.md")
STRICT = ("docs/c-api.md", "go/README.md")
NO_NOTES = ("functions.md", "under-construction.md")
NO_FUNCTIONS = ("under-construction.md", "numbers-with-an-uncertainty.md")
PLAIN = re.compile(r"\*\*In plain words:\*\*[ \t]*(.*?)(?:\n[ \t]*\n|\Z)", re.DOTALL)


def _norm(name: str) -> str:
    return name.replace("_", "").replace("`", "").lower()


def _crate_functions(root: pathlib.Path) -> set[str]:
    text = (root / "src" / "lib.rs").read_text(encoding="utf-8")
    names: set[str] = set()
    for block in re.findall(
        r"^pub use [\w:]+::\{(.*?)\};", text, re.DOTALL | re.MULTILINE
    ):
        words = re.findall(r"[A-Za-z_0-9]+", block)
        names.update(w for w in words if re.fullmatch(r"[a-z_0-9]+", w))
    names.update(re.findall(r"^pub use [\w:]+::([a-z_0-9]+);", text, re.MULTILINE))
    # Generated forms inherit the page of their plain function.
    generated = set()
    for path in (root / "src" / "generated").glob("*.rs"):
        generated.update(
            re.findall(r"^pub fn (\w+)\(", path.read_text(encoding="utf-8"), re.MULTILINE)
        )
    return names - generated


def _sections(text: str) -> dict[str, str | None]:
    out: dict[str, str | None] = {}
    parts = re.split(r"^#{3,4}[ \t]+(.+)$", text, flags=re.MULTILINE)
    for i in range(1, len(parts), 2):
        word = re.split(r"[\s(]", parts[i].strip().replace("`", ""))[0]
        match = PLAIN.search(parts[i + 1].split("\n## ")[0])
        out[_norm(word)] = " ".join(match.group(1).split()) if match else None
    return out


def _lookup(table: dict, name: str) -> str | None:
    key = _norm(name)
    for candidate in (key, key.removeprefix("new")):
        if candidate in table:
            return candidate
    return None


def _doc_functions(root: pathlib.Path) -> set[str]:
    """Return each function that docs/pages/functions.md has a header for."""
    path = root / "docs" / "pages" / "functions.md"
    if not path.is_file():
        return set()
    text = path.read_text(encoding="utf-8")
    return set(re.findall(r"^### `([a-z][a-z_0-9]*)`", text, re.MULTILINE))


def _page_files(root: pathlib.Path) -> list[pathlib.Path]:
    seen: list[pathlib.Path] = []
    for pattern in PAGES:
        seen.extend(
            p for p in sorted(root.glob(pattern)) if p.is_file() and p not in seen
        )
    return seen


def _check_functions_page(root: pathlib.Path, funcs: set[str]) -> list[str]:
    path = root / "docs" / "pages" / "functions.md"
    if not path.is_file():
        return ["docs/pages/functions.md: the page is missing"]
    table = _sections(path.read_text(encoding="utf-8"))
    errors = []
    for name in sorted(funcs):
        key = _lookup(table, name)
        if key is None:
            errors.append(f"docs/pages/functions.md: no ### header for function {name}")
        elif not table[key]:
            errors.append(
                f"docs/pages/functions.md: no In plain words paragraph for {name}"
            )
    return errors


def _check_text(rel: str, name: str, text: str) -> list[str]:
    errors = []
    if LANGUAGES not in text:
        errors.append(f"{rel}: the Languages line is missing or changed")
    if FOOTER not in text:
        errors.append(f"{rel}: the footer text is missing or changed")
    if name not in NO_NOTES and "## Release notes" not in text:
        errors.append(f"{rel}: the section ## Release notes is missing")
    body = text.split("\n## Technical notes", maxsplit=1)[0]
    errors.extend(f"{rel}: banned text '{word}'" for word in BANNED if word in body)
    if REGISTRY_ABSENCE.search(body):
        errors.append(f"{rel}: registry absence wording is not allowed")
    return errors


def _check_functions(
    rel: str, text: str, funcs: set[str], reference: dict
) -> list[str]:
    table = _sections(text)
    left_out: dict[str, int] = {}
    for line in re.findall(r"^Not in this language:(.*)$", text, re.MULTILINE):
        left_out.update(
            dict.fromkeys(_norm(n) for n in re.findall(r"[A-Za-z_0-9]+", line))
        )
    errors = []
    for name in sorted(funcs):
        key = _lookup(table, name)
        if key is None:
            if _lookup(left_out, name) is None:
                errors.append(
                    f"{rel}: function {name} is missing and not left out by a line"
                )
        elif table[key] != reference.get(_norm(name)):
            errors.append(f"{rel}: the In plain words paragraph of {name} differs")
    return errors


def check(root: pathlib.Path) -> list[str]:
    """Return the faults of all pages under root."""
    funcs = _crate_functions(root)
    errors = _check_functions_page(root, funcs)
    ref_path = root / "docs" / "pages" / "functions.md"
    reference = (
        _sections(ref_path.read_text(encoding="utf-8")) if ref_path.is_file() else {}
    )
    every = funcs | _doc_functions(root)
    for path in _page_files(root):
        text = path.read_text(encoding="utf-8")
        if MARK not in text:
            continue
        rel = path.relative_to(root).as_posix()
        errors.extend(_check_text(rel, path.name, text))
        if rel in PREP_PAGES and PREP in text:
            continue
        if path.name not in NO_FUNCTIONS:
            wanted = every if rel in STRICT else funcs
            errors.extend(_check_functions(rel, text, wanted, reference))
    return errors


def _prep_cases(lib: str, good: str, notes: str) -> int:
    """Check the rule for a page with the line "package: in preparation"."""
    head = LANGUAGES + "\n\n" + PREP + "\nThe Kotlin package is in preparation.\n\n"
    page = head + notes + "No release yet.\n\n" + FOOTER + "\n"
    failed = 0
    for label, text, want in (
        ("in preparation page", page, 0),
        ("no preparation line, no functions", page.replace(PREP + "\n", ""), 1),
    ):
        with tempfile.TemporaryDirectory() as tmp:
            root = pathlib.Path(tmp)
            files = {"src/lib.rs": lib, "docs/pages/functions.md": good}
            files["kotlin/README.md"] = text
            for rel, content in files.items():
                (root / rel).parent.mkdir(parents=True, exist_ok=True)
                (root / rel).write_text(content, encoding="utf-8")
            got = [e for e in check(root) if e.startswith("kotlin/")]
            if (not got) != (want == 0):
                print(f"self-test FAILED: {label}: {len(got)} faults, wanted {want}")
                failed += 1
    return failed


def self_test() -> int:
    """Run each fault case on a small tree and return the exit code."""
    plain = {
        "rafter_length": "Tells you how long to cut.",
        "roof_area": "Tells you the area.",
    }
    lib = "pub use roof::{rafter_length, roof_area, Roof, ROOF_K};\n"
    body = [
        f"### `{n}`\n\n**In plain words:** {p}\n\n**Inputs:** none\n"
        for n, p in plain.items()
    ]
    good = "\n".join([LANGUAGES, "", *body, FOOTER, ""])
    first = f"### rafterLength\n\n**In plain words:** {plain['rafter_length']}\n\n"
    second = f"### RoofArea\n\n**In plain words:** {plain['roof_area']}\n\n"
    notes = "## Release notes\n\n"
    other = LANGUAGES + "\n\n" + notes + first + second + FOOTER + "\n"
    cut = LANGUAGES + "\n\n" + notes + first
    extra = "### `pipe_loss`\n\n**In plain words:** Tells you the loss.\n\n"
    wide = good.replace(FOOTER, extra + FOOTER)
    kept = other.replace(FOOTER, extra + FOOTER)
    cases = [
        ("good", good, other, 0),
        ("doc-only function missing", wide, other, 1),
        ("doc-only function present", wide, kept, 0),
        (
            "doc-only function left out",
            wide,
            other.replace(FOOTER, "Not in this language: pipe_loss\n\n" + FOOTER),
            0,
        ),
        ("missing function", good.replace("### `roof_area`", "### `x`"), other, 1),
        ("changed words", good, other.replace("how long", "how short"), 1),
        ("missing footer", good, other.replace(FOOTER, MARK), 1),
        ("banned text", good, other.replace(notes, notes + "See PLAN.md.\n\n"), 1),
        ("missing languages", good, other.replace(LANGUAGES, ""), 1),
        ("missing release notes", good, other.replace(notes, ""), 1),
        (
            "left out",
            good,
            cut + "Not in this language: roof_area\n\n" + FOOTER + "\n",
            0,
        ),
        ("not left out", good, cut + FOOTER + "\n", 1),
        ("technical notes", good, other + "\n## Technical notes\n\nfixture\n", 0),
        (
            "registry absence names page",
            good,
            other.replace(
                "## Release notes",
                "## Release notes\n\nThe package is not on NuGet yet.",
            ),
            1,
        ),
        (
            "generic registry absence",
            good,
            other.replace(
                "## Release notes",
                "## Release notes\n\nThe C library is not in a package registry.",
            ),
            1,
        ),
    ]
    failed = 0
    failed += _prep_cases(lib, good, notes)
    for label, functions_page, go_page, want in cases:
        with tempfile.TemporaryDirectory() as tmp:
            root = pathlib.Path(tmp)
            files = {"src/lib.rs": lib, "docs/pages/functions.md": functions_page}
            files.update({"go/README.md": go_page})
            for rel, content in files.items():
                (root / rel).parent.mkdir(parents=True, exist_ok=True)
                (root / rel).write_text(content, encoding="utf-8")
            faults = check(root)
            got = len(faults)
            if (got == 0) != (want == 0):
                print(f"self-test FAILED: {label}: {got} faults, wanted {want}")
                failed += 1
            if label == "registry absence names page" and not any(
                fault == "go/README.md: registry absence wording is not allowed"
                for fault in faults
            ):
                print("self-test FAILED: registry absence fault does not name the page")
                failed += 1
    with tempfile.TemporaryDirectory() as tmp:
        root = pathlib.Path(tmp)
        (root / "src/generated").mkdir(parents=True)
        (root / "src/lib.rs").write_text(
            "pub use sample::{sample_ratio, handwritten_ratio};\n", encoding="utf-8"
        )
        (root / "src/generated/forms.rs").write_text(
            "pub fn sample_ratio() {}\n", encoding="utf-8"
        )
        if _crate_functions(root) != {"handwritten_ratio"}:
            print("self-test FAILED: exclude only generated declarations")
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
