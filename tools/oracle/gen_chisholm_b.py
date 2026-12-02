"""Generate Chisholm B data: O at 70 digits, numpy bounds, fluids calls for X.

Run from the root: nice -n 10 <oracle-python> -I tools/oracle/gen_chisholm_b.py --date YYYY-MM-DD.
No fluids source is read. Equal viscosities give equal single-phase friction factors;
densities set Gamma while one_phase_dP and Chisholm use the same mass flow and diameter.
"""

import argparse
import pathlib
import platform
from collections.abc import Callable
from importlib import import_module
from typing import Any

import numpy as np

# Oracle-only packages are loaded at runtime in the dedicated oracle environment.
fluids = import_module("fluids")
mp = import_module("mpmath")
two_phase = import_module("fluids.two_phase")

# Both mpmath arbitrary-precision and numpy fixed-precision scalars use this interface.
N = Any
Cast = Callable[[float | str], N]
Root = Callable[[N], N]
ROOT = pathlib.Path(__file__).resolve().parents[2]
NAMES = ["chisholm_b_coefficient", "chisholm_b_multiplier", "chisholm_b_gradient"]
BANDS = [(2, 100), (9.5, 500), (9.5, 501), (2, 1899), (2, 1900),
         (10, 600), (10, 601), (28, 600), (28, 601), (28.01, 100),
         (60, 5000), (2, 5000), (9.49, 600), (9.51, 600), (27.99, 600)]


def evaluate(name: str, a: list[N], cast: Cast, sqrt: Root) -> N:
    """Evaluate the quoted form independently of the Rust crate (Gamma = 28 middle band)."""
    gamma, flux = a if name == NAMES[0] else (sqrt(a[2]) / sqrt(a[1]), a[3])
    if gamma <= cast(9.5):
        if flux <= cast(500):
            b = cast("4.8")
        else:
            b = cast(2400) / flux if flux < cast(1900) else cast(55) / sqrt(flux)
    elif gamma <= cast(28):
        b = cast(520) / gamma / sqrt(flux) if flux <= cast(600) else cast(21) / gamma
    else:
        b = cast(15000) / gamma / gamma / sqrt(flux)
    if name == NAMES[0]:
        return b
    x, liquid, _gas, _flux = a
    result = cast(1) + (gamma * gamma - cast(1)) * (
        b * (x * (cast(1) - x)) ** cast(0.875) + x ** cast(1.75))
    return result * liquid if name == NAMES[2] else result


def external(gamma: float, flux: float, x: float) -> tuple[float, float, float]:
    """Return gradients and route X using fluids calls, never its source."""
    diameter, viscosity, density = 0.05, 0.001, 1000.0
    area = 0.25 * np.pi * diameter * diameter
    mass = flux * area
    if mass / area != flux:
        mass = float(np.nextafter(mass, 0 if mass / area > flux else np.inf))
    if mass / area != flux:
        msg = f"cannot construct exact external G = {flux}"
        raise SystemExit(msg)
    gas_density = density / gamma**2
    liquid = fluids.one_phase_dP(mass, density, viscosity, diameter)
    gas = fluids.one_phase_dP(mass, gas_density, viscosity, diameter)
    # Search neighboring densities: rounded gradients can skip the exact boundary.
    if gamma in (9.5, 28):
        candidates = [gas_density]
        for direction in (0, np.inf):
            candidate = gas_density
            for _ in range(16):
                candidate = float(np.nextafter(candidate, direction))
                candidates.append(candidate)
        for candidate in candidates:
            gas = fluids.one_phase_dP(mass, candidate, viscosity, diameter)
            if np.sqrt(gas / liquid) == gamma:
                gas_density = candidate
                break
        else:
            msg = f"cannot construct exact external Gamma = {gamma}, G = {flux}"
            raise SystemExit(msg)
    gradient = two_phase.Chisholm(mass, x, density, gas_density, viscosity, viscosity, diameter)
    return liquid, gas, gradient


