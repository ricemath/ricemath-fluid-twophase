"""Generate O/X fixtures for drift-flux quality and total superficial velocity.

Run from the repository root with mpmath, numpy, scipy, and fluids installed:

    nice -n 10 <python> -I tools/oracle/gen_flow_2.py --date YYYY-MM-DD

Route O uses mpmath at 70 digits. Route X solves the independent numpy forward equation
with scipy brentq; the total velocity uses the direct numpy relation. The mirror sets k.
"""

import argparse
import pathlib
import platform

import fluids
import mpmath as mp
import numpy as np
from scipy.optimize import brentq

ROOT = pathlib.Path(__file__).resolve().parent.parent.parent
OUT = ROOT / "tests" / "data"
VERSION = "1.0"
mp.mp.dps = 70
NAN, INF = float("nan"), float("inf")
PHASES = [(958.35, 0.5975, 2.82e-4, 1.227e-5), (1260.0, 20.2, 2.4e-4, 1.1e-5)]
QUALITIES = [0.0, 1e-6, 0.01, 0.1, 0.3, 0.5, 0.75, 0.9, 0.99, 1.0]
C0S = [1.0, 1.13, 1.2]
DRIFTS = [0.0, 0.2]
FLUXES = [50.0, 300.0, 1000.0, 5000.0]
COLUMNS = ["function", "args", "error", "o", "o_dec", "scale", "k", "x", "mono"]


def quality_o(a: list[mp.mpf]) -> mp.mpf:
    """Evaluate the inverse in high precision."""
    alpha, rl, rg, _ml, _mg, flux, c0, drift = a
    q = rg / rl
    p = (rl - rg) / rl
    d = rg * drift / flux
    return alpha * (c0 * q + d) / (1 - alpha * c0 * p)


def velocity_o(a: list[mp.mpf]) -> mp.mpf:
    """Evaluate total superficial velocity in high precision."""
    x, rl, rg, _ml, _mg, flux = a
    return flux * x / rg + flux * (1 - x) / rl


def quality_m(dt: type, a: list[float]) -> np.floating:
    """Evaluate the inverse in the selected numpy precision."""
    alpha, rl, rg, _ml, _mg, flux, c0, drift = [dt(v) for v in a]
    q = rg / rl
    p = (rl - rg) / rl
    d = rg * drift / flux
    return alpha * (c0 * q + d) / (dt(1) - alpha * c0 * p)


def velocity_m(dt: type, a: list[float]) -> np.floating:
    """Evaluate total velocity in the selected numpy precision."""
    x, rl, rg, _ml, _mg, flux = [dt(v) for v in a]
    return flux * x / rg + flux * (dt(1) - x) / rl


def quality_x(a: list[float]) -> float | None:
    """Invert the numpy forward form with scipy brentq."""
    alpha, rl, rg, _ml, _mg, flux, c0, drift = a
    q = rg / rl
    d = rg * drift / flux
    endpoint = 1 / (c0 * (q + (1 - q)) + d)
    if alpha > endpoint:
        return None
    def forward(x: float) -> float:
        """Evaluate the independent forward form for root finding."""
        return x / (c0 * (x + (1 - x) * q) + d)
    return float(
        brentq(
            lambda x: forward(x) - alpha,
            0.0,
            1.0,
            xtol=5e-324,
            rtol=4 * np.finfo(float).eps,
        )
    )


def velocity_x(a: list[float]) -> float:
    """Evaluate total velocity with numpy float64 operations."""
    x, rl, rg, _ml, _mg, flux = a
    return float(
        np.float64(flux) * np.float64(x) / np.float64(rg)
        + np.float64(flux) * (np.float64(1) - np.float64(x)) / np.float64(rl)
    )


def good_args() -> tuple[list[list[float]], list[list[float]]]:
    """Build valid value rows for both functions."""
    qualities, velocities = [], []
    for pi, phase in enumerate(PHASES):
        for i, alpha in enumerate(QUALITIES):
            flux = FLUXES[(i + pi) % len(FLUXES)]
            qualities.extend(
                [alpha, *phase, flux, c0, drift]
                for c0 in C0S
                for drift in DRIFTS
            )
        for i, x in enumerate(QUALITIES):
            velocities.append([x, *phase, FLUXES[(i + pi) % len(FLUXES)]])
    return qualities, velocities


