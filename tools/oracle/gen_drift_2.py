"""Write tests/data/drift_2.tsv and drift_2_f32.tsv: fixtures of the module void_drift (row 2).

Run from the repository root with the oracle Python (mpmath, numpy, fluids):

    nice -n 10 <python> -I tools/oracle/gen_drift_2.py --date YYYY-MM-DD

Route O: mpmath at 70 digits. Route X: the functions of `fluids` (Gregory_Scott,
Nicklin_Wilkes_Davidson, Dix, Rouhani_2 with m = G pi D^2 / 4); the script stops when one differs
from route O by more than 1e-9 relative. k comes from a numpy mirror of the Rust method in the
type of the file; scale is |o|. The format is that of tests/fixtures/values.tsv.
"""

import argparse
import pathlib
import platform

import fluids
import fluids.two_phase_voidage as tpv
import mpmath as mp
import numpy as np

N = mp.mpf | np.floating
ROOT = pathlib.Path(__file__).resolve().parent.parent.parent
OUT = ROOT / "tests" / "data"
VERSION = "1.0"
mp.mp.dps = 70
NAN, INF = float("nan"), float("inf")
G0 = 9.80665
X_TOL = mp.mpf(10) ** -9
FL = [(958.35, 0.5975, 2.82e-4, 1.227e-5), (1260.0, 20.2, 2.4e-4, 1.1e-5),
      (998.0, 1.2, 1.0e-3, 1.8e-5)]
SIGMA = [0.0589, 0.0087, 0.072]
XQ = [0.0, 1e-6, 1e-3, 0.01, 0.05, 0.1, 0.25, 0.5, 0.75, 0.9, 0.99, 1 - 1e-6, 1.0]
GQ = [50.0, 300.0, 1000.0, 5000.0]
DQ = [0.005, 0.02, 0.05, 0.1]
PH = ["rho_liquid", "rho_gas", "mu_liquid", "mu_gas"]
DEFAULTS = {"x": 0.3, "rho_liquid": 958.35, "rho_gas": 0.5975, "mu_liquid": 2.82e-4,
            "mu_gas": 1.227e-5, "sigma": 0.0589, "mass_flux": 300.0, "diameter": 0.05, "g": G0}
SIGS = {
    "gregory_scott_void_fraction": ["x", *PH],
    "nicklin_wilkes_davidson_void_fraction": ["x", *PH, "mass_flux", "diameter", "g"],
    "dix_void_fraction": ["x", *PH, "sigma", "mass_flux", "g"],
    "rouhani_axelsson_2_void_fraction": ["x", *PH, "sigma", "mass_flux", "diameter", "g"],
}


def fraction(x: N, c0: N, vgj: N, rho: tuple[N, N], gm: N) -> N:
    """Return the drift-flux form, in the order of the Rust helper (mpf and numpy)."""
    rl, rg = rho
    one = x**0
    return x / (c0 * (x + (one - x) * (rg / rl)) + rg * vgj / gm)


def oracle(name: str, a: list[mp.mpf]) -> mp.mpf:
    """Route O at 70 digits; a is the list of arguments."""
    x, rl, rg = a[0], a[1], a[2]
    w = 1 - x
    if name == "gregory_scott_void_fraction":
        return fraction(x, mp.mpf("1.19"), mp.mpf(0), (rl, rg), mp.mpf(1))
    if name == "nicklin_wilkes_davidson_void_fraction":
        gm, d, g = a[5:8]
        return fraction(x, mp.mpf("1.2"), mp.mpf("0.35") * mp.sqrt(g * d), (rl, rg), gm)
    if name == "dix_void_fraction":
        sigma, gm, g = a[5:8]
        beta = x / (x + w * rg / rl)
        b = (rg / rl) ** mp.mpf("0.1")
        if beta == 0:
            c0 = mp.mpf(0)
        elif beta == 1:
            c0 = mp.mpf(1)
        else:
            c0 = beta + beta ** (1 - b) * (1 - beta) ** b
        vgj = mp.mpf("2.9") * mp.root(g * sigma * (rl - rg) / rl**2, 4)
        return fraction(x, c0, vgj, (rl, rg), gm)
    sigma, gm, d, g = a[5:9]
    c0 = 1 + mp.mpf("0.2") * w * mp.root(g * d, 4) * mp.sqrt(rl / gm)
    vgj = mp.mpf("1.18") * w * mp.root(g * sigma * (rl - rg) / rl**2, 4)
    return fraction(x, c0, vgj, (rl, rg), gm)


