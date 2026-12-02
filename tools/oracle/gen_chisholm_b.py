"""Generate Chisholm B data: mpmath O, numpy mirror, and fluids calls X.

Run from the repository root with --date YYYY-MM-DD. No upstream source is read.
"""

import argparse
import importlib
import pathlib
import platform

import numpy as np

fluids = importlib.import_module("fluids")
mp = importlib.import_module("mpmath")
Number = mp.mpf | np.floating
ROOT = pathlib.Path(__file__).resolve().parents[2]
NAMES = ["chisholm_b_coefficient", "chisholm_b_multiplier", "chisholm_b_gradient"]
BANDS = [(2, 100), (9.5, 500), (9.5, 501), (2, 1899), (2, 1900),
         (2, 5000), (10, 100), (10, 600), (10, 601), (27, 5000),
         (28, 100), (28, 600), (60, 5000), (9.49, 600), (9.51, 600)]


def coefficient(gamma: Number, flux: Number, cast: type) -> Number:
    """Quoted piecewise B, independently evaluated in each numeric type."""
    if gamma <= cast(9.5):
        if flux <= cast(500):
            return cast(4.8)
        return cast(2400) / flux if flux < cast(1900) else cast(55) / flux**cast(0.5)
    if gamma < cast(28):
        return cast(520) / (gamma * flux**cast(0.5)) if flux <= cast(600) else cast(21) / gamma
    return cast(15000) / (gamma * gamma * flux**cast(0.5))


def evaluate(name: str, args: list[float], cast: type) -> Number:
    """Evaluate O or the numpy mirror, without calling the Rust library."""
    a = [cast(v) for v in args]
    if name == NAMES[0]:
        return coefficient(a[0], a[1], cast)
    x, liquid, gas, flux = a
    gamma = gas**cast(0.5) / liquid**cast(0.5)
    b = coefficient(gamma, flux, cast)
    phi = cast(1) + (gamma * gamma - cast(1)) * (
        b * (x * (cast(1) - x))**cast(0.875) + x**cast(1.75))
    return phi * liquid if name == NAMES[2] else phi


def physical(gamma: float, flux: float) -> tuple[float, float, dict]:
    """Single-phase drops at the same mass rate and diameter as fluids Chisholm."""
    diameter = 0.05
    mass = flux * (np.pi * diameter * diameter / 4)
    rho_liquid = 3.0 if gamma == 28 else gamma**2
    kw = {"m": mass, "rhol": rho_liquid, "rhog": rho_liquid / gamma**2,
          "mul": 1e-5, "mug": 1e-5, "D": diameter}
    liquid = fluids.one_phase_dP(mass, kw["rhol"], kw["mul"], diameter)
    gas = fluids.one_phase_dP(mass, kw["rhog"], kw["mug"], diameter)
    return liquid, gas, kw


def values(name: str) -> list[tuple[list[float], float]]:
    """Return inputs and independent fluids outputs, including each breakpoint."""
    rows = []
    for i, (gamma, flux) in enumerate(BANDS):
        liquid, gas, kw = physical(gamma, flux)
        x = [0.0, 1.0, 1e-6, 0.1, 0.5, 0.9][i % 6]
        if name == NAMES[0]:
            x = 0.5
            actual_gamma = gas**0.5 / liquid**0.5
            phi = fluids.Chisholm(x=x, **kw) / liquid
            b = ((phi - 1) / (actual_gamma**2 - 1) - x**1.75) / (x * (1 - x))**0.875
            rows.append(([actual_gamma, float(flux)], b))
        else:
            drop = fluids.Chisholm(x=x, **kw)
            output = drop if name == NAMES[2] else drop / liquid
            rows.append(([x, liquid, gas, float(flux)], output))
    return rows


def make(dt: type, date: str) -> str:
    """Build one precision's table; stop on every route X mismatch above 1e-9."""
    lines, summary = [], []
    for name in NAMES:
        rows, worst = [], 0.0
        for args, reference in values(name):
            # O and the mirror use the exact inputs rounded to the file precision.
            rounded = [float(dt(v)) for v in args]
            oracle = evaluate(name, rounded, mp.mpf)
            x_oracle = evaluate(name, args, mp.mpf)
            if abs(mp.mpf(reference) - x_oracle) > mp.mpf("1e-9") * abs(x_oracle):
                msg = f"{name} {args}: fluids {reference} disagrees with oracle {x_oracle}"
                raise SystemExit(msg)
            mirror = evaluate(name, rounded, dt)
            scale = mp.mpf(float(np.finfo(dt).eps)) * abs(oracle)
            err = abs(mp.mpf(float(mirror)) - oracle) / scale
            worst = max(worst, float(err))
            rows.append([name, " ".join(map(repr, rounded)), "-", repr(float(oracle)),
                         mp.nstr(oracle, 40), repr(float(abs(oracle))), "", repr(reference), "-"])
        k = 1
        while k < max(1, 4 * worst):
            k *= 2
        for row in rows:
            row[6] = str(k)
            lines.append("\t".join(row))
        summary.append(f"{name} {worst:.3g}")
        defaults = [2.0, 100.0] if name == NAMES[0] else [0.5, 1.0, 4.0, 100.0]
        names = ["gamma", "mass_flux"] if name == NAMES[0] else [
            "x", "dp_liquid_only", "dp_gas_only", "mass_flux"]
        for i, arg in enumerate(names):
            bad = [-0.1, 1.1, float("nan"), float("inf")] if arg == "x" else [
                0.0, -1.0, float("nan"), float("inf")]
            for value in bad:
                a = defaults.copy()
                a[i] = value
                fields = [name, " ".join(map(repr, a)), f"InvalidInput:{arg}", *["-"] * 6]
                lines.append("\t".join(fields))
    header = [
        (f"# generator: tools/oracle/gen_chisholm_b.py 1.0; python {platform.python_version()}; "
        f"mpmath {mp.__version__}; numpy {np.__version__}; "
         f"fluids {fluids.__version__}; date {date}"),
        (f"# type: {dt.__name__}; O mpmath 70 digits; scale = |o|; "
         "k is a power of 2 >= 4 mirror errors."),
        "# O: |y-o| <= k eps scale. X: |y-x| <= k eps scale + |x-o|; fluids checked to 1e-9.",
        "# args in signature order; errors InvalidInput:<argument>; mono unused.",
        "# Largest mirror errors / (eps scale): " + ", ".join(summary),
        "function\targs\terror\to\to_dec\tscale\tk\tx\tmono",
    ]
    return "\n".join([*header, *lines]) + "\n"


def main() -> None:
    """Write both tables only after both comparisons succeed."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    with mp.workdps(70):
        tables = [make(dt, args.date) for dt in (np.float64, np.float32)]
    for suffix, table in zip(("", "_f32"), tables, strict=True):
        (ROOT / "tests" / "data" / f"chisholm_b{suffix}.tsv").write_text(table, encoding="utf-8")


if __name__ == "__main__":
    main()