def values(name: str, dt: type) -> tuple[list[list[str]], float, N]:
    """Make value rows and derive k from the mirror's largest error."""
    rows, worst, difference = [], 0.0, mp.mpf(0)
    for i, (gamma, flux) in enumerate(BANDS):
        x = [0, 1, 0.3, 0.01, 0.9][i % 5]
        a = [gamma, flux] if name == NAMES[0] else [x, 1, gamma**2, flux]
        ar = [float(dt(z)) for z in a]
        oracle = evaluate(name, [mp.mpf(z) for z in ar], mp.mpf, mp.sqrt)
        mirror = evaluate(name, [dt(z) for z in ar], dt, np.sqrt)
        if not np.isfinite(mirror):
            msg = f"nonfinite mirror: {name} {ar}"
            raise SystemExit(msg)
        worst = max(worst, float(abs(mp.mpf(float(mirror)) - oracle)
                                 / (float(np.finfo(dt).eps) * abs(oracle))))
        # Route X is at the rounded arguments: choose densities to reproduce their ratio.
        g, rounded_flux = ar if name == NAMES[0] else [float(mp.sqrt(ar[2] / ar[1])), ar[3]]
        quality = 0.3 if name == NAMES[0] else ar[0]
        lo, go, grad = external(g, rounded_flux, quality)
        if name == NAMES[0]:
            xv = ((grad / lo - 1) / (go / lo - 1) - quality**1.75) / (
                quality * (1 - quality))**0.875
        else:
            xv = grad / lo * (ar[1] if name == NAMES[2] else 1)
        diff = abs(mp.mpf(float(xv)) - oracle) / abs(oracle)
        if diff > mp.mpf("1e-9"):
            msg = f"route X mismatch: {name} {ar}: oracle {oracle}, fluids {xv}"
            raise SystemExit(msg)
        difference = max(difference, diff)
        rows.append([name, " ".join(map(repr, ar)), "-", repr(float(oracle)),
                     mp.nstr(oracle, 40), repr(float(abs(oracle))), "", repr(float(xv)), "-"])
    k = 16
    while k < 4 * worst:
        k *= 2
    for row in rows:
        row[6] = str(k)
    return rows, worst, difference


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    results = []
    with mp.workdps(70):
        for suffix, dt in (("", np.float64), ("_f32", np.float32)):
            rows, errors, differences = [], {}, []
            for name in NAMES:
                good, errors[name], diff = values(name, dt)
                rows.extend(good)
                differences.append(diff)
                names = ["gamma", "mass_flux"] if name == NAMES[0] else [
                    "x", "dp_liquid_only", "dp_gas_only", "mass_flux"]
                base = [2.0, 500.0] if name == NAMES[0] else [0.3, 100, 400, 500]
                for i, arg in enumerate(names):
                    bad = [-0.1, 1.1, float("nan"), float("inf")] if arg == "x" else [
                        0, -1, float("nan"), float("inf")]
                    for invalid in bad:
                        a = base.copy()
                        a[i] = invalid
                        rows.append([name, " ".join(repr(float(dt(z))) for z in a),
                                     f"InvalidInput:{arg}", *["-"] * 6])
            head = [
                ("# generator: tools/oracle/gen_chisholm_b.py 1.0; "
                 f"python {platform.python_version()}; mpmath {mp.__version__}; "
                 f"numpy {np.__version__}; fluids {fluids.__version__}; date {args.date}"),
                (f"# type {dt.__name__}; mpmath 70 digits; args in signature order; "
                 "Gamma = 28 middle band."),
                ("# O: |y-o| <= k eps scale; scale = |o|; "
                 "k power of two >= max(16, 4 mirror error)."),
                ("# X: fluids; |y-x| <= k eps scale + |x-o|; "
                 f"max relative difference {max(differences)}."),
                f"# Largest mirror errors in eps scale: {errors}",
                "# error: InvalidInput:<name>; mono unused; B monotonicity checked in Rust.",
                "function\targs\terror\to\to_dec\tscale\tk\tx\tmono",
            ]
            content = "\n".join([*head, *("\t".join(row) for row in rows)]) + "\n"
            results.append((suffix, content))
    for suffix, content in results:
        (ROOT / "tests" / "data" / f"chisholm_b{suffix}.tsv").write_text(content, encoding="utf-8")
        print(f"chisholm_b{suffix}.tsv generated")
