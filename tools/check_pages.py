#!/usr/bin/env python3
"""Checks the user pages of the repository (standard library only).

Run from anywhere: python3 -I tools/check_pages.py [--self-test]

docs/pages/functions.md must have a "###" header and an "In plain words" paragraph for each
public function of the crate root. Each other page that has the line "<!-- user-page -->"
must have the Languages line, the footer and "## Release notes", no banned text outside a last
"## Technical notes" section, and the exact "In plain words" paragraph of each function that it
documents. A function may be left out only with a line "Not in this language: <names>".
"""
import pathlib
import re
import sys
import tempfile

BASE = "https://github.com/ricemath/ricemath-fluid-twophase/blob/main/"
UC = BASE + "docs/pages/under-construction.md#"
LANGUAGES = "**Languages:** " + " | ".join([
    f"[Rust]({BASE}README.md)", f"[Go]({BASE}go/README.md)", f"[Python]({BASE}python/README.md)",
    f"[JavaScript and TypeScript]({BASE}wasm/js/README.md)", f"[C]({BASE}docs/c-api.md)",
    f"[R (under construction)]({UC}r)", f"[Perl]({BASE}docs/perl.md)",
    f"[Java (under construction)]({UC}java)", f"[Ada (under construction)]({UC}ada)",
    f"[Kotlin (under construction)]({UC}kotlin)", f"[Fortran (under construction)]({UC}fortran)",
    f"[MATLAB and Octave]({BASE}docs/matlab.md)", f"[C# and .NET (under construction)]({UC}csharp)",
    f"[Excel]({BASE}docs/excel.md)", f"[PHP (under construction)]({UC}php)",
    f"[Swift (under construction)]({UC}swift)", f"[Visual Basic (under construction)]({UC}vb)"])
FOOTER = f"""---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence]({BASE}LICENSE-MIT) or the [Apache Licence 2.0]({BASE}LICENSE-APACHE), at your option.

<!-- user-page -->"""
MARK = "<!-- user-page -->"
BANNED = ["factory-progress", "dev-0", "PLAN.md", "mutants", "lint standard", "fixture",
          "route O", "route X", "not yet published", "names no overlap"]
PAGES = ["README.md", "python/README.md", "wasm/js/README.md", "go/README.md",
         "docs/*.md", "docs/pages/*.md"]
NO_RELEASE_NOTES = ("functions.md", "under-construction.md")
PLAIN = re.compile(r"\*\*In plain words:\*\*[ \t]*(.*?)(?:\n[ \t]*\n|\Z)", re.S)


def norm(name):
    return name.replace("_", "").replace("`", "").lower()


def crate_functions(root):
    text = (root / "src" / "lib.rs").read_text(encoding="utf-8")
    names = set()
    for block in re.findall(r"^pub use [\w:]+::\{(.*?)\};", text, re.S | re.M):
        names.update(n for n in re.findall(r"[A-Za-z_0-9]+", block) if re.fullmatch(r"[a-z_0-9]+", n))
    for single in re.findall(r"^pub use [\w:]+::([a-z_0-9]+);", text, re.M):
        names.add(single)
    return names


def sections(text):
    """Returns {normalised header name: plain-words paragraph or None} for each ### or #### header."""
    out = {}
    parts = re.split(r"^#{3,4}[ \t]+(.+)$", text, flags=re.M)
    for i in range(1, len(parts), 2):
        word = re.split(r"[\s(]", parts[i].strip().replace("`", ""))[0]
        m = PLAIN.search(parts[i + 1].split("\n## ")[0])
        out[norm(word)] = " ".join(m.group(1).split()) if m else None
    return out


def lookup(table, name):
    key = norm(name)
    for k in (key, key[3:] if key.startswith("new") else None):
        if k is not None and k in table:
            return k
    return None


def page_files(root):
    seen = []
    for pattern in PAGES:
        for p in sorted(root.glob(pattern)):
            if p.is_file() and p not in seen:
                seen.append(p)
    return seen


def check_functions_page(root, funcs):
    errors = []
    path = root / "docs" / "pages" / "functions.md"
    if not path.is_file():
        return ["docs/pages/functions.md: the page is missing"]
    table = sections(path.read_text(encoding="utf-8"))
    for name in sorted(funcs):
        key = lookup(table, name)
        if key is None:
            errors.append(f"docs/pages/functions.md: no ### header for function {name}")
        elif not table[key]:
            errors.append(f"docs/pages/functions.md: no In plain words paragraph for {name}")
    return errors


