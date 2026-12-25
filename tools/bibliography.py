"""The bibliography register: where each public function gets its method.

Standard library only. Run from any folder:
    python3 -I tools/bibliography.py --check   (fails with the name and what to write)
    python3 -I tools/bibliography.py --write   (writes the generated files)

Input files (docs/bibliography/README.md has the form):
    docs/bibliography/works.toml      one table for each work
    docs/bibliography/functions.toml  one table for each public function
    docs/methods/<module>.md          one section for each function that is not same-as
    docs/missing-citations.txt        name<TAB>reason, one line for each incomplete function
    docs/bibliography/first-gaps.txt  the names at the start; it only gets shorter
Generated files: docs/bibliography/works.bib, docs/pages/bibliography.md, the "# References"
part of each rustdoc, a "Sources" line in docs/pages/functions.md and one README line.
"""

from __future__ import annotations

import pathlib
import re
import sys
import tomllib

KINDS = {"published", "textbook", "derived", "definition", "algorithm", "constants", "same-as"}
WORK_KINDS = {"paper", "book", "standard", "report", "dataset", "web", "code"}
ROLES = {"formula", "algorithm", "constants", "range", "see-also"}
READS = {"direct", "via", "none"}
RANK = {"none": 0, "via": 1, "direct": 2}
SAME_SUFFIXES = ("_u", "_propagate", "_batch", "_into")
BEGIN = "<!-- bibliography:begin -->"
END = "<!-- bibliography:end -->"


def root_dir() -> pathlib.Path:
    """Root dir."""
    return pathlib.Path(__file__).resolve().parent.parent


def enumerate_functions(root: pathlib.Path) -> dict[str, tuple[str, int]]:
    """Return {name: (relative file, line)} of each public function of src/ (not src/simd/)."""
    found: dict[str, tuple[str, int]] = {}
    for path in sorted((root / "src").rglob("*.rs")):
        rel = path.relative_to(root).as_posix()
        if rel.startswith("src/simd/") or rel == "src/lib.rs":
            continue
        owner = None
        for number, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
            if line.startswith("#[cfg(test)]"):
                break
            head = re.match(r"impl(?:<[^>]*>)?\s+(?:[\w:]+\s+for\s+)?([\w:]+)", line)
            if head:
                is_trait = re.match(r"impl(?:<[^>]*>)?\s+[\w:]+\s+for\s", line) is not None
                owner = None if is_trait else head.group(1).split("::")[-1]
            elif line.startswith("}"):
                owner = None
            match = re.match(r"(\s*)pub fn (\w+)", line)
            if not match:
                continue
            if match.group(1) == "":
                found[match.group(2)] = (rel, number)
            elif owner:
                found[f"{owner}::{match.group(2)}"] = (rel, number)
    return found


def accessor_types(root: pathlib.Path, funcs: dict[str, tuple[str, int]]) -> set[str]:
    """Return the names of the methods that take only `self` (the plain accessors)."""
    names = set()
    for name, (rel, number) in funcs.items():
        if "::" in name:
            line = (root / rel).read_text(encoding="utf-8").splitlines()[number - 1]
            if re.search(r"fn \w+\(&?self\)", line):
                names.add(name)
    return names


