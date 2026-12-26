"""Check that the Ada pages say which packages need the C library.

Standard library only. It reads the C imports (`Import` with `External_Name => "rm_..."`) in
ada/src/. When there is one, each Ada page must name the package that imports it and the C
library, and must give the link line. When there is none, the pages may say that no C library
is needed. A page that says a library is needed when a call needs it is an error.

Usage: python3 -I tools/check_ada_c_library.py [--self-test]
"""

import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
SRC = ROOT / "ada" / "src"
PAGES = ["docs/ada.md", "ada/README.md", "README.md", "docs/pages/functions.md"]
LIB = "ricemath-fluid-twophase-capi"
LINK = "-largs -L target/release -lricemath_fluid_twophase_capi"
IMPORT_RE = re.compile(r'External_Name\s*(?::=|=>)\s*"(rm_[A-Za-z0-9_]+)"')
FALSE_RE = re.compile(
    r"(needs?|requires?)\s+no\s+(other\s+)?(C\s+)?librar(y|ies)", re.IGNORECASE
)


def package_of(stem: str) -> str:
    """Return the package name of a file stem, e.g. ricemath_fluid_twophase-measured."""
    _, _, child = stem.partition("-")
    parts = child.split("_")
    name = "_".join(p.capitalize() for p in parts)
    return "Ricemath_Fluid_Twophase." + name if child else "Ricemath_Fluid_Twophase"


def c_importers(files: dict[str, str]) -> dict[str, int]:
    """Map each package name to its number of C imports."""
    found: dict[str, int] = {}
    for name, text in files.items():
        n = len(set(IMPORT_RE.findall(text)))
        if n:
            found[package_of(pathlib.Path(name).stem)] = n
    return found


def check(files: dict[str, str], pages: dict[str, str]) -> list[str]:
    """Return the list of errors for the source texts and page texts."""
    errors: list[str] = []
    importers = c_importers(files)
    for page, text in pages.items():
        if importers:
            errors.extend(
                f"{page}: says no library is needed: {m.group(0)!r}"
                for m in FALSE_RE.finditer(text)
            )
            errors.extend(
                f"{page}: does not name the package {pkg}"
                for pkg in importers
                if pkg not in text
            )
            if LIB not in text:
                errors.append(f"{page}: does not name the C library {LIB}")
            if LINK not in text:
                errors.append(f"{page}: has no link line with {LINK!r}")
    return errors


def read_real() -> tuple[dict[str, str], dict[str, str]]:
    """Read the Ada sources and the pages of the repository."""
    files = {
        str(p.relative_to(ROOT)): p.read_text(encoding="utf-8")
        for p in sorted(SRC.glob("*.ad[sb]"))
    }
    pages = {p: (ROOT / p).read_text(encoding="utf-8") for p in PAGES}
    return files, pages


def self_test() -> None:
    """Check the rule on a good page, a false page and a library-free source."""
    good_files = {
        "ricemath_fluid_twophase-measured.adb":
            'function F with Import, External_Name => "rm_fluidtwophase_x";',
    }
    good_page = (
        f"Package Ricemath_Fluid_Twophase.Measured needs {LIB}.\n"
        "Link: gprbuild -largs -L target/release -lricemath_fluid_twophase_capi -lm\n"
    )
    false_page = (
        "The Ada library needs no other library. "
        "Plain and measured calls need no C library."
    )
    assert check(good_files, {"p": good_page}) == [], "good page must pass"
    assert check(good_files, {"p": false_page}), "false page must fail"
    assert check({"ricemath_fluid_twophase-basic.adb": "x"}, {"p": false_page}) == [], (
        "no C import: the page may say that no C library is needed"
    )
    print("self-test: ok")


def main() -> int:
    """Run the self-test when asked, then check the repository pages."""
    if "--self-test" in sys.argv:
        self_test()
    files, pages = read_real()
    errors = check(files, pages)
    for e in errors:
        print(e)
    if errors:
        return 1
    names = {n for t in files.values() for n in IMPORT_RE.findall(t)}
    print(f"ada C library check: ok ({len(names)} C imports)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
