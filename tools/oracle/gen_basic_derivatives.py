"""Generate the derivative fixture of the five basic functions (mpmath, 50 digits).

Run exactly as:
/home/kevin/my_code/ricemath-oracles/bin/python -I tools/oracle/gen_basic_derivatives.py

The file tests/fixtures/basic_derivatives.tsv holds, for slip_void_fraction,
homogeneous_void_fraction, homogeneous_density, mcadams_viscosity and
lockhart_martinelli_xtt, the value and the partial derivatives in the argument order
x, rho_liquid, rho_gas, mu_liquid, mu_gas, slip. The derivatives are written by hand
from the formulas (not from the Rust code, not from a dual number). Each one is then
checked against a separate 50-digit difference. An unused property has a real zero.
The generator writes its two lines of tests/fixtures/MANIFEST. The gate only replays the
saved data.

The scaled bound of one case: for each used argument v the step is h = 1e-15 d, where d
is min(x, 1 - x) for an interior x and |v| for the other arguments (d = 1 at a valid end).
The error of a central difference is about h^2 f''' / 6 and the rounding error about
1e-50 |f| / h; both are far below 1e-20 (|f| + |df/dv| d) / d, the bound of the argument.
The generator stops if one difference is outside its bound. The column bound is the
largest bound of the case.
"""

import hashlib
import pathlib
import platform
import struct

import mpmath as mp

ROOT = pathlib.Path(__file__).resolve().parents[2]
DATE = "2026-12-06"
VERSION = "1.0"
OUT = "tests/fixtures/basic_derivatives.tsv"
SELF = "tools/oracle/gen_basic_derivatives.py"
COLUMNS = [
    "function", "type", "kind", "error", "x", "rho_liquid", "rho_gas", "mu_liquid", "mu_gas",
    "slip", "value", "d_x", "d_rho_liquid", "d_rho_gas", "d_mu_liquid", "d_mu_gas", "d_slip",
    "bound",
]
KEYS = ("x", "rl", "rg", "ml", "mg", "s")
USED = {
    "slip_void_fraction": ("x", "rl", "rg", "s"),
    "homogeneous_void_fraction": ("x", "rl", "rg"),
    "homogeneous_density": ("x", "rl", "rg"),
    "mcadams_viscosity": ("x", "ml", "mg"),
    "lockhart_martinelli_xtt": ("x", "rl", "rg", "ml", "mg"),
}
STATES = [  # rho_liquid, rho_gas, mu_liquid, mu_gas
    (1000.0, 1.0, 1e-3, 1e-5),
    (958.35, 0.5975, 2.82e-4, 1.227e-5),
    (800.0, 40.0, 2e-4, 2e-4),  # equal viscosities
    (1000.0, 999.999, 1e-3, 0.999e-3),  # near-equal densities and viscosities
]
QUALITIES = [0.0, 1e-6, 1e-3, 0.1, 0.5, 0.9, 0.999, 1.0 - 1e-6, 1.0]
SLIPS = [0.5, 1.0, 4.0]
REL = mp.mpf("1e-20")


def value_of(name: str, v: dict) -> mp.mpf:
    """Return the function itself, from the definition in the module doc."""
    x, rl, rg, ml, mg, s = (v[k] for k in KEYS)
    if name == "slip_void_fraction":
        return x * rl / (x * rl + s * (1 - x) * rg)
    if name == "homogeneous_void_fraction":
        return x * rl / (x * rl + (1 - x) * rg)
    if name == "homogeneous_density":
        return 1 / (x / rg + (1 - x) / rl)
    if name == "mcadams_viscosity":
        return 1 / (x / mg + (1 - x) / ml)
    return ((1 - x) / x) ** mp.mpf("0.9") * mp.sqrt(rg / rl) * (ml / mg) ** mp.mpf("0.1")


def derivatives(name: str, v: dict) -> dict:
    """Return the hand-written partial derivatives; unused ones are 0, undefined is nan."""
    x, rl, rg, ml, mg, s = (v[k] for k in KEYS)
    d = dict.fromkeys(KEYS, mp.mpf(0))
    if name in ("slip_void_fraction", "homogeneous_void_fraction"):
        s = s if name == "slip_void_fraction" else mp.mpf(1)
        den = (x * rl + s * (1 - x) * rg) ** 2
        d["x"] = rl * s * rg / den
        d["rl"] = x * s * (1 - x) * rg / den
        d["rg"] = -x * rl * s * (1 - x) / den
        if name == "slip_void_fraction":
            d["s"] = -x * rl * (1 - x) * rg / den
    elif name == "homogeneous_density":
        e2 = (x / rg + (1 - x) / rl) ** 2
        d["x"] = -(1 / rg - 1 / rl) / e2
        d["rl"] = (1 - x) / (rl * rl * e2)
        d["rg"] = x / (rg * rg * e2)
    elif name == "mcadams_viscosity":
        e2 = (x / mg + (1 - x) / ml) ** 2
        d["x"] = -(1 / mg - 1 / ml) / e2
        d["ml"] = (1 - x) / (ml * ml * e2)
        d["mg"] = x / (mg * mg * e2)
    else:
        f = value_of(name, v)
        d["x"] = mp.mpf("nan") if x == 1 else -mp.mpf("0.9") * f / (x * (1 - x))
        d["rl"] = -f / (2 * rl)
        d["rg"] = f / (2 * rg)
        d["ml"] = mp.mpf("0.1") * f / ml
        d["mg"] = -mp.mpf("0.1") * f / mg
    return d