class Register:
    """Register."""

    def __init__(self, root: pathlib.Path) -> None:
        """Init."""
        self.root = root
        bib = root / "docs" / "bibliography"
        self.works = tomllib.loads((bib / "works.toml").read_text(encoding="utf-8"))
        self.entries = tomllib.loads((bib / "functions.toml").read_text(encoding="utf-8"))
        self.gaps = self._pairs(root / "docs" / "missing-citations.txt")
        self.first = [n for n, _ in self._pairs(bib / "first-gaps.txt")]
        self.funcs = enumerate_functions(root)
        self.accessors = accessor_types(root, self.funcs)

    @staticmethod
    def _pairs(path: pathlib.Path) -> dict | list:
        """Pairs."""
        rows = []
        if path.is_file():
            for line in path.read_text(encoding="utf-8").splitlines():
                if line.strip() and not line.startswith("#"):
                    name, _, reason = line.partition("\t")
                    rows.append((name.strip(), reason.strip()))
        return dict(rows) if path.name == "missing-citations.txt" else rows

    def entry(self, name: str) -> dict | None:
        """Entry."""
        if name in self.entries:
            return self.entries[name]
        if "::" in name and name in self.accessors:
            return self.entries.get(name.split("::", maxsplit=1)[0] + "::*")
        return None

    def complete(self, name: str, seen: tuple = ()) -> bool:
        """Complete."""
        e = self.entry(name)
        if e is None or name in seen:
            return False
        kind = e.get("kind")
        if kind == "same-as":
            return self.complete(e.get("of", ""), (*seen, name))
        if kind in ("definition", "derived"):
            return self.section_has(e, "Definition:" if kind == "definition" else "Derivation:")
        return any(
            r.get("read") in ("direct", "via") and r.get("locator") not in (None, "", "missing")
            for r in e.get("refs", [])
        )

    def section_text(self, entry: dict) -> str | None:
        """Section text."""
        target = entry.get("method", "")
        path, _, anchor = target.partition("#")
        file = self.root / path
        if not path or not file.is_file():
            return None
        lines = file.read_text(encoding="utf-8").splitlines()
        for i, line in enumerate(lines):
            if line.startswith("#") and slug(line) == anchor:
                body = []
                for later in lines[i + 1 :]:
                    if later.startswith("#"):
                        break
                    body.append(later)
                return "\n".join(body)
        return None

    def section_has(self, entry: dict, label: str) -> bool:
        """Section has."""
        text = self.section_text(entry)
        return text is not None and label in text


def slug(heading: str) -> str:
    """Slug."""
    text = heading.lstrip("#").strip().lower().replace(" ", "-")
    return re.sub(r"[^a-z0-9_-]", "", text)


def short_cite(work: dict) -> str:
    """Short cite."""
    first = work["authors"][0].split(",")[0]
    more = " and others" if len(work["authors"]) > 2 else ""
    return f"{first}{more} ({work['year']})"


def read_words(read: str, via: str | None, works: dict) -> str:
    """Read words."""
    if read == "direct":
        return "read by the author of the spec"
    if read == "via":
        return (
            f"taken from {short_cite(works[via])}, which was read"
            if via in works
            else "taken from another work"
        )
    return "not read by anyone here"


def _check_works(reg: Register) -> list[str]:
    """Check the tables of works.toml."""
    errors = []
    for key, w in reg.works.items():
        errors.extend(
            f"works.toml [{key}]: missing key {need}"
            for need in ("kind", "authors", "title", "year", "checked")
            if need not in w
        )
        if w.get("kind") not in WORK_KINDS:
            errors.append(f"works.toml [{key}]: kind must be one of {sorted(WORK_KINDS)}")
    return errors


def _check_ref(reg: Register, name: str, ref: dict) -> list[str]:
    """Check one ref of one entry."""
    errors = []
    if ref.get("work") not in reg.works:
        errors.append(f"{name}: ref names no work in works.toml: {ref.get('work')!r}")
    if ref.get("read") not in READS:
        errors.append(f"{name}: ref read must be direct, via or none")
    if ref.get("role") not in ROLES:
        errors.append(f"{name}: ref role must be one of {sorted(ROLES)}")
    if ref.get("read") == "via" and ref.get("via") not in reg.works:
        errors.append(f"{name}: read via needs via = the key of the work that was read")
    if ref.get("read") in ("direct", "via") and ref.get("locator") in (None, "", "missing"):
        errors.append(f"{name}: a direct or via ref needs a locator that was read")
    return errors


def _check_entry(reg: Register, name: str, e: dict) -> list[str]:
    """Check one entry of functions.toml."""
    errors = []
    covers = name.endswith("::*") and any(f.startswith(name[:-1]) for f in reg.funcs)
    if name not in reg.funcs and not covers:
        errors.append(f"{name}: no such public function in src/; remove the entry")
    kind = e.get("kind")
    if kind not in KINDS:
        return [*errors, f"{name}: kind must be one of {sorted(KINDS)}"]
    if kind == "same-as":
        if e.get("of") not in reg.entries:
            errors.append(f"{name}: same-as needs of = the plain function with an entry")
        if e.get("refs"):
            errors.append(f"{name}: a same-as entry has no refs")
        return errors
    label = "Definition" if kind == "definition" else "Derivation"
    if reg.section_text(e) is None:
        where = e.get("method") or "docs/methods/<module>.md#<heading>"
        errors.append(f"{name}: method section missing; write the heading of {where}")
    elif kind in ("definition", "derived") and not reg.section_has(e, label + ":"):
        errors.append(f"{name}: a {kind} function needs a '{label}:' paragraph in its section")
    for ref in e.get("refs", []):
        errors.extend(_check_ref(reg, name, ref))
    return errors


