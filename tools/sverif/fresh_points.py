"""Fresh oracle points for SVERIF: inputs that are not in tests/fixtures/.

Usage: python3 -I tools/sverif/fresh_points.py [--upstream-src PATH]
Imports tools/oracle/formulas.py (read only). Writes tests/sverif/generated/fresh_points.tsv.
Columns: function, args64 (space separated), o64, o32 (oracle at the args rounded to f32),
k64, k32 (tolerance factors), upstream (route X value or '-').
"""

import argparse
import contextlib
import datetime as dt
import importlib.util
import pathlib
import sys
import types

import mpmath as mp
import numpy as np

ROOT = pathlib.Path(__file__).resolve().parents[2]
ap = argparse.ArgumentParser()
ap.add_argument("--upstream-src", default=None)
OPT = ap.parse_args()
if OPT.upstream_src:
    sys.path.insert(0, OPT.upstream_src)
try:
    import fluids

    UPSTREAM = fluids.__version__
except ImportError:
    UPSTREAM = None
    stub = types.ModuleType("fluids")
    stub.two_phase_voidage = types.ModuleType("fluids.two_phase_voidage")
    sys.modules["fluids"] = stub
    sys.modules["fluids.two_phase_voidage"] = stub.two_phase_voidage


spec = importlib.util.spec_from_file_location("formulas", ROOT / "tools" / "oracle" / "formulas.py")
F = importlib.util.module_from_spec(spec)
spec.loader.exec_module(F)

# kinds in the order of the Rust signature; P = four numbers (Phases)
FUNCS = {
    "homogeneous_void_fraction": "xP",
    "homogeneous_density": "xP",
    "mcadams_viscosity": "xP",
    "lockhart_martinelli_xtt": "xP",
    "slip_void_fraction": "xPs",
    "zivi_void_fraction": "xP",
    "chisholm_void_fraction": "xP",
    "smith_void_fraction": "xP",
    "armand_void_fraction": "xP",
    "lockhart_martinelli_void_fraction": "xP",
    "drift_flux_void_fraction": "xPGcv",
    "rouhani_axelsson_void_fraction": "xPSGg",
    "martinelli_parameter": "pq",
    "chisholm_liquid_multiplier": "mC",
    "chisholm_gas_multiplier": "mC",
    "lockhart_martinelli_gradient": "pqC",
    "friedel_multiplier": "xPSGdffg",
    "two_phase_froude_number": "GRdg",
    "two_phase_weber_number": "GRdS",
    "friction_gradient": "fGdR",
    "muller_steinhagen_heck_gradient": "xpq",
    "void_weighted_density": "aP",
    "momentum_density": "xaP",
    "hydrostatic_gradient": "aPgn",
    "gas_velocity": "xaPG",
    "liquid_velocity": "xaPG",
    "superficial_gas_velocity": "xPG",
    "superficial_liquid_velocity": "xPG",
    "equilibrium_quality": "hLH",
    "slip_quality": "aPs",
    "slip_ratio": "xaP",
}
KF = {
    "lockhart_martinelli_xtt": (32, 64),
    "lockhart_martinelli_void_fraction": (32, 128),
    "friedel_multiplier": (32, 32),
    "rouhani_axelsson_void_fraction": (32, 32),
}


