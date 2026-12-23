"""Fresh oracle points for SVERIF: inputs that are not in tests/fixtures/.

Usage: python3 -I tools/sverif/fresh_points.py [--upstream-src PATH]
Imports tools/oracle/formulas.py and the route O functions of tools/oracle/gen_*.py (read only).
Writes tests/sverif/generated/fresh_points.tsv.
Columns: function, args64 (space separated), o64, o32 (oracle at the args rounded to f32),
k64, k32 (tolerance factors), upstream (route X value or '-'),
rs (largest relative difference of route O, 70 digits, and route S, 120 digits, at args64 and the
f32 args; D2.18). Route S is the `<name>_s` function of formulas.py; the functions of
tools/oracle/gen_*.py have no separate route S, so their route O runs again at 120 digits.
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
from mpmath.ctx_mp_python import _mpf as mpf_type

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
    stub.two_phase = types.ModuleType("fluids.two_phase")
    sys.modules["fluids.two_phase_voidage"] = stub.two_phase_voidage
    sys.modules["fluids.two_phase"] = stub.two_phase

    def absent(name: str) -> object:
        """Stand in for a route X function of the absent package; route X is not called."""
        if name.startswith("__"):
            raise AttributeError(name)
        return lambda *_a, **_k: None

    for m in (stub, stub.two_phase, stub.two_phase_voidage):
        m.__getattr__ = absent



def load(name: str) -> types.ModuleType:
    """Load tools/oracle/<name>.py as a module (its main() is not run)."""
    spec = importlib.util.spec_from_file_location(name, ROOT / "tools" / "oracle" / f"{name}.py")
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


F = load("formulas")
ACC, CHB, DR2, FL2, GRO, VS2 = (
    load(n)
    for n in (
        "gen_acceleration",
        "gen_chisholm_b",
        "gen_drift_2",
        "gen_flow_2",
        "gen_gronnerud",
        "gen_void_slip_2",
    )
)
mp.mp.dps = 70
S_DPS = 120


def chb(name: str) -> object:
    """Route O of a Chisholm B function."""
    return lambda *a: CHB.evaluate(name, list(a), mp.mpf, mp.sqrt)


def quality(*a: mp.mpf) -> mp.mpf:
    """Route O of drift_flux_quality; no value outside [0, 1]."""
    q = FL2.quality_o(list(a))
    if not 0 <= q <= 1:
        raise ValueError(q)
    return q


# Route O of the functions that are not in formulas.py, in the argument order of Rust.
EXTRA = {
    "chisholm_b_coefficient": chb("chisholm_b_coefficient"),
    "chisholm_b_multiplier": chb("chisholm_b_multiplier"),
    "chisholm_b_gradient": chb("chisholm_b_gradient"),
    "gregory_scott_void_fraction": lambda *a: DR2.oracle("gregory_scott_void_fraction", list(a)),
    "nicklin_wilkes_davidson_void_fraction": lambda *a: DR2.oracle(
        "nicklin_wilkes_davidson_void_fraction", list(a)
    ),
    "dix_void_fraction": lambda *a: DR2.oracle("dix_void_fraction", list(a)),
    "rouhani_axelsson_2_void_fraction": lambda *a: DR2.oracle(
        "rouhani_axelsson_2_void_fraction", list(a)
    ),
    "drift_flux_quality": quality,
    "total_superficial_velocity": lambda *a: FL2.velocity_o(list(a)),
    "gronnerud_multiplier": lambda *a: GRO.oracle([*a, 1]),
    "gronnerud_gradient": lambda *a: GRO.oracle([*a[:5], *a[6:], a[5]]),
    "acceleration_pressure_change": lambda *a: ACC.separated(list(a)),
    "homogeneous_acceleration_pressure_change": lambda *a: ACC.homogeneous(
        a[0], a[1], a[2], a[3], a[6]
    ),
    "fauske_void_fraction": VS2.o_fauske,
    "huq_loth_void_fraction": VS2.o_huq_loth,
    "baroczy_void_fraction": VS2.o_baroczy,
}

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
    "chisholm_b_coefficient": "YG",
    "chisholm_b_multiplier": "xpqG",
    "chisholm_b_gradient": "xpqG",
    "gregory_scott_void_fraction": "xP",
    "nicklin_wilkes_davidson_void_fraction": "xPGdg",
    "dix_void_fraction": "xPSGg",
    "rouhani_axelsson_2_void_fraction": "xPSGdg",
    "drift_flux_quality": "aPGcv",
    "total_superficial_velocity": "xPG",
    "gronnerud_multiplier": "xPGdg",
    "gronnerud_gradient": "xPpGdg",
    "acceleration_pressure_change": "GuuPwwP",
    "homogeneous_acceleration_pressure_change": "GuPwP",
    "fauske_void_fraction": "xP",
    "huq_loth_void_fraction": "xP",
    "baroczy_void_fraction": "xP",
}
KF = {
    "lockhart_martinelli_xtt": (32, 64),
    "lockhart_martinelli_void_fraction": (32, 128),
    "friedel_multiplier": (32, 32),
    "rouhani_axelsson_void_fraction": (32, 32),
}


# 20 rows per function: 16 inside the range and 2 near each end of a quality or void fraction.
MODES = ["main"] * 3 + ["lo", "hi"] + ["main"] * 7 + ["lo", "hi"] + ["main"] * 6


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
        "Y": lambda: 1 + 59 * u(),
        "u": lambda: 0.02 + 0.38 * u(),
        "w": lambda: 0.6 + 0.35 * u(),
        "n": lambda: [-0.8, -0.3, 0.2, 0.7, 1.0][int(rng.integers(5))],
    }[kind]()


def build(name: str, kinds: str, rng: np.random.Generator, mode: str) -> list[float]:
    """Draw all inputs of one function."""
    a = []
    for k in kinds:
        v = draw(rng, k, mode)
        a += v if k == "P" else [v]
    # dp_liquid and dp_gas are drawn in either order: at dp_gas < dp_liquid the MSH and Chisholm B
    # values can pass near zero, and tests/sverif.rs applies the absolute-plus-relative bound of
    # spec/gradient.yaml and spec/chisholm_b.yaml there (finding F5, D2.17).
    if name == "equilibrium_quality":
        a[0] = a[1] + (a[2] - a[1]) * (0.1 + 0.8 * float(rng.random()))
    if name.endswith("acceleration_pressure_change"):
        a[-4:] = a[3:7] if name.startswith("acc") else a[2:6]
    return a


def oracle(name: str, args: list[float]) -> str | None:
    """Return the oracle value with 17 digits, or None where the relation has no value."""
    try:
        fn = EXTRA.get(name) or getattr(F, name)
        return mp.nstr(fn(*[mp.mpf(z) for z in args]), 17)
    except (F.NoValueError, ZeroDivisionError, ValueError):
        return None


def route_s(name: str, args: list[float]) -> mpf_type:
    """Return route S: the 120-digit value, rounded to the working digits."""
    z = [mp.mpf(v) for v in args]
    fn = getattr(F, f"{name}_s", None)
    if fn is not None:
        return fn(*z)
    with mp.workdps(S_DPS):
        v = EXTRA[name](*z)
    return +v


def os_diff(name: str, args: list[float]) -> mpf_type:
    """Return the relative difference of route O and route S at the inputs."""
    o = (EXTRA.get(name) or getattr(F, name))(*[mp.mpf(v) for v in args])
    s = route_s(name, args)
    return abs(o - s) / abs(s) if s != 0 else abs(o)


def upstream(name: str, args: list[float]) -> str:
    """Return the route X value (fluids and numpy in float64), or '-' when fluids is absent."""
    if UPSTREAM is None or not hasattr(F, f"{name}_s"):
        return "-"
    try:
        v = F.x_fluids(name, *args)
    except (TypeError, ValueError, ZeroDivisionError, AttributeError):
        return "-"
    return "-" if v is None else repr(float(v))


def f32(v: float) -> float:
    """Round to the nearest f32."""
    return float(np.float32(v))


def key(name: str, args: list[float]) -> tuple[str, tuple[float, ...]]:
    """Return the comparison key of a row."""
    return (name, tuple(args))


def fixture_keys() -> set[tuple[str, tuple[float, ...]]]:
    """Return the keys of the rows of tests/fixtures/values*.tsv."""
    keys = set()
    paths = [
        *(ROOT / "tests" / "fixtures").glob("values*.tsv"),
        *(ROOT / "tests" / "data").glob("*.tsv"),
    ]
    for p in sorted(paths):
        if p.name == "uncertain_reference.tsv":
            continue  # tests/uncertain.rs replays it; its rows are not plain results
        for line in p.read_text().splitlines():
            if line.startswith(("#", "function")):
                continue
            c = line.split("\t")
            if len(c) > 2:
                with contextlib.suppress(ValueError):
                    keys.add(key(c[0], [float(z) for z in c[1].split(" ")]))
    return keys


def edge_points() -> list[tuple[str, str, list[float]]]:
    """Return the edge rows (tag, function, args) of D3.13 and D3.16.

    D3.13: Friedel at mu_g = mu_l and at mu_g = mu_l (1 - 1e-6). D3.16: the Chisholm B
    coefficient at each Gamma band edge (9.5, 28) and one f64 step on each side, and the
    Chisholm B gradient across each edge (Gamma = sqrt(dp_gas_only / dp_liquid_only), with
    dp_gas_only = edge^2 (1 + e) for e in -1e-9, 0, 1e-9) at a mass flux in each G band.
    """
    pts: list[tuple[str, str, list[float]]] = []
    for x in (0.05, 0.4, 0.9):
        for flux in (200.0, 1500.0):
            rest = [0.059, flux, 0.02, 0.02, 0.018, 9.81]
            pts += [
                ("d3_13", "friedel_multiplier", [x, 958.0, 0.6, 2.8e-4, mu_gas, *rest])
                for mu_gas in (2.8e-4, 2.8e-4 * (1 - 1e-6))
            ]
    for edge in (9.5, 28.0):
        for flux in (300.0, 1000.0, 2500.0):
            gammas = (float(np.nextafter(edge, 0)), edge, float(np.nextafter(edge, 99)))
            pts += [("d3_16", "chisholm_b_coefficient", [g, flux]) for g in gammas]
            pts += [
                ("d3_16", "chisholm_b_gradient", [0.3, 1.0, edge * edge * (1 + e), flux])
                for e in (-1e-9, 0.0, 1e-9)
            ]
    return pts


def main() -> None:
    """Write the file."""
    rng = np.random.default_rng(20261207)
    fx = fixture_keys()
    fx |= {key(n, [f32(v) for v in a]) for n, a in fx for a in [list(a)]}
    modes = MODES.copy()
    date = dt.datetime.now(tz=dt.UTC).date().isoformat()
    out = [
        (
            f"# generator: tools/sverif/fresh_points.py {date} mpmath {mp.__version__}"
            f" upstream {UPSTREAM or 'none'}"
        ),
        "function\targs\to64\to32\tk64\tk32\tupstream\trs",
    ]
    for name, kinds in FUNCS.items():
        n = 0
        while n < len(modes):
            a = build(name, kinds, rng, modes[n])
            a32 = [f32(v) for v in a]
            if key(name, a) in fx or key(name, a32) in fx:
                continue
            r64, r32 = oracle(name, a), oracle(name, a32)
            if r64 is None or r32 is None:
                modes[n] = "main"
                continue
            o64: str = str(r64)
            o32: str = str(r32)
            k64, k32 = KF.get(name, (16, 16))
            rs: str = str(mp.nstr(max(os_diff(name, a), os_diff(name, a32)), 3))
            cols: list[str] = [name, " ".join(repr(v) for v in a), o64, o32, str(k64), str(k32)]
            out.append("\t".join([*cols, upstream(name, a), rs]))
            n += 1
        modes = MODES.copy()
    for tag, name, a in edge_points():
        a32 = [f32(v) for v in a]
        e64, e32 = oracle(name, a), oracle(name, a32)
        if e64 is None or e32 is None:
            msg = f"edge point without a value: {name} {a}"
            raise SystemExit(msg)
        k64, k32 = KF.get(name, (16, 16))
        rs = str(mp.nstr(max(os_diff(name, a), os_diff(name, a32)), 3))
        cols = [f"{tag}:{name}", " ".join(repr(v) for v in a), e64, e32, str(k64), str(k32)]
        out.append("\t".join([*cols, "-", rs]))
    path = ROOT / "tests" / "sverif" / "generated" / "fresh_points.tsv"
    path.write_text("\n".join(out) + "\n")
    print(f"wrote {len(out) - 2} rows")


main()