def _check_lists(reg: Register) -> list[str]:
    """Check the gap list and the first gap list against the entries."""
    errors = []
    for name in reg.funcs:
        if reg.entry(name) is None and name not in reg.gaps:
            errors.append(
                f'{name}: no entry; add ["{name}"] to functions.toml '
                "or list it in docs/missing-citations.txt"
            )
        elif reg.entry(name) is not None and not reg.complete(name) and name not in reg.gaps:
            errors.append(f"{name}: incomplete; add it to docs/missing-citations.txt with a reason")
    for name in reg.gaps:
        if name not in reg.funcs:
            errors.append(f"{name}: gap name does not exist in src/; remove the line")
        elif reg.complete(name):
            errors.append(f"{name}: the function is complete; remove it from missing-citations.txt")
        if name not in reg.first:
            errors.append(
                f"{name}: not in docs/bibliography/first-gaps.txt; "
                "the gap list may only get shorter"
            )
    errors.extend(
        f"{name}: first-gaps name does not exist in src/"
        for name in reg.first
        if name not in reg.funcs
    )
    return errors


def check(reg: Register) -> list[str]:
    """Return the faults of the register, each with the name and what to write."""
    errors = _check_works(reg)
    for name, e in reg.entries.items():
        errors.extend(_check_entry(reg, name, e))
    errors.extend(_check_lists(reg))
    errors.extend(check_specs(reg))
    if errors:
        return errors
    for rel, text in render(reg).items():
        path = reg.root / rel
        if not path.is_file() or path.read_text(encoding="utf-8") != text:
            errors.append(
                f"{rel}: differs from the output of --write; "
                "run python3 -I tools/bibliography.py --write"
            )
    return errors


def check_specs(reg: Register) -> list[str]:
    """Check specs."""
    errors = []
    best: dict[str, int] = {}
    for e in reg.entries.values():
        for r in e.get("refs", []):
            best[r.get("work")] = max(best.get(r.get("work"), 0), RANK.get(r.get("read"), 0))
    for path in sorted((reg.root / "spec").glob("*.yaml")):
        text = path.read_text(encoding="utf-8")
        for block in re.split(r"\n  - source:", text)[1:]:
            work = re.search(r"^\s+work: (\S+)", block, re.MULTILINE)
            read = re.search(r"^\s+read: (\w+)", block, re.MULTILINE)
            if not work:
                continue
            key = work.group(1)
            if key not in reg.works:
                errors.append(f"{path.name}: citation work {key} is not in works.toml")
            elif read and RANK.get(read.group(1), 0) > best.get(key, 0):
                errors.append(
                    f"{path.name}: citation of {key} says read: {read.group(1)}, "
                    "more than the register"
                )
    return errors


def sources_text(reg: Register, name: str, e: dict, rel_prefix: str) -> str:
    """Return the Sources line of a function."""
    kind = e["kind"]
    if kind == "same-as":
        return f"same method as `{e['of']}`."
    method = e["method"].replace("docs/methods/", rel_prefix + "methods/")
    if kind == "definition":
        return f"a definition, written in [the method section]({method})."
    if kind == "derived":
        return (
            f"derived in this repository from stated equations; see [the method section]({method})."
        )
    parts = []
    for r in e.get("refs", []):
        w = reg.works[r["work"]]
        parts.append(
            f"{short_cite(w)}, locator {r['locator']}, "
            f"{read_words(r['read'], r.get('via'), reg.works)}"
        )
    state = "closed" if reg.complete(name) else "still open"
    text = "; ".join(parts) or "no source named"
    return f"{text} (the source is {state}); see [the method section]({method})."


