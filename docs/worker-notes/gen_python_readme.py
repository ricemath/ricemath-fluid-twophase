"""Make python/README.md from the type stubs, docs/pages/functions.md and real runs (worker tool)."""
import ast
import importlib.util
import json
import os
import re
import subprocess
import sys

W = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
spec = importlib.util.spec_from_file_location("cp", W + "/tools/check_pages.py")
cp = importlib.util.module_from_spec(spec)
spec.loader.exec_module(cp)
BASE = cp.BASE
os.environ["RICEMATH_FLUID_TWOPHASE_LIB"] = W + "/target/release/libricemath_fluid_twophase_capi.so"
sys.path.insert(0, W + "/python")
import pyrmathfluidtwophase as fluid  # noqa: E402

stub = open(W + "/python/pyrmathfluidtwophase/__init__.pyi").read()
tree = ast.parse(stub)
sigs = {}
for n in tree.body:
    if isinstance(n, ast.FunctionDef) and n.name in fluid.__all__ and not n.name.endswith("_f32"):
        args = ", ".join(a.arg + ": " + ast.unparse(a.annotation) for a in n.args.args)
        sigs[n.name] = (args, [a.arg for a in n.args.args])

md = open(W + "/docs/pages/functions.md").read()
parts = re.split(r"^### `(.+?)`\n", md, flags=re.M)
secs = {}
order = []
for i in range(1, len(parts), 2):
    k = parts[i].replace("Phases::new", "Phases")
    secs[k] = parts[i + 1].split("\n## ")[0]
    order.append(k)
intro = re.search(r"## In plain words\n\n(.*?)\n\n", md, re.S).group(1)

V = {"x": "0.1", "alpha": "0.5", "slip": "2.0", "dp_liquid": "1000.0", "dp_gas": "500.0",
     "martinelli": "1.5", "c": "20.0", "gamma": "5.0", "mass_flux": "300.0",
     "dp_liquid_only": "1000.0", "dp_gas_only": "500.0", "c0": "1.2", "drift_velocity": "0.2",
     "enthalpy": "1.2e6", "h_liquid": "1.0e6", "h_gas": "2.8e6", "sigma": "0.059", "diameter": "0.05",
     "f_liquid_only": "0.02", "f_gas_only": "0.02", "g": "9.81", "density": "500.0", "darcy_f": "0.02",
     "x_in": "0.1", "x_out": "0.3", "alpha_in": "0.5", "alpha_out": "0.7", "sin_angle": "1.0"}
HEAD = "import pyrmathfluidtwophase as fluid\n\nphases = fluid.Phases(958.35, 0.5975, 2.82e-4, 1.227e-5)\n"


def run(code):
    r = subprocess.run([sys.executable, "-"], input=code, capture_output=True, text=True,
                       env={**os.environ, "PYTHONPATH": W + "/python"})
    return r.stdout, r.stderr


def example(name, params):
    a = ", ".join(("phases" if p.startswith("phases") else V[p]) for p in params)
    code = HEAD + 'print(f"{fluid.' + name + "(" + a + '):.6g}")\n'
    out, err = run(code)
    if not out:
        print("FAIL", name, err[-300:], file=sys.stderr)
        sys.exit(1)
    return code, out


def split_units(text):
    first, _, rest = text.partition(". ")
    rest = rest.strip()
    unit = "none" if "no unit" in first else "—"
    m = re.search(r",? in (.+)$", first)
    if m and "no unit" not in first:
        unit = m.group(1).rstrip(".")
        first = first[:m.start()]
    first = first.replace(", no unit", "").rstrip(".")
    return first, unit, rest.rstrip(".") or "—"


def block(sec, key):
    m = re.search(r"\*\*" + key + r":\*\*(.*?)(?=\n\*\*[A-Z]|\Z)", sec, re.S)
    return m.group(1).strip() if m else ""


def table(sec):
    rows = ["| Name | Type | Unit | Meaning | Limits |", "|---|---|---|---|---|"]
    for name, text in re.findall(r"^- `(\w+)`: (.*)$", block(sec, "Inputs"), re.M):
        meaning, unit, limits = split_units(text.strip())
        typ = "`Phases`" if name.startswith("phases") else "`float`"
        rows.append("| `" + name + "` | " + typ + " | " + unit + " | " + meaning + " | " + limits + " |")
    return "\n".join(rows)