def mirror(name: str, dt: type, a: list[float]) -> np.floating:
    """Return the float mirror of the Rust method in the type dt."""
    v = [dt(z) for z in a]
    one = dt(1)
    x, rl, rg = v[0], v[1], v[2]
    w = one - x
    if name == "gregory_scott_void_fraction":
        return fraction(x, dt(1.19), dt(0), (rl, rg), one)
    if name == "nicklin_wilkes_davidson_void_fraction":
        gm, d, g = v[5:8]
        return fraction(x, dt(1.2), dt(0.35) * np.sqrt(g * d), (rl, rg), gm)
    if name == "dix_void_fraction":
        sigma, gm, g = v[5:8]
        ratio = rg / rl
        den = x + w * ratio
        beta = x / den
        b = np.power(ratio, dt(0.1))
        c0 = beta + np.power(beta, one - b) * np.power(w * ratio / den, b)
        vgj = dt(2.9) * np.sqrt(np.sqrt(g * sigma * ((rl - rg) / rl) / rl))
        return fraction(x, c0, vgj, (rl, rg), gm)
    sigma, gm, d, g = v[5:9]
    c0 = one + dt(0.2) * w * np.sqrt(np.sqrt(g * d)) * np.sqrt(rl / gm)
    vgj = dt(1.18) * w * np.sqrt(np.sqrt(g * sigma * ((rl - rg) / rl) / rl))
    return fraction(x, c0, vgj, (rl, rg), gm)


def fluids_value(name: str, a: list[float]) -> float | None:
    """Route X: the function of fluids at float64 values."""
    x, rl, rg = a[0], a[1], a[2]
    d0 = 0.05
    if name == "gregory_scott_void_fraction":
        return tpv.Gregory_Scott(x, rl, rg)
    if name == "nicklin_wilkes_davidson_void_fraction":
        gm, d, g = a[5:8]
        return tpv.Nicklin_Wilkes_Davidson(x, rl, rg, gm * np.pi * d * d / 4, d, g)
    if name == "dix_void_fraction":
        sigma, gm, g = a[5:8]
        return tpv.Dix(x, rl, rg, sigma, gm * np.pi * d0 * d0 / 4, d0, g)
    sigma, gm, d, g = a[5:9]
    return tpv.Rouhani_2(x, rl, rg, sigma, gm * np.pi * d * d / 4, d, g)


def good_args(name: str) -> list[list[float]]:
    """Return the value rows of one function: x over the grid, two phase sets, G and D cycling."""
    out = []
    for pi, (p, sig) in enumerate(zip(FL[:2], SIGMA[:2], strict=True)):
        for i, x in enumerate(XQ):
            gm, d = GQ[(i + pi) % 4], DQ[(i + 2 * pi) % 4]
            vals = {"x": x, "mass_flux": gm, "diameter": d, "g": G0, "sigma": sig}
            vals.update(dict(zip(PH, p, strict=True)))
            out.append([vals[n] for n in SIGS[name]])
    return out


def bad_args(name: str) -> list[tuple[list[float], str]]:
    """Return the InvalidInput rows: each argument in order, the others at their defaults."""
    names = SIGS[name]
    base = [DEFAULTS[n] for n in names]
    rows = []
    for i, n in enumerate(names):
        bad = [-0.1, 1.1, NAN] if n == "x" else [0.0, -1.0, NAN, INF]
        for b in bad:
            a = list(base)
            a[i] = b
            rows.append((a, f"InvalidInput:{n}"))
    a = list(base)
    a[2] = a[1]
    rows.append((a, "InvalidInput:rho_gas"))
    a = list(base)
    a[4] = 2 * a[3]
    rows.append((a, "InvalidInput:mu_gas"))
    return rows


def route_x(name: str, ar: list[float], o: mp.mpf) -> tuple[str, mp.mpf]:
    """Return the route X text and its relative difference; stop above the limit."""
    with np.errstate(all="ignore"):
        try:
            xv = fluids_value(name, ar)
        except (ValueError, ZeroDivisionError, OverflowError):
            return "-", mp.mpf(0)
    if xv is None or not np.isfinite(xv):
        return "-", mp.mpf(0)
    d = abs(mp.mpf(float(xv)) - o) / (abs(o) if o != 0 else 1)
    if d > X_TOL:
        msg = f"{name} {ar}: fluids {xv} differs from the oracle {o}"
        raise SystemExit(msg)
    return repr(float(xv)), d


