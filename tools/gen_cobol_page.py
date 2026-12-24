"""Write the function list of cobol/README.md (standard library only).

Run: python3 -I tools/gen_cobol_page.py
The text before the line "## Functions" stays. The list after it is built from
docs/pages/functions.md and the C header.
"""

import importlib.util
import pathlib
import re

ROOT = pathlib.Path(__file__).resolve().parent.parent
KEEP = ("Inputs", "Result", "It fails when")
BATCH = ["homogeneous_void_fraction_batch", "homogeneous_density_batch",
         "mcadams_viscosity_batch", "slip_void_fraction_batch", "batch_kernel"]


def load_checker():
    spec = importlib.util.spec_from_file_location("cp", ROOT / "tools" / "check_pages.py")
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


def main() -> None:
    cp = load_checker()
    funcs = cp._crate_functions(ROOT)
    header = (ROOT / "capi/include/ricemath_fluidtwophase.h").read_text(encoding="utf-8")
    protos = {m.group(1): m.group(0) for m in re.finditer(
        r"^int32_t rm_fluidtwophase_([a-z_0-9]+)\(.*\);$", header, re.MULTILINE)}
    text = (ROOT / "docs/pages/functions.md").read_text(encoding="utf-8")
    parts = re.split(r"^### +`([^`]+)`\n", text, flags=re.MULTILINE)
    out = ["## Functions", "",
           "Each entry gives the C name to call, the inputs, the result and the errors. "
           "The C declaration shows the order of the arguments and their types. "
           "Add the `_f32` suffix to the name for `COMP-1` numbers.", ""]
    seen = set()
    for i in range(1, len(parts), 2):
        name, body = parts[i], parts[i + 1].split("\n## ")[0].split("\n### ")[0]
        if name not in funcs or name in BATCH or name in seen:
            continue
        seen.add(name)
        proto = protos.get(name) or protos.get(name + "_f64")
        if proto is None:
            continue
        out += [f"### `{name}`", ""]
        fields = re.split(r"^\*\*([^*]+?):\*\*", "\n" + body, flags=re.MULTILINE)
        plain = {fields[j].strip(): fields[j + 1].rstrip() for j in range(1, len(fields) - 1, 2)}
        out.append("**In plain words:**" + plain["In plain words"])
        out += ["", "```c", proto, "```", ""]
        for key in KEEP:
            if key in plain:
                out += [f"**{key}:**" + plain[key], ""]
    left = [n for n in sorted(funcs) if n not in seen]
    out += ["Not in this language: " + ", ".join(BATCH), ""]
    path = ROOT / "cobol/README.md"
    page = path.read_text(encoding="utf-8")
    head = page.split("\n## Functions")[0].rstrip("\n")
    tail = "\n".join(out).rstrip("\n")
    path.write_text(head + "\n\n" + tail + "\n\n" + FOOTER_PLACEHOLDER(cp, page), encoding="utf-8")
    print("functions:", len(seen), "left out of the list:", left)


def FOOTER_PLACEHOLDER(cp, page: str) -> str:
    return "## Release notes\n\n" + page.split("## Release notes\n\n")[1].split("\n---\n")[0].rstrip("\n") + "\n\n" + cp.FOOTER + "\n"


if __name__ == "__main__":
    main()