def difference(name: str, v: dict, key: str, h: mp.mpf) -> mp.mpf:
    """Return a 50-digit difference: central, or three-point one-sided at a valid end."""
    def at(step: mp.mpf) -> mp.mpf:
        w = dict(v)
        w[key] += step
        return value_of(name, w)

    if key == "x" and v["x"] == 0:
        return (-3 * at(0) + 4 * at(h) - at(2 * h)) / (2 * h)
    if key == "x" and v["x"] == 1:
        return (3 * at(0) - 4 * at(-h) + at(-2 * h)) / (2 * h)
    return (at(h) - at(-h)) / (2 * h)


def check(name: str, v: dict, d: dict) -> mp.mpf:
    """Compare each used derivative with its difference; return the largest bound."""
    biggest = mp.mpf(0)
    f = value_of(name, v)
    for key in USED[name]:
        if key == "x" and v["x"] == 1 and name == "lockhart_martinelli_xtt":
            continue  # infinite: stored as nan
        if key == "x" and 0 < v["x"] < 1:
            scale_d = min(v["x"], 1 - v["x"])
        elif key == "x":
            scale_d = mp.mpf(1)
        else:
            scale_d = abs(v[key])
        bound = REL * (abs(f) + abs(d[key]) * scale_d) / scale_d
        error = abs(difference(name, v, key, mp.mpf("1e-15") * scale_d) - d[key])
        if error > bound:
            message = f"{name} {key}: difference {error} above bound {bound}"
            raise SystemExit(message)
        biggest = max(biggest, bound)
    return biggest


def rounded(value: float, bits: int) -> float:
    """Round a double to the type of the table (f32 inputs are f32 values)."""
    return struct.unpack("f", struct.pack("f", value))[0] if bits == 32 else value


def text(value: mp.mpf) -> str:
    """Return a number with 40 digits; nan and real zeros are written plainly."""
    if mp.isnan(value):
        return "nan"
    return "0" if value == 0 else mp.nstr(value, 40)


def rows(bits: int) -> list[str]:
    """All rows of one type."""
    out = []
    kind_type = f"f{bits}"
    fmt = ".9g" if bits == 32 else ".17g"
    for name in USED:
        slips = SLIPS if name == "slip_void_fraction" else [None]
        for state in STATES:
            for xq in QUALITIES:
                for slip in slips:
                    fl = [rounded(a, bits) for a in (xq, *state, 1.0 if slip is None else slip)]
                    assert fl[2] < fl[1], "densities lost their order"
                    assert fl[4] <= fl[3], "viscosities lost their order"
                    v = dict(zip(KEYS, (mp.mpf(a) for a in (fl[0], *fl[1:5], fl[5])), strict=True))
                    inputs = [format(a, fmt) for a in fl[:5]]
                    inputs.append("-" if slip is None else format(fl[5], fmt))
                    head = [name, kind_type]
                    if name == "lockhart_martinelli_xtt" and fl[0] == 0.0:
                        out.append("\t".join([*head, "error", "NoValue", *inputs, *["-"] * 8]))
                        continue
                    d = derivatives(name, v)
                    bound = check(name, v, d)
                    kind = "interior" if 0 < fl[0] < 1 else "end_finite"
                    if mp.isnan(d["x"]):
                        kind = "end_undefined"
                    nums = [text(value_of(name, v)), *(text(d[k]) for k in KEYS), mp.nstr(bound, 5)]
                    out.append("\t".join([*head, kind, "-", *inputs, *nums]))
        # equal densities keep their input error
        equal = [rounded(a, bits) for a in (0.5, 1000.0, 1000.0, 1e-3, 1e-5)]
        inputs = [format(a, fmt) for a in equal]
        inputs.append("-" if name != "slip_void_fraction" else "1")
        out.append("\t".join([name, kind_type, "error", "InvalidInput:rho_gas",
                              *inputs, *["-"] * 8]))
    return out


def sha(path: pathlib.Path) -> str:
    """Return the sha256 of a file."""
    return hashlib.sha256(path.read_bytes()).hexdigest()


def main() -> None:
    """Write the fixture, then its two MANIFEST lines."""
    mp.mp.dps = 50
    header = (f"# generator: {SELF} {VERSION}; python {platform.python_version()}, "
              f"mpmath {mp.__version__}; date {DATE}\n"
              "# Derivatives at 50 digits; arguments x rho_liquid rho_gas mu_liquid mu_gas slip "
              "(slip is - where the function has none); f32 rows use f32 values.\n"
              "# Column kind: interior, end_finite (x = 0 or 1: the derivative of the formula), "
              "end_undefined (d_x of xtt at x = 1 is nan) or error (error holds the kind).\n"
              "# Column bound: the largest bound of the checks of the case; see the generator.\n")
    lines = [header, "\t".join(COLUMNS) + "\n"]
    lines += [r + "\n" for r in rows(64) + rows(32)]
    (ROOT / OUT).write_text("".join(lines), encoding="utf-8")
    count = len(lines) - 2
    manifest = ROOT / "tests/fixtures/MANIFEST"
    kept = [t for t in manifest.read_text(encoding="utf-8").splitlines()
            if not t.endswith((OUT, SELF))]
    kept.append(f"{sha(ROOT / OUT)} {count} {OUT}")
    kept.append(f"{sha(ROOT / SELF)} 0 {SELF}")
    manifest.write_text("\n".join(kept) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