def value_rows(name: str, dt: type) -> tuple[list[list[str]], float, mp.mpf]:
    """Return the value rows (k not yet set), the largest mirror error and the X difference."""
    eps = float(np.finfo(dt).eps)
    fmax, ftiny = float(np.finfo(dt).max), float(np.finfo(dt).tiny)
    rows, worst, xdiff = [], 0.0, mp.mpf(0)
    for a in good_args(name):
        ar = [float(dt(z)) for z in a]
        o = oracle(name, [mp.mpf(z) for z in ar])
        if abs(o) > fmax or (o != 0 and abs(o) < ftiny):
            continue
        with np.errstate(all="ignore"):
            m = mirror(name, dt, ar)
        if not np.isfinite(m):
            msg = f"{name} {ar}: the mirror gives {m}"
            raise SystemExit(msg)
        err = abs(float(mp.mpf(float(m)) - o)) / (eps * float(abs(o))) if o != 0 else (
            float(m != 0) * INF)
        worst = max(worst, err)
        xtext, d = route_x(name, ar, o)
        xdiff = max(xdiff, d)
        rows.append([name, " ".join(repr(z) for z in ar), "-", repr(float(o)),
                     mp.nstr(o, 40, strip_zeros=False), repr(float(abs(o))), "", xtext, "-"])
    return rows, worst, xdiff


def make(dt: type) -> tuple[list[str], dict[str, float], mp.mpf]:
    """Return the data lines, the largest mirror errors and the largest route X difference."""
    lines, worst, xdiff = [], {}, mp.mpf(0)
    for name in SIGS:
        rows, worst[name], d = value_rows(name, dt)
        xdiff = max(xdiff, d)
        k = 16
        while k < 4 * worst[name]:
            k *= 2
        for r in rows:
            r[6] = str(k)
            lines.append("\t".join(r))
        for a, e in bad_args(name):
            ar = [float(dt(z)) for z in a]
            lines.append("\t".join([name, " ".join(repr(z) for z in ar), e, *["-"] * 6]))
    return lines, worst, xdiff


def header(dt: type, tname: str, date: str, xdiff: mp.mpf, worst: dict[str, float]) -> list[str]:
    """Return the header lines of one data file."""
    return [
        (f"# generator: tools/oracle/gen_drift_2.py {VERSION}; python {platform.python_version()}, "
         f"mpmath {mp.__version__}, numpy {np.__version__}, fluids {fluids.__version__}; "
         f"date {date}"),
        f"# type: {tname}; eps = {float(np.finfo(dt).eps)!r}; mpmath at {mp.mp.dps} digits",
        ("# Column args: the arguments in the order of the signature, separated by one space; "
         "the four phase numbers are rho_liquid rho_gas mu_liquid mu_gas."),
        "# Route O: |y - o| <= k * eps * scale (scale = |o|; scale 0 must give exactly o).",
        "# Route X: |y - x| <= k * eps * scale + |x - o| where x is given (fluids, float64).",
        (f"# Route X agrees with route O to {mp.nstr(xdiff, 3)} relative "
         f"(limit {mp.nstr(X_TOL, 3)})."),
        "# Column error: InvalidInput:<argument>; o, scale and k are - there. Column mono is -.",
        "# Largest mirror error in units of eps * scale: "
        + ", ".join(f"{k} {v:.3g}" for k, v in sorted(worst.items())),
        "function\targs\terror\to\to_dec\tscale\tk\tx\tmono",
    ]


def main() -> None:
    """Write both data files."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    OUT.mkdir(parents=True, exist_ok=True)
    for dt, fname, tname in [(np.float64, "drift_2.tsv", "f64"),
                             (np.float32, "drift_2_f32.tsv", "f32")]:
        lines, worst, xdiff = make(dt)
        head = header(dt, tname, args.date, xdiff, worst)
        (OUT / fname).write_text("\n".join([*head, *lines]) + "\n", encoding="utf-8")
        print(fname, len(lines), "rows;", {k: round(v, 2) for k, v in sorted(worst.items())})


if __name__ == "__main__":
    main()