def references_block(reg: Register, name: str, e: dict) -> list[str]:
    """Return the rustdoc References lines of a function."""
    kind = e["kind"]
    out = ["///", "/// # References", "///"]
    if kind == "same-as":
        out.append(f"/// - Same method as `{e['of']}`; see its References.")
        return out
    out.append(f"/// - Kind: {kind}. Method: `{e['method']}`.")
    for r in e.get("refs", []):
        w = reg.works[r["work"]]
        doi = f", doi:{w['doi']}" if w.get("doi") else ""
        out.append(
            f"/// - {r['role']}: {short_cite(w)}, {w['title']}{doi}; locator {r['locator']}; "
            f"{read_words(r['read'], r.get('via'), reg.works)}."
        )
    if not reg.complete(name):
        out.append(
            "/// - Status: open gap; the source is not closed yet (docs/missing-citations.txt)."
        )
    return [_ticks(line) for line in out]


def _ticks(line: str) -> str:
    """Put a name with a capital inside a word (McAdams) in backticks, as clippy asks."""
    parts = line.split("`")
    for i in range(0, len(parts), 2):
        parts[i] = re.sub(r"\b([A-Z][a-z]+[A-Z]\w*)\b", r"`\1`", parts[i])
    return "`".join(parts)


def patch_rust(reg: Register, rel: str, names: list[str]) -> str:
    """Patch rust."""
    path = reg.root / rel
    lines = path.read_text(encoding="utf-8").splitlines()
    for name in sorted(names, key=lambda n: -reg.funcs[n][1]):
        e = reg.entry(name)
        i = reg.funcs[name][1] - 1
        j = i - 1
        while j >= 0 and not lines[j].lstrip().startswith("///"):
            if i - j > 8 or lines[j].strip() in ("", "}") or lines[j].rstrip().endswith((";", "{")):
                break
            j -= 1
        if j < 0 or not lines[j].lstrip().startswith("///"):
            continue
        end = j
        start = j
        while start > 0 and lines[start - 1].lstrip().startswith("///"):
            start -= 1
        indent = lines[end][: len(lines[end]) - len(lines[end].lstrip())]
        for k in range(start, end + 1):
            if lines[k].strip() == "/// # References":
                start_cut = k - 1 if k > start and lines[k - 1].strip() == "///" else k
                end = start_cut - 1
                del lines[start_cut : j + 1]
                break
        block = [indent + b for b in references_block(reg, name, e)]
        lines[end + 1 : end + 1] = block
    return "\n".join(lines) + "\n"


def patch_functions_page(reg: Register, text: str) -> str:
    """Patch functions page."""
    lines = text.splitlines()
    out: list[str] = []
    block: list[str] = []
    header = None

    def flush() -> None:
        """Flush."""
        nonlocal block
        if header is not None:
            name = header
            e = reg.entry(name)
            if e is None:
                out.extend(block)
            else:
                body = [ln for ln in block if not ln.startswith("**Sources:**")]
                while len(body) > 1 and body[-1].strip() == "":
                    body.pop()
                while len(body) > 1 and body[-1].strip() == "" and body[-2].strip() == "":
                    body.pop()
                while body and body[-1].strip() == "":
                    body.pop()
                line = "**Sources:** " + sources_text(reg, name, e, "../")
                out.extend([*body, "", line, ""])
        else:
            out.extend(block)
        block = []

    for line in lines:
        if line.startswith(("## ", "### ")):
            flush()
            m = re.match(r"### `([^`]+)`", line)
            header = m.group(1) if m else None
            block = [line]
        else:
            block.append(line)
    flush()
    return "\n".join(out).rstrip("\n") + "\n"


def bib_text(reg: Register) -> str:
    """Bib text."""
    kinds = {"paper": "article", "book": "book", "report": "techreport"}
    out = ["% Generated by tools/bibliography.py --write from works.toml. Do not edit.\n"]
    for key, w in reg.works.items():
        out.append(f"@{kinds.get(w['kind'], 'misc')}{{{key},")
        out.append(f"  author = {{{' and '.join(w['authors'])}}},")
        out.append(f"  title = {{{w['title']}}},")
        out.append(f"  year = {{{w['year']}}},")
        for field, bib in (
            ("container", "journal"),
            ("volume", "volume"),
            ("issue", "number"),
            ("pages", "pages"),
            ("publisher", "publisher"),
            ("edition", "edition"),
            ("doi", "doi"),
            ("url", "url"),
        ):
            if field in w:
                out.append(f"  {bib} = {{{w[field]}}},")
        out.append(f"  note = {{publication data checked: {w['checked']}}}")
        out.append("}\n")
    return "\n".join(out)


