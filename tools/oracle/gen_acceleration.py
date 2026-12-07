"""Write tests/data/acceleration.tsv and acceleration_f32.tsv: the acceleration fixtures.

The functions are acceleration_pressure_change and homogeneous_acceleration_pressure_change of
the module separated.

Run from the repository root with the oracle Python (mpmath, numpy, fluids):

    nice -n 10 <python> -I tools/oracle/gen_acceleration.py --date YYYY-MM-DD

Route O: mpmath at 70 digits of G^2 / rho_out - G^2 / rho_in, with the momentum density
1 / (x^2 / (alpha rho_g) + (1 - x)^2 / ((1 - alpha) rho_l)) (separated) or the homogeneous density
1 / (x / rho_g + (1 - x) / rho_l). Route X is not written (column x is -): the header states the
fluids version, or that fluids is not installed. k comes from a numpy mirror of the Rust method in
the type of the file; scale is G^2 / rho_out + G^2 / rho_in (the sum of the term magnitudes, as the
result is a difference). The format is that of tests/fixtures/values.tsv.
"""

import argparse
import importlib.metadata
import pathlib
import platform

import mpmath as mp
import numpy as np

try:
    FLUIDS = f"fluids {importlib.metadata.version('fluids')}"
except importlib.metadata.PackageNotFoundError:
    FLUIDS = "fluids not installed (no route X)"

ROOT = pathlib.Path(__file__).resolve().parent.parent.parent
OUT = ROOT / "tests" / "data"
VERSION = "2.0"
mp.mp.dps = 70
NAN = float("nan")
FL = [(958.35, 0.5975, 2.82e-4, 1.227e-5), (1260.0, 20.2, 2.4e-4, 1.1e-5),
      (998.0, 1.2, 1.0e-3, 1.8e-5)]
GQ = [50.0, 300.0, 1000.0, 5000.0]
# (x_in, alpha_in, x_out, alpha_out): pure liquid and gas ends, equal states, small and large steps.
STATES = [(0.0, 0.05, 0.1, 0.6), (0.1, 0.6, 0.0, 0.05), (0.2, 0.4, 0.7, 0.8),
          (0.3, 0.5, 0.3, 0.5), (1e-6, 0.01, 0.01, 0.3), (0.5, 0.9, 1.0, 0.99),
          (0.9, 0.95, 0.99, 0.995), (0.05, 0.2, 0.5, 0.7)]
NAMES = ["acceleration_pressure_change", "homogeneous_acceleration_pressure_change"]


def m_density(x: mp.mpf, alpha: mp.mpf, rl: mp.mpf, rg: mp.mpf) -> mp.mpf:
    """Return the momentum density at 70 digits."""
    return 1 / (x * x / (alpha * rg) + (1 - x) ** 2 / ((1 - alpha) * rl))


def h_density(x: mp.mpf, rl: mp.mpf, rg: mp.mpf) -> mp.mpf:
    """Return the homogeneous density at 70 digits."""
    return 1 / (x / rg + (1 - x) / rl)


def densities(name: str, a: list) -> tuple:
    """Return (rho_in, rho_out) of route O from the argument list a (mpf)."""
    if name == NAMES[0]:
        return m_density(a[1], a[2], a[3], a[4]), m_density(a[7], a[8], a[9], a[10])
    return h_density(a[1], a[2], a[3]), h_density(a[6], a[7], a[8])


def f_m_density(one: np.floating, v: list[np.floating]) -> np.floating:
    """Return the momentum density in the order of the Rust method; v is x alpha rho_l rho_g."""
    x, al, rl, rg = v
    w = one - x
    return one / (x * x / (al * rg) + w * w / ((one - al) * rl))


def f_h_density(one: np.floating, v: list[np.floating]) -> np.floating:
    """Return the homogeneous density in the order of the Rust method; v is x rho_l rho_g."""
    x, rl, rg = v
    return rg / (x + (one - x) * (rg / rl))


def mirror(name: str, dt: type, a: list[float]) -> np.floating:
    """Return the float mirror of the Rust method in the type dt."""
    v = [dt(z) for z in a]
    one = dt(1)
    g = v[0]
    if name == NAMES[0]:
        r_in, r_out = f_m_density(one, v[1:5]), f_m_density(one, v[7:11])
    else:
        r_in, r_out = f_h_density(one, v[1:4]), f_h_density(one, v[6:9])
    return g * (g / r_out) - g * (g / r_in)