def check_page(root, path, funcs, reference):
    rel = path.relative_to(root).as_posix()
    text = path.read_text(encoding="utf-8")
    if MARK not in text:
        return []
    errors = []
    if LANGUAGES not in text:
        errors.append(f"{rel}: the Languages line is missing or changed")
    if FOOTER not in text:
        errors.append(f"{rel}: the footer text is missing or changed")
    if path.name not in NO_RELEASE_NOTES and "## Release notes" not in text:
        errors.append(f"{rel}: the section ## Release notes is missing")
    body = text.split("\n## Technical notes")[0]
    for word in BANNED:
        if word in body:
            errors.append(f"{rel}: banned text '{word}'")
    if path.name == "under-construction.md":
        return errors
    table = sections(text)
    left_out = set()
    for line in re.findall(r"^Not in this language:(.*)$", text, re.M):
        left_out.update(norm(n) for n in re.findall(r"[A-Za-z_0-9]+", line))
    for name in sorted(funcs):
        key = lookup(table, name)
        if key is None:
            if lookup({n: 1 for n in left_out}, name) is None:
                errors.append(f"{rel}: function {name} is not documented and not in a Not in this language line")
        elif table[key] != reference.get(norm(name)):
            errors.append(f"{rel}: the In plain words paragraph of {name} differs from functions.md")
    return errors


def check(root):
    funcs = crate_functions(root)
    errors = check_functions_page(root, funcs)
    ref_path = root / "docs" / "pages" / "functions.md"
    reference = sections(ref_path.read_text(encoding="utf-8")) if ref_path.is_file() else {}
    for path in page_files(root):
        errors.extend(check_page(root, path, funcs, reference))
    return errors


def self_test():
    funcs = {"rafter_length": "Tells you how long to cut a rafter.", "roof_area": "Tells you the roof area."}
    lib = "pub use roof::{rafter_length, roof_area, Roof, ROOF_K};\n"
    fn_text = "\n".join(
        [LANGUAGES, ""] + [f"### `{n}`\n\n**In plain words:** {p}\n\n**Inputs:** none\n" for n, p in funcs.items()]
        + [FOOTER, MARK, ""])
    good = fn_text.replace("**Inputs:** none", "**Inputs:** none")
    other = "\n".join([LANGUAGES, "", "## Release notes", "", "### rafterLength", "",
                       f"**In plain words:** {funcs['rafter_length']}", "", "### RoofArea", "",
                       f"**In plain words:** {funcs['roof_area']}", "", FOOTER, MARK, ""])
    cases = [
        ("good", {}, 0),
        ("missing function", {"fn": good.replace("### `roof_area`", "### `other`")}, 1),
        ("changed words", {"other": other.replace("how long to cut", "how short to cut")}, 1),
        ("missing footer", {"other": other.replace(FOOTER, "")}, 1),
        ("banned text", {"other": other.replace("## Release notes", "## Release notes\n\nSee PLAN.md.")}, 1),
        ("missing languages", {"other": other.replace(LANGUAGES, "")}, 1),
        ("missing release notes", {"other": other.replace("## Release notes", "")}, 1),
        ("left out", {"other": other.split("### RoofArea")[0] + "Not in this language: roof_area\n\n" + FOOTER + MARK},
         0),
        ("not left out", {"other": other.split("### RoofArea")[0] + FOOTER + MARK}, 1),
        ("technical notes", {"other": other.replace(FOOTER + "\n" + MARK, FOOTER + "\n" + MARK
                                                    + "\n\n## Technical notes\n\nfixture")}, 0),
    ]
    ok = True
    for label, over, want in cases:
        with tempfile.TemporaryDirectory() as tmp:
            root = pathlib.Path(tmp)
            for rel, content in (("src/lib.rs", lib), ("docs/pages/functions.md", over.get("fn", good)),
                                 ("go/README.md", over.get("other", other))):
                (root / rel).parent.mkdir(parents=True, exist_ok=True)
                (root / rel).write_text(content, encoding="utf-8")
            got = len(check(root))
            if (got == 0) != (want == 0):
                print(f"self-test FAILED: {label}: {got} errors, wanted {want}")
                ok = False
    print("self-test ok" if ok else "self-test failed")
    return 0 if ok else 1


def main(argv):
    if "--self-test" in argv:
        return self_test()
    root = pathlib.Path(__file__).resolve().parent.parent
    errors = check(root)
    for e in errors:
        print(f"check_pages: {e}")
    print("check_pages: ok" if not errors else f"check_pages: {len(errors)} fault(s)")
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