def errors(sec):
    t = block(sec, "It fails when")
    out = []
    if "Error::InvalidInput" in t:
        cause = t.split("(`Error::InvalidInput`)")[0].strip().rstrip(".")
        out.append("  - `InvalidInputError` (also a `ValueError`). Cause: " + cause[:1].lower() + cause[1:]
                   + ". Correct it: give a finite value inside the limits of the Inputs table.")
    if "Error::NoValue" in t:
        out.append("  - `NoValueError` (also an `ArithmeticError`). Cause: the inputs are good, but the result "
                   "is too big for the number type. Correct it: use inputs of a smaller size.")
    return "\n".join(out) or "  - None."


def plain(sec):
    return " ".join(cp.PLAIN.search(sec).group(1).split())


def fence(lang, text):
    return "```" + lang + "\n" + text.rstrip("\n") + "\n```"


def func_section(name):
    sec = secs[name]
    args, params = sigs[name]
    code, out = example(name, params)
    return "\n".join([
        "### `" + name + "`", "",
        "- **In plain words:** " + plain(sec), "",
        "- **Call:** `" + name + "(" + args + ") -> float`. The f32 form is `" + name
        + "_f32`. It has the same arguments. It rounds the inputs to f32, calculates in f32 and returns a Python `float`.",
        "- **Inputs:**", "", table(sec), "",
        "- **Result:** `float`. " + block(sec, "Result"),
        "- **Errors:**", errors(sec),
        "- **Example:**", "", fence("python", code), "", fence("text", out), "",
        "- **Method:** " + block(sec, "Method"), "",
    ])


def phases_section():
    sec = secs["Phases"]
    code = HEAD + "print(phases.rho_liquid, phases.mu_gas)\n"
    out, _ = run(code)
    assert out
    return "\n".join([
        "### `Phases`", "",
        "- **In plain words:** " + plain(sec), "",
        "- **Call:** `Phases(rho_liquid: float, rho_gas: float, mu_liquid: float, mu_gas: float)`. Both the f64 and the f32 functions use it.",
        "- **Inputs:**", "", table(sec), "",
        "- **Result:** a `Phases` object. It has four fields that you can read: `rho_liquid`, `rho_gas`, `mu_liquid` and `mu_gas`. Each field is a `float` with the unit of its input.",
        "- **Errors:**",
        "  - `InvalidInputError` (also a `ValueError`). Cause: a number is not finite or is 0 or less, the gas density is not less than the liquid density, or the gas viscosity is more than the liquid viscosity. Correct it: give values inside the limits of the Inputs table.",
        "- **Example:**", "", fence("python", code), "", fence("text", out), "",
        "- **Method:** " + block(sec, "Method"), "",
    ])


allf = list(sigs)
for n in allf:
    assert n in secs, n
    assert n + "_f32" in fluid.__all__
index = "\n".join("- [`" + n + "`](#" + n + ")" for n in ["Phases"] + allf).replace("(#Phases)", "(#phases)")
funcs_text = "\n".join([phases_section()] + [func_section(n) for n in order if n in sigs])

q_ok = HEAD + 'print(f"{fluid.homogeneous_void_fraction(0.1, phases):.6g}")\nprint(f"{fluid.zivi_void_fraction(0.1, phases):.6g}")\nprint(f"{fluid.lockhart_martinelli_xtt(0.1, phases):.6g}")\n'
q_err = HEAD + '''try:
    fluid.homogeneous_void_fraction(1.5, phases)
except fluid.InvalidInputError as error:
    print(type(error).__name__, error.kind_name, error.name, error.position)
    print(error.reason)
'''
ok_out, _ = run(q_ok)
err_out, e2 = run(q_err)
assert ok_out and err_out, e2
err_try = '''try:
    value = fluid.zivi_void_fraction(0.1, phases)
except fluid.InvalidInputError as error:
    print("Input", error.position, "is wrong:", error.reason)
except fluid.NoValueError as error:
    print("No finite result:", error.reason)
except fluid.FluidTwophaseError as error:
    print("Calculation error", error.status, error.kind_name)
else:
    print(f"{value:.6g}")
'''
et_out, e3 = run(HEAD + err_try)
assert et_out, e3

rep = json.load(open(W + "/docs/validation-report.json"))
worst = {t: max(r["worst"] for r in rep if r["type"] == t) for t in ("f64", "f32")}

