"""Copy the release specs into marked rustdoc sections; no outside source is read.

Run with --write to refresh or --check to detect stale sections. The surrounding
function prose remains hand written. Shared formulas describe the whole spec;
its function list identifies which relations the section covers.
"""

import argparse
import pathlib
import re
import textwrap

ROOT = pathlib.Path(__file__).resolve().parents[2]
START = "/// <!-- sverif-spec:start -->\n"
END = "/// <!-- sverif-spec:end -->\n"


def contracts() -> dict[str, str]:
    """Return one rustdoc section per release function, from its YAML scalar fields."""
    result = {}
    for path in sorted((ROOT / "spec").glob("*.yaml")):
        lines = path.read_text().splitlines()
        if any(
            line in lines
            for line in (
                "status: planned",
                "module: boiling_condensation",
                "module: critical_fittings",
            )
        ):
            continue
        fields = {}
        sources = []
        in_citations = False
        for line in lines:
            if line.startswith(("functions:", "formula:", "range_note:")):
                key, value = line.split(":", 1)
                fields[key] = value.strip().strip('"')
            if line == "citations:":
                in_citations = True
            elif line and not line.startswith(" "):
                in_citations = False
            elif in_citations and line.strip():
                sources.append(line.strip())
        content = [
            "# Specification",
            "",
            "```text",
            f"From `spec/{path.name}`; shared relations for "
            + fields["functions"]
            + ".",
            "",
            "Formula: " + fields["formula"],
            "",
            "Domain: " + fields["range_note"],
            "",
            "Spec citations (not read; no new source claim):",
            *sources,
            "```",
        ]
        section = (
            START
            + "".join(
                "///" + (" " + part if part else "") + "\n"
                for line in content
                for part in (textwrap.wrap(line, 96) or [""])
            )
            + END
        )
        for name in fields["functions"].strip("[]").split(","):
            result[name.strip()] = section
    return result


def main() -> int:
    """Refresh only the marked sections, or check them without writing."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--write", action="store_true")
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args()
    sections = contracts()
    found = set()
    stale = []
    for path in sorted((ROOT / "src").glob("*.rs")):
        original = path.read_text()
        clean = re.sub(
            re.escape(START) + r".*?" + re.escape(END), "", original, flags=re.DOTALL
        )

        def insert(match: re.Match[str]) -> str:
            doc, name = match[1], match[2]
            if name not in sections:
                return match[0]
            found.add(name)
            if "/// # References" in doc:
                doc = doc.replace(
                    "/// # References", sections[name] + "/// # References", 1
                )
            else:
                doc += sections[name]
            return doc + "pub fn " + name + "<"

        updated = re.sub(
            r"((?:^///.*\n)+)pub fn (\w+)<", insert, clean, flags=re.MULTILINE
        )
        if original != updated:
            stale.append(path.name)
            if args.write:
                path.write_text(updated)
    if found != sections.keys():
        message = f"functions without source docs: {sections.keys() - found}"
        raise ValueError(message)
    print(
        f"spec docs: {len(found)} functions; {len(stale)} files "
        + ("updated" if args.write else "stale")
    )
    return int(bool(stale) and not args.write)


if __name__ == "__main__":
    raise SystemExit(main())