def bad_args(name: str) -> list[tuple[list[float], str]]:
    """Build invalid-input rows in check order."""
    if name == "drift_flux_quality":
        base = [0.3, *PHASES[0], 300.0, 1.13, 0.2]
        specs = [(0, [-0.1, 1.1, NAN], "alpha"), (5, [0.0, -1.0, NAN, INF], "mass_flux"),
                 (6, [0.9, 0.99, NAN, INF], "c0"), (7, [-1.0, NAN, INF], "drift_velocity")]
    else:
        base = [0.3, *PHASES[0], 300.0]
        specs = [(0, [-0.1, 1.1, NAN], "x"), (5, [-1.0, NAN, INF], "mass_flux")]
    rows = []
    for i, values, arg in specs:
        for value in values:
            a = list(base)
            a[i] = value
            rows.append((a, f"InvalidInput:{arg}"))
    return rows


def build(dt: type, tname: str, date: str) -> None:
    """Write one precision table and its provenance header."""
    eps = float(np.finfo(dt).eps)
    rows: list[list[str]] = []
    worst = {"drift_flux_quality": 0.0, "total_superficial_velocity": 0.0}
    xdiff = 0.0
    quality_args, velocity_args = good_args()
    for name, values, oracle, mirror, route_x in [
        ("drift_flux_quality", quality_args, quality_o, quality_m, quality_x),
        ("total_superficial_velocity", velocity_args, velocity_o, velocity_m, velocity_x),
    ]:
        value_rows = []
        for args in values:
            arr = [float(dt(v)) for v in args]
            o = oracle([mp.mpf(v) for v in arr])
            if name == "drift_flux_quality":
                inverse = oracle([mp.mpf(v) for v in arr])
                rounded = quality_m(dt, arr)
                if inverse < 0 or inverse > 1 or rounded > dt(1):
                    rows.append([name, " ".join(repr(v) for v in arr), "NoValue", *["-"] * 6])
                    continue
            m = mirror(dt, arr)
            if not np.isfinite(m):
                message = f"{name} mirror gives {m} for {arr}"
                raise SystemExit(message)
            err = (
                abs(float(mp.mpf(float(m)) - o)) / (eps * float(abs(o)))
                if o
                else (INF if m else 0.0)
            )
            worst[name] = max(worst[name], err)
            x = route_x(arr)
            if x is not None and o:
                xdiff = max(xdiff, abs(x - float(o)) / abs(float(o)))
            value_rows.append((arr, o, x))
        k = 16
        while k < 4 * worst[name]:
            k *= 2
        for arr, o, x in value_rows:
            rows.append([name, " ".join(repr(v) for v in arr), "-", repr(float(o)),
                         mp.nstr(o, 40, strip_zeros=False), repr(float(abs(o))), str(k),
                         "-" if x is None else repr(x), "-"])
        for a, e in bad_args(name):
            arr = [float(dt(v)) for v in a]
            rows.append([name, " ".join(repr(v) for v in arr), e, *["-"] * 6])
    head = [
        (f"# generator: tools/oracle/gen_flow_2.py {VERSION}; python "
         f"{platform.python_version()}, mpmath {mp.__version__}, numpy {np.__version__}, "
         f"fluids {fluids.__version__}; date {date}"),
        f"# type: {tname}; eps = {eps!r}; mpmath at {mp.mp.dps} digits",
        ("# Column args: arguments in signature order; phase values are rho_liquid rho_gas "
         "mu_liquid mu_gas."),
        "# Route O: |y - o| <= k * eps * scale (scale = |o|; scale 0 must give exactly o).",
        ("# Route X: independent scipy brentq inversion of numpy forward form; numpy total "
         "velocity."),
        f"# Route X maximum relative difference from O: {xdiff:.3g}.",
        "# Column error: InvalidInput:<argument> or NoValue; o, scale and k are - there.",
        "# Largest mirror error in units of eps * scale: "
        + ", ".join(f"{k} {v:.3g}" for k, v in worst.items()),
        "\t".join(COLUMNS),
    ]
    fname = "flow_2.tsv" if tname == "f64" else "flow_2_f32.tsv"
    lines = [*head, *("\t".join(row) for row in rows)]
    (OUT / fname).write_text("\n".join(lines) + "\n", encoding="utf-8")
    print(fname, len(rows), "rows", worst)


def main() -> None:
    """Parse the generation date and write both tables."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    OUT.mkdir(parents=True, exist_ok=True)
    build(np.float64, "f64", args.date)
    build(np.float32, "f32", args.date)


if __name__ == "__main__":
    main()