def counts(reg: Register) -> tuple[int, int, int]:
    """Return the counts of all, complete and open functions."""
    total = len(reg.funcs)
    done = sum(1 for n in reg.funcs if reg.complete(n))
    return total, done, total - done


def page_text(reg: Register) -> str:
    """Page text."""
    total, done, open_ = counts(reg)
    out = [
        "# Bibliography",
        "",
        "Each work below is a source of a method of this library.",
        "The read state tells whether anyone read the work here.",
        "A work that nobody read does not close the source of a function.",
        "",
        f"Public functions: {total}. Complete: {done}. Open gaps: {open_}.",
        "",
    ]
    for key, w in reg.works.items():
        users = []
        best = "none"
        for name, e in reg.entries.items():
            for r in e.get("refs", []):
                if r.get("work") == key:
                    users.append(f"`{name}` ({r['role']}, locator {r['locator']})")
                    if RANK[r["read"]] > RANK[best]:
                        best = r["read"]
        out.append(f"## {key}")
        out.append("")
        out.append(f"- Work: {', '.join(w['authors'])} ({w['year']}). {w['title']}.")
        place = ", ".join(
            str(w[k]) for k in ("container", "volume", "issue", "pages", "publisher") if k in w
        )
        if place:
            out.append(f"- Published in: {place}.")
        if w.get("doi"):
            out.append(f"- DOI: {w['doi']}")
        out.append(f"- Publication data checked: {w['checked']}.")
        state = "taken from another work" if best == "via" else read_words(best, None, reg.works)
        out.append(f"- Read state: {state}.")
        out.append(f"- Functions: {'; '.join(users) if users else 'none yet'}.")
        out.append("")
    return "\n".join(out)


def readme_line(reg: Register) -> str:
    """Readme line."""
    total, done, open_ = counts(reg)
    return (
        f"{BEGIN}\nBibliography: {done} of {total} public functions show a closed source or a full "
        f"derivation. {open_} are open gaps. See [the bibliography]"
        f"(https://github.com/ricemath/ricemath-fluid-twophase/blob/main/docs/pages/bibliography.md).\n{END}\n"
    )


def render(reg: Register) -> dict[str, str]:
    """Render."""
    out = {
        "docs/bibliography/works.bib": bib_text(reg),
        "docs/pages/bibliography.md": page_text(reg),
    }
    by_file: dict[str, list[str]] = {}
    for name, (rel, _) in reg.funcs.items():
        if reg.entry(name) is not None:
            by_file.setdefault(rel, []).append(name)
    for rel, names in by_file.items():
        out[rel] = patch_rust(reg, rel, names)
    page = reg.root / "docs" / "pages" / "functions.md"
    if page.is_file():
        out["docs/pages/functions.md"] = patch_functions_page(reg, page.read_text(encoding="utf-8"))
    readme = (reg.root / "README.md").read_text(encoding="utf-8")
    line = readme_line(reg)
    if BEGIN in readme:
        readme = re.sub(
            re.escape(BEGIN) + r".*?" + re.escape(END) + "\n",
            lambda _m: line,
            readme,
            flags=re.DOTALL,
        )
    else:
        marker = "\n## Release notes"
        readme = readme.replace(marker, "\n" + line + marker, 1)
    out["README.md"] = readme
    return out


def main(argv: list[str]) -> int:
    """Run the command of the arguments."""
    root = root_dir()
    if "--root" in argv:
        root = pathlib.Path(argv[argv.index("--root") + 1]).resolve()
    reg = Register(root)
    if "--write" in argv:
        for rel, text in render(reg).items():
            (root / rel).write_text(text, encoding="utf-8")
        print("bibliography: written")
        return 0
    if "--check" in argv:
        errors = check(reg)
        for message in errors:
            print(f"bibliography: {message}", file=sys.stderr)
        if errors:
            return 1
        total, done, open_ = counts(reg)
        print(f"bibliography: ok ({total} public functions, {done} complete, {open_} open)")
        return 0
    print(__doc__)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
