"""Generate Gronnerud O (70 digits), X (fluids) and numpy-mirror bounds; no source port.

Run from the root: <oracle-python> -I tools/oracle/gen_gronnerud.py --date YYYY-MM-DD.
"""
import argparse
import importlib
import pathlib
import platform

import numpy as np

# These oracle-only packages are provided by the dedicated oracle interpreter.
fluids = importlib.import_module("fluids")
mp = importlib.import_module("mpmath")

mp.mp.dps = 70
OUT = pathlib.Path(__file__).resolve().parents[2] / "tests" / "data"
NAMES = ["gronnerud_multiplier", "gronnerud_gradient"]


def oracle(a: list[float]) -> object:
    """Evaluate the quoted relation at 70 digits, independently of the float mirror."""
    x, rl, rg, ml, mg, gm, d, g, dp = map(mp.mpf, a)
    fr = (gm / rl) ** 2 / (g * d)
    f = 1 if fr >= 1 else fr ** mp.mpf("0.3") + mp.mpf("0.0055") * mp.log(1 / fr) ** 2
    return (1 + f * (x + 4 * (x ** mp.mpf("1.8") - x**10 * mp.sqrt(f)))
            * (rl / rg / (ml / mg) ** mp.mpf("0.25") - 1)) * dp


def mirror(a: list[float], dt: type) -> np.floating:
    """Mirror the arithmetic in the file's type, including log via float64."""
    x, rl, rg, ml, mg, gm, d, g, dp = map(dt, a)
    fr = (gm / rl) * (gm / rl) / (g * d)
    logarithm = dt(np.log(float(dt(1) / fr)))
    f = dt(1) if fr >= dt(1) else (
        fr ** dt(0.3) + dt(0.0055) * logarithm * logarithm)
    dp_fr = f * (x + dt(4) * (x ** dt(1.8) - x ** dt(10) * np.sqrt(f)))
    return (dt(1) + dp_fr * (rl / rg / (ml / mg) ** dt(0.25) - dt(1))) * dp


def generate(dt: type, date: str) -> str:
    """Build both function groups; derive k before emitting rows, and reject X mismatches."""
    lines = [
        (f"# generator: tools/oracle/gen_gronnerud.py 1.0; date {date}; "
        f"python {platform.python_version()}; mpmath {mp.__version__}; "
        f"numpy {np.__version__}; fluids {fluids.__version__}"),
        f"# type: {dt.__name__}; mpmath at {mp.mp.dps} digits; scale = |o|; k >= 4 mirror errors.",
        "# args: x rho_liquid rho_gas mu_liquid mu_gas [dp_liquid_only] mass_flux diameter g",
        "# O: |y-o| <= k eps scale; X: |y-x| <= k eps scale + |x-o| (fluids float64).",
        "function\targs\terror\to\to_dec\tscale\tk\tx\tmono",
    ]
    for name in NAMES:
        rows, worst = [], 0.0
        for i, x in enumerate((0.0, 1e-6, 0.01, 0.1, 0.3, 0.5, 0.9, 0.99, 1.0)):
            for phase_set in ((958.35, 0.5975, 2.82e-4, 1.227e-5),
                                   (1260.0, 20.2, 2.4e-4, 1.1e-5)):
                dp = 123.0 if name == NAMES[1] else 1.0
                a = [float(dt(z)) for z in (x, *phase_set, (50, 300, 2000)[i % 3],
                                          0.05, 9.80665, dp)]
                o, m = mp.mpf(oracle(a)), mirror(a, dt)
                xq, rl, rg, ml, mg, gm, d, g, dp = a
                # fluids fixes gravity: rescale G to preserve Fr for rounded f32 g.
                mass = gm * np.sqrt(9.80665 / g) * np.pi * d * d / 4
                xv = fluids.Gronnerud(mass, xq, rl, rg, ml, mg, d) / fluids.one_phase_dP(
                    mass, rl, ml, d) * dp
                if abs(mp.mpf(float(xv)) - o) > mp.mpf("1e-9") * abs(o):
                    message = f"fluids mismatch: {name} {a}: {xv} vs {o}"
                    raise SystemExit(message)
                worst = max(worst, float(abs(mp.mpf(float(m)) - o) / (mp.mpf(float(
                    np.finfo(dt).eps)) * abs(o))))
                args = a[:5] + ([dp] if name == NAMES[1] else []) + a[5:8]
                rows.append([name, " ".join(map(repr, args)), "-", repr(float(o)),
                             mp.nstr(o, 40), repr(float(abs(o))), "", repr(float(xv)), "-"])
        k = 1
        while k < 4 * worst:
            k *= 2
        for row in rows:
            row[6] = str(k)
            lines.append("\t".join(row))
        base = [0.3, 958.35, 0.5975, 2.82e-4, 1.227e-5]
        args = base + ([123.0] if name == NAMES[1] else []) + [300.0, 0.05, 9.80665]
        checks = [(0, "x", 1.1), (len(args) - 3, "mass_flux", 0.0),
                  (len(args) - 2, "diameter", -1.0), (len(args) - 1, "g", float("nan"))]
        if name == NAMES[1]:
            checks.append((5, "dp_liquid_only", -1.0))
        for index, arg, bad in checks:
            invalid = args.copy()
            invalid[index] = bad
            lines.append("\t".join([name, " ".join(map(repr, invalid)),
                                    f"InvalidInput:{arg}", *["-"] * 6]))
    return "\n".join(lines) + "\n"


def main() -> None:
    """Write references for both types, without calling the crate."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    for dt, suffix in ((np.float64, ""), (np.float32, "_f32")):
        (OUT / f"gronnerud{suffix}.tsv").write_text(generate(dt, args.date), encoding="utf-8")


if __name__ == "__main__":
    main()