page = "\n\n".join([
    "# pyrmathfluidtwophase",
    cp.LANGUAGES,
    intro + " This package is for people who write Python. You do not need to know Rust.",
    "## Install",
    fence("sh", "pip install pyrmathfluidtwophase"),
    "\n".join([
        "- Python 3.11 and later. One wheel works with every CPython from 3.11.",
        "- Wheel platforms: Linux (x86_64, aarch64), macOS (x86_64, arm64) and Windows (AMD64).",
        "- A wheel has no runtime dependency.",
        "- The release on PyPI is 0.1.1 (2026-12-13).",
    ]),
    "Import the package in your program:",
    fence("python", "import pyrmathfluidtwophase as fluid"),
    "Read the [install guide](" + BASE + "docs/python-install.md), the [wheel notes](" + BASE
    + "docs/python-wheels.md) and the [Python notes](" + BASE + "docs/python-notes.md).",
    "## Quick start",
    "This program makes a `Phases` object and prints three results. It uses SI units: kg/m³ for density and Pa s for viscosity.",
    fence("python", q_ok), fence("text", ok_out),
    "This program gives a wrong quality. The quality must be from 0 to 1. The package raises `InvalidInputError`, and the program prints the details.",
    fence("python", q_err), fence("text", err_out),
    "## Functions",
    "Each function has an f64 version and an `_f32` version. Use one consistent unit system. The [function guide]("
    + BASE + "docs/pages/functions.md) explains the technical words, such as quality and void fraction.",
    index,
    funcs_text,
    "## Errors",
    "Every calculation can raise `FluidTwophaseError` or one of its subclasses.",
    "\n".join([
        "- `FluidTwophaseError`: the base class of all errors from a calculation.",
        "- `InvalidInputError` (also a `ValueError`): an input is outside its limits.",
        "- `NoValueError` (also an `ArithmeticError`): the inputs are good, but no finite result exists.",
        "- `NullPointerError` (also a `ValueError`): a required pointer is null.",
        "- `PanicError`: the core library caught a panic.",
        "- `UnknownError`: the core library gave an error that this package does not know.",
        "- `LibraryNotFoundError` (also an `OSError`): the compiled library file is missing.",
    ]),
    "An error has these attributes: `status`, `kind`, `kind_name`, `position`, `name` and `reason`. `position` is the number of the wrong argument. `name` is the name of that argument. `reason` is a short text. A wrong type of argument raises `TypeError`.",
    fence("python", HEAD + err_try), fence("text", et_out),
    "The [Python guide](" + BASE + "docs/python.md) has the technical details.",
    "## Number types",
    "\n".join([
        "- Every function returns a Python `float`.",
        "- The unsuffixed functions calculate in f64 (double precision).",
        "- The `_f32` functions round all real inputs to f32 (single precision), calculate in f32 and return the result as a Python `float`.",
        "- `Phases` holds `rho_liquid`, `rho_gas`, `mu_liquid` and `mu_gas` as floats. Both precisions use it.",
    ]),
    "## Accuracy",
    "The results are checked against independent calculations in high precision and against other numerical libraries. The check has 3,578 replays for each number type. The report states the error in units of the machine epsilon times a scale for each case. It is not a percentage. It is not a comparison with measured data. The largest error in the report is "
    + format(worst["f64"], ".4g") + " for f64 and " + format(worst["f32"], ".4g") + " for f32 in those units. Read the [validation report]("
    + BASE + "docs/validation-report.json).",
    "## Release notes",
    "Newest first. The [full CHANGELOG.md](" + BASE + "CHANGELOG.md) has all notes.",
    "### Unreleased",
    "- Plain-language text for the library and for every function.",
    "### 0.1.1 (2026-12-13)",
    "\n".join([
        "- First release of the Python package on PyPI. It has f64 and f32 calls and the `Phases` class.",
        "- Error classes with the attributes `status`, `kind`, `kind_name`, `position`, `name` and `reason`.",
        "- More functions than in the first Rust release: the correlations of Fauske, Huq and Loth, Baroczy, Gregory and Scott, Nicklin, Wilkes and Davidson, Dix, Rouhani and Axelsson II, the Chisholm B method, Gronnerud, and the acceleration pressure change.",
    ]),
    "## Help",
    "Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-fluid-twophase/issues).",
    cp.FOOTER,
]) + "\n"
open(W + "/python/README.md", "w").write(page)