def draw(rng: np.random.Generator, kind: str, mode: str) -> float | list[float]:
    """Draw one input of the kind `kind`; `mode` is main, lo or hi."""
    u = rng.random
    if kind == "x":
        return {"lo": 1e-4 * (0.1 + u()), "hi": 1 - 1e-4 * (0.1 + u())}.get(mode, 0.02 + 0.9 * u())
    if kind == "a":
        return {"lo": 1e-4 * (0.1 + u()), "hi": 1 - 1e-4 * (0.1 + u())}.get(mode, 0.02 + 0.95 * u())
    if kind == "P":
        return [700 + 500 * u(), 0.3 + 30 * u(), 1e-4 + 9e-4 * u(), 8e-6 + 2.2e-5 * u()]
    return {
        "s": lambda: 0.2 + 8 * u(),
        "G": lambda: 50 + 2000 * u(),
        "c": lambda: 1.0 + 0.3 * u(),
        "v": lambda: 0.05 + 0.4 * u(),
        "S": lambda: 0.01 + 0.08 * u(),
        "g": lambda: 9.5 + 0.6 * u(),
        "p": lambda: 10 ** (-2 + 6 * u()),
        "q": lambda: 10 ** (-2 + 6 * u()),
        "m": lambda: 10 ** (-2 + 4 * u()),
        "C": lambda: [5, 10, 12, 20][int(rng.integers(4))],
        "d": lambda: 0.005 + 0.1 * u(),
        "f": lambda: 0.01 + 0.04 * u(),
        "R": lambda: 1 + 900 * u(),
        "h": lambda: 2.0e5 + 3e5 * u(),
        "L": lambda: 1.0e5 + 0.9e5 * u(),
        "H": lambda: 2.6e6 + 1e5 * u(),
        "n": lambda: [-0.8, -0.3, 0.2, 0.7, 1.0][int(rng.integers(5))],
    }[kind]()


def build(name: str, kinds: str, rng: np.random.Generator, mode: str) -> list[float]:
    """Draw all inputs of one function."""
    a = []
    for k in kinds:
        v = draw(rng, k, mode)
        a += v if k == "P" else [v]
    if name == "equilibrium_quality":
        a[0] = a[1] + (a[2] - a[1]) * (0.1 + 0.8 * float(rng.random()))
    return a


def oracle(name: str, args: list[float]) -> str | None:
    """Return the oracle value with 17 digits, or None where the relation has no value."""
    try:
        return mp.nstr(getattr(F, name)(*[mp.mpf(z) for z in args]), 17)
    except (F.NoValueError, ZeroDivisionError, ValueError):
        return None


def f32(v: float) -> float:
    """Round to the nearest f32."""
    return float(np.float32(v))


def key(name: str, args: list[float]) -> tuple[str, tuple[float, ...]]:
    """Return the comparison key of a row."""
    return (name, tuple(args))


def fixture_keys() -> set[tuple[str, tuple[float, ...]]]:
    """Return the keys of the rows of tests/fixtures/values*.tsv."""
    keys = set()
    for p in sorted((ROOT / "tests" / "fixtures").glob("values*.tsv")):
        for line in p.read_text().splitlines():
            if line.startswith(("#", "function")):
                continue
            c = line.split("\t")
            if len(c) > 2:
                with contextlib.suppress(ValueError):
                    keys.add(key(c[0], [float(z) for z in c[1].split(" ")]))
    return keys


def main() -> None:
    """Write the file."""
    rng = np.random.default_rng(20261206)
    fx = fixture_keys()
    fx |= {key(n, [f32(v) for v in a]) for n, a in fx for a in [list(a)]}
    modes = ["main", "main", "main", "lo", "hi", "main"]
    date = dt.datetime.now(tz=dt.UTC).date().isoformat()
    out = [
        (
            f"# generator: tools/sverif/fresh_points.py {date} mpmath {mp.__version__}"
            f" upstream {UPSTREAM or 'none'}"
        ),
        "function\targs\to64\to32\tk64\tk32\tupstream",
    ]
    for name, kinds in FUNCS.items():
        n = 0
        while n < len(modes):
            a = build(name, kinds, rng, modes[n])
            a32 = [f32(v) for v in a]
            if key(name, a) in fx or key(name, a32) in fx:
                continue
            o64, o32 = oracle(name, a), oracle(name, a32)
            if o64 is None or o32 is None:
                modes[n] = "main"
                continue
            k64, k32 = KF.get(name, (16, 16))
            out.append(
                "\t".join([name, " ".join(repr(v) for v in a), o64, o32, str(k64), str(k32), "-"])
            )
            n += 1
        modes = ["main", "main", "main", "lo", "hi", "main"]
    path = ROOT / "tests" / "sverif" / "generated" / "fresh_points.tsv"
    path.write_text("\n".join(out) + "\n")
    print(f"wrote {len(out) - 2} rows")


main()
