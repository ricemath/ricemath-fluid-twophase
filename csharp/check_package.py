"""Checks the NuGet package: metadata fields, the Cargo.toml version and the native file of this platform."""
import sys
import zipfile
import xml.etree.ElementTree as ET

path, version, rid = sys.argv[1:4]
with zipfile.ZipFile(path) as z:
    names = z.namelist()
    spec = next(n for n in names if n.endswith(".nuspec"))
    meta = ET.fromstring(z.read(spec))
ns = {"n": meta.tag.split("}")[0].strip("{")}
def field(name):
    node = meta.find(f"n:metadata/n:{name}", ns)
    return None if node is None else (node.text or "")
assert field("id") == "RiceMath.FluidTwophase", field("id")
assert field("version") == version, (field("version"), version)
assert field("license") == "MIT OR Apache-2.0", field("license")
assert field("readme") == "README.md", field("readme")
assert field("projectUrl").rstrip("/") == "https://ricemath.com", field("projectUrl")
repo = meta.find("n:metadata/n:repository", ns)
assert repo is not None and repo.get("url"), "repository url is missing"
assert not meta.findall("n:metadata/n:dependencies/n:group/n:dependency", ns), "the package has a dependency"
assert "README.md" in names
assert any(n.startswith(f"runtimes/{rid}/native/") for n in names), names
assert any(n.endswith(".xml") and n.startswith("lib/") for n in names), "the XML documentation is missing"
print(f"package ok: {path}")
