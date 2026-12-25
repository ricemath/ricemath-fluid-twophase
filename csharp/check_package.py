"""Check the NuGet package.

It checks the metadata fields, the Cargo.toml version and the native file of this platform.
"""

import re
import sys
import zipfile

path, version, rid = sys.argv[1:4]
with zipfile.ZipFile(path) as z:
    names = z.namelist()
    spec = next(n for n in names if n.endswith(".nuspec"))
    text = z.read(spec).decode("utf-8")
METADATA = re.search(r"<metadata\b.*?</metadata>", text, re.DOTALL)
BODY = METADATA.group(0) if METADATA else ""


def field(name: str) -> str | None:
    """Return the text of a direct metadata element, or None when it is absent."""
    found = re.search(rf"<{name}(?:\s[^>]*)?>(.*?)</{name}>", BODY, re.DOTALL)
    return None if found is None else found.group(1).strip()


assert field("id") == "RiceMath.FluidTwophase", field("id")
assert field("version") == version, (field("version"), version)
assert field("license") == "MIT OR Apache-2.0", field("license")
assert field("readme") == "README.md", field("readme")
project_url = field("projectUrl") or ""
assert project_url.rstrip("/") == "https://ricemath.com", project_url
repo = re.search(r"<repository\b[^>]*\burl=\"([^\"]+)\"", BODY)
assert repo is not None, "repository url is missing"
assert "<dependency " not in BODY, "the package has a dependency"
assert "README.md" in names
assert any(n.startswith(f"runtimes/{rid}/native/") for n in names), names
assert any(n.endswith(".xml") and n.startswith("lib/") for n in names), (
    "the XML documentation is missing"
)
print(f"package ok: {path}")