def good_args(name: str) -> list[list[float]]:
    """Return the value rows: each state pair with G cycling and the phase sets cycling."""
    out = []
    for i, (xi, ai, xo, ao) in enumerate(STATES):
        for j in range(3):
            gm = GQ[(i + j) % 4]
            pin, pout = FL[j], FL[(j + i % 2) % 3]
            if name == NAMES[0]:
                out.append([gm, xi, ai, *pin, xo, ao, *pout])
            else:
                out.append([gm, xi, *pin, xo, *pout])
    return out


def bad_args(name: str) -> list[tuple[list[float], str]]:
    """Return InvalidInput rows: each checked argument in order, the others valid."""
    base = good_args(name)[6]
    if name == NAMES[0]:
        checks = [(0, "mass_flux", [0.0, -1.0, NAN]), (1, "x_in", [-0.1, 1.1, NAN]),
                  (2, "alpha_in", [0.0, 1.0, NAN]), (7, "x_out", [-0.1, 1.1, NAN]),
                  (8, "alpha_out", [0.0, 1.0, NAN])]
    else:
        checks = [(0, "mass_flux", [0.0, -1.0, NAN]), (1, "x_in", [-0.1, 1.1, NAN]),
                  (6, "x_out", [-0.1, 1.1, NAN])]
    rows = []
    for i, arg, bad in checks:
        for b in bad:
            a = base.copy()
            a[i] = b
            rows.append((a, f"InvalidInput:{arg}"))
    return rows


def value_rows(name: str, dt: type) -> tuple[list[list[str]], float]:
    """Return the value rows (k not yet set) and the largest mirror error in eps * scale."""
    eps = float(np.finfo(dt).eps)
    rows, worst = [], 0.0
    for a in good_args(name):
        ar = [float(dt(z)) for z in a]
        am = [mp.mpf(z) for z in ar]
        r_in, r_out = densities(name, am)
        g2 = am[0] * am[0]
        o = g2 / r_out - g2 / r_in
        scale = g2 / r_out + g2 / r_in
        with np.errstate(all="ignore"):
            m = mirror(name, dt, ar)
        if not np.isfinite(m):
            msg = f"{name} {ar}: the mirror gives {m}"
            raise SystemExit(msg)
        worst = max(worst, abs(float(mp.mpf(float(m)) - o)) / (eps * float(scale)))
        rows.append([name, " ".join(repr(z) for z in ar), "-", repr(float(o)),
                     mp.nstr(o, 40, strip_zeros=False), repr(float(scale)), "", "-", "-"])
    return rows, worst


def make(dt: type) -> tuple[list[str], dict[str, float]]:
    """Return the data lines and the largest mirror errors."""
    lines, worst = [], {}
    for name in NAMES:
        rows, worst[name] = value_rows(name, dt)
        k = 16
        while k < 4 * worst[name]:
            k *= 2
        if k > 128:
            msg = f"{name}: k {k} is above the PLAN.md C9 bound 128"
            raise SystemExit(msg)
        for r in rows:
            r[6] = str(k)
            lines.append("\t".join(r))
        for a, e in bad_args(name):
            ar = [float(dt(z)) for z in a]
            lines.append("\t".join([name, " ".join(repr(z) for z in ar), e, *["-"] * 6]))
    return lines, worst


def header(dt: type, tname: str, date: str, worst: dict[str, float]) -> list[str]:
    """Return the header lines of one data file."""
    return [
        (f"# generator: tools/oracle/gen_acceleration.py {VERSION}; "
         f"python {platform.python_version()}, mpmath {mp.__version__}, numpy {np.__version__}, "
         f"{FLUIDS}; date {date}"),
        f"# type: {tname}; eps = {float(np.finfo(dt).eps)!r}; mpmath at {mp.mp.dps} digits",
        ("# Column args: the arguments in the order of the signature, separated by one space; "
         "each Phases is four numbers rho_liquid rho_gas mu_liquid mu_gas."),
        "# Route O: |y - o| <= k * eps * scale (scale = G^2 / rho_out + G^2 / rho_in).",
        "# Route X: not written (column x is -).",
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
    for dt, fname, tname in ((np.float64, "acceleration.tsv", "f64"),
                             (np.float32, "acceleration_f32.tsv", "f32")):
        lines, worst = make(dt)
        head = header(dt, tname, args.date, worst)
        (OUT / fname).write_text("\n".join([*head, *lines]) + "\n", encoding="utf-8")
        print(fname, len(lines), "rows;", {k: round(v, 2) for k, v in sorted(worst.items())})


if __name__ == "__main__":
    main()
