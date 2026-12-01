"""Write the fixtures of ricemath-fluid-twophase and their MANIFEST.

Run from the repository root with the oracle Python (mpmath, numpy, fluids):

    nice -n 10 <python> -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD

Writes tests/fixtures/values.tsv, tests/fixtures/values_f32.tsv and tests/fixtures/MANIFEST.
Stops (exit 1) when routes O and S differ, when the float mirror of a stated method gives no
finite value where the oracle has a finite value, or when a row cannot be computed.
"""

import argparse
import hashlib
import importlib.util
import itertools
import pathlib
import platform
from collections.abc import Callable
from dataclasses import dataclass, field
from types import ModuleType

import fluids
import mpmath as mp
import numpy as np

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parent.parent
FIX = ROOT / "tests" / "fixtures"
VERSION = "1.0"


def load(name: str) -> ModuleType:
    """Load a sibling module of this script (python -I does not add the script folder)."""
    spec = importlib.util.spec_from_file_location(name, HERE / f"{name}.py")
    if spec is None or spec.loader is None:
        msg = f"cannot load {name}"
        raise SystemExit(msg)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


F = load("formulas")
M = load("mirror")

S_TOL = mp.mpf(10) ** -45
K_FLOOR = 16
COLUMNS = ["function", "args", "error", "o", "o_dec", "scale", "k", "x", "mono"]
NAN, INF = float("nan"), float("inf")
G0 = 9.80665
BAD = {"finite": [NAN, INF, -INF], "ge0": [-1.0, NAN, INF], "gt0": [0.0, -1.0, NAN, INF],
       "unit": [-0.1, 1.1, NAN], "open01": [0.0, 1.0, NAN], "ge1": [0.5, NAN, INF],
       "sine": [-1.5, 1.5, NAN]}
PH = ["rho_liquid", "rho_gas", "mu_liquid", "mu_gas"]
PR = ["gt0"] * 4

# Phase sets: water and steam at 1 bar, R134a near 10 C, water and air, water and steam
# at 150 bar (rounded property values; the crate takes properties as inputs).
FL = [(958.35, 0.5975, 2.82e-4, 1.227e-5), (1260.0, 20.2, 2.4e-4, 1.1e-5),
      (998.0, 1.2, 1.0e-3, 1.8e-5), (603.5, 96.7, 6.8e-5, 2.3e-5)]
SIGMA = [0.0589, 0.0087, 0.072, 0.0035]
XQ = [0.0, 1e-30, 1e-12, 1e-6, 1e-3, 0.01, 0.05, 0.1, 0.25, 0.5, 0.75, 0.9, 0.99, 1 - 1e-6,
      1.0]
AQ = [0.0, 1e-6, 0.1, 0.5, 0.9, 1 - 1e-6, 1.0]
XM = [1e-30, 1e-10, 1e-3, 0.01, 0.1, 0.5, 1.0, 2.0, 10.0, 100.0, 1e5, 1e10, 1e30]
DP = [0.0, 1e-30, 1e-3, 1.0, 100.0, 1e4, 1e30]


@dataclass
class Fn:
    """The definition of one public function of the plan."""

    args: list[str]
    rules: list[str]
    o: Callable[..., mp.mpf]
    s: Callable[..., mp.mpf]
    m: Callable[..., np.floating]
    scale: Callable[..., mp.mpf] | None = None
    phases_at: int | None = None
    extra: list[tuple[int, int, str]] = field(default_factory=list)


def quality_scale(h: mp.mpf, hl: mp.mpf, hg: mp.mpf) -> mp.mpf:
    """Return the scale of the quality: |o| plus the rounding of the two differences."""
    o = F.equilibrium_quality(h, hl, hg)
    return abs(o) + (abs(h) + abs(hl) + abs(o) * (abs(hg) + abs(hl))) / (hg - hl)


def ph(name: str, before: list[str], rules: list[str], after: list[str] | None = None,
       after_rules: list[str] | None = None) -> Fn:
    """Return the definition of a function with a Phases argument after `before`."""
    return Fn([*before, *PH, *(after or [])], [*rules, *PR, *(after_rules or [])],
              getattr(F, name), getattr(F, f"{name}_s"), M.MIRRORS[name],
              phases_at=len(before))


def plain(name: str, args: list[str], rules: list[str]) -> Fn:
    """Return the definition of a function without a Phases argument."""
    return Fn(args, rules, getattr(F, name), getattr(F, f"{name}_s"), M.MIRRORS[name])


X1 = (["x"], ["unit"])
FUNCS: dict[str, Fn] = {
    "homogeneous_void_fraction": ph("homogeneous_void_fraction", *X1),
    "homogeneous_density": ph("homogeneous_density", *X1),
    "mcadams_viscosity": ph("mcadams_viscosity", *X1),
    "lockhart_martinelli_xtt": ph("lockhart_martinelli_xtt", *X1),
    "slip_void_fraction": ph("slip_void_fraction", *X1, ["slip"], ["gt0"]),
    "zivi_void_fraction": ph("zivi_void_fraction", *X1),
    "chisholm_void_fraction": ph("chisholm_void_fraction", *X1),
    "smith_void_fraction": ph("smith_void_fraction", *X1),
    "armand_void_fraction": ph("armand_void_fraction", *X1),
    "lockhart_martinelli_void_fraction": ph("lockhart_martinelli_void_fraction", *X1),
    "drift_flux_void_fraction": ph("drift_flux_void_fraction", *X1,
                                   ["mass_flux", "c0", "drift_velocity"],
                                   ["gt0", "ge1", "ge0"]),
    "rouhani_axelsson_void_fraction": ph("rouhani_axelsson_void_fraction", *X1,
                                         ["sigma", "mass_flux", "g"], ["gt0"] * 3),
    "martinelli_parameter": plain("martinelli_parameter", ["dp_liquid", "dp_gas"],
                                  ["ge0", "gt0"]),
    "chisholm_liquid_multiplier": plain("chisholm_liquid_multiplier", ["martinelli", "c"],
                                        ["gt0", "ge0"]),
    "chisholm_gas_multiplier": plain("chisholm_gas_multiplier", ["martinelli", "c"],
                                     ["ge0", "ge0"]),
    "lockhart_martinelli_gradient": plain("lockhart_martinelli_gradient",
                                          ["dp_liquid", "dp_gas", "c"], ["ge0"] * 3),
    "friedel_multiplier": ph("friedel_multiplier", *X1,
                             ["sigma", "mass_flux", "diameter", "f_liquid_only", "f_gas_only", "g"],
                             ["gt0"] * 6),
    "two_phase_froude_number": plain("two_phase_froude_number",
                                     ["mass_flux", "density", "diameter", "g"],
                                     ["ge0", "gt0", "gt0", "gt0"]),
    "two_phase_weber_number": plain("two_phase_weber_number",
                                    ["mass_flux", "density", "diameter", "sigma"],
                                    ["ge0", "gt0", "gt0", "gt0"]),
    "friction_gradient": plain("friction_gradient",
                               ["darcy_f", "mass_flux", "diameter", "density"],
                               ["gt0", "ge0", "gt0", "gt0"]),
    "muller_steinhagen_heck_gradient": plain("muller_steinhagen_heck_gradient",
                                             ["x", "dp_liquid_only", "dp_gas_only"],
                                             ["unit", "ge0", "ge0"]),
    "void_weighted_density": ph("void_weighted_density", ["alpha"], ["unit"]),
    "momentum_density": ph("momentum_density", ["x", "alpha"], ["unit", "open01"]),
    "hydrostatic_gradient": ph("hydrostatic_gradient", ["alpha"], ["unit"],
                               ["g", "sin_angle"], ["gt0", "sine"]),
    "gas_velocity": ph("gas_velocity", ["x", "alpha"], ["unit", "open01"], ["mass_flux"],
                       ["ge0"]),
    "liquid_velocity": ph("liquid_velocity", ["x", "alpha"], ["unit", "open01"],
                          ["mass_flux"], ["ge0"]),
    "superficial_gas_velocity": ph("superficial_gas_velocity", *X1, ["mass_flux"], ["ge0"]),
    "superficial_liquid_velocity": ph("superficial_liquid_velocity", *X1, ["mass_flux"],
                                      ["ge0"]),
    "equilibrium_quality": Fn(["enthalpy", "h_liquid", "h_gas"], ["finite"] * 3,
                              F.equilibrium_quality, F.equilibrium_quality_s,
                              M.eq_quality, scale=quality_scale),
    "slip_quality": ph("slip_quality", ["alpha"], ["unit"], ["slip"], ["gt0"]),
    "slip_ratio": ph("slip_ratio", ["x", "alpha"], ["open01", "open01"]),
}
DEFAULTS = {"x": 0.3, "rho_liquid": 958.35, "rho_gas": 0.5975, "mu_liquid": 2.82e-4,
            "mu_gas": 1.227e-5, "slip": 2.0, "mass_flux": 300.0, "c0": 1.1,
            "drift_velocity": 0.2, "sigma": 0.0589, "g": G0, "dp_liquid": 100.0,
            "dp_gas": 400.0, "martinelli": 1.0, "c": 20.0, "diameter": 0.05, "f_liquid_only": 0.02,
            "f_gas_only": 0.025, "density": 50.0, "darcy_f": 0.02, "dp_liquid_only": 100.0,
            "dp_gas_only": 2000.0,
            "alpha": 0.6, "sin_angle": 1.0, "enthalpy": 1.0e6, "h_liquid": 4.19e5,
            "h_gas": 2.676e6}


class Typ:
    """The float type of one fixture file."""

    def __init__(self, dt: type) -> None:
        """Keep the numpy type and its limits."""
        self.dt = dt
        info = np.finfo(dt)
        self.eps = float(info.eps)
        self.max = float(info.max)
        self.tiny = float(info.tiny)
        self.name = "f32" if dt is np.float32 else "f64"

    def r(self, v: float) -> float:
        """Return v rounded to the type, as an exact float64."""
        with np.errstate(all="ignore"):
            return float(self.dt(v))


def rule_ok(rule: str, v: float) -> bool:
    """Return True when v passes the input rule."""
    if not np.isfinite(v):
        return False
    checks = {"finite": True, "ge0": v >= 0, "gt0": v > 0, "unit": 0 <= v <= 1,
              "open01": 0 < v < 1, "ge1": v >= 1, "sine": -1 <= v <= 1}
    return bool(checks[rule])


def relation_error(fn: Fn, ar: list[float]) -> str | None:
    """Return the error of the relations between arguments (Phases, enthalpies), if one."""
    if fn.phases_at is not None:
        rl, rg, ml, mg = ar[fn.phases_at:fn.phases_at + 4]
        if not rg < rl:
            return "InvalidInput:rho_gas"
        if not mg <= ml:
            return "InvalidInput:mu_gas"
    if fn.args == ["enthalpy", "h_liquid", "h_gas"] and not ar[2] > ar[1]:
        return "InvalidInput:h_gas"
    return None


def text(v: float | None) -> str:
    """Return the shortest round-trip text of a float64, or `-`."""
    return "-" if v is None else repr(float(v))


@dataclass
class Gen:
    """The rows of one fixture file."""

    typ: Typ
    rows: list[dict[str, object]] = field(default_factory=list)
    s_diff: mp.mpf = field(default_factory=lambda: mp.mpf(0))
    counts: dict[str, int] = field(default_factory=dict)
    mirror_err: dict[str, float] = field(default_factory=dict)

    def bump(self, key: str) -> None:
        """Count an event for the header."""
        self.counts[key] = self.counts.get(key, 0) + 1

    def add(self, fname: str, args: list[float], **kw: object) -> None:
        """Add one row."""
        self.rows.append({"function": fname, "a": args, "error": kw.get("error", "-"),
                          "o": kw.get("o"), "scale": kw.get("scale"), "k": None,
                          "x": kw.get("x"), "mono": "-"})

    def bad_rows(self, fname: str) -> None:
        """Add the InvalidInput rows: each argument in order, the others at their defaults."""
        fn = FUNCS[fname]
        defaults = [self.typ.r(DEFAULTS[a]) for a in fn.args]
        for i, (an, rule) in enumerate(zip(fn.args, fn.rules, strict=True)):
            for bv in BAD[rule]:
                a = list(defaults)
                a[i] = bv
                self.add(fname, a, error=f"InvalidInput:{an}")
        if fn.phases_at is not None:
            a = list(defaults)
            a[fn.phases_at + 1] = a[fn.phases_at]
            self.add(fname, a, error="InvalidInput:rho_gas")
            a = list(defaults)
            a[fn.phases_at + 3] = 2 * a[fn.phases_at + 2]
            self.add(fname, a, error="InvalidInput:mu_gas")
        if fname == "equilibrium_quality":
            self.add(fname, [defaults[0], defaults[1], defaults[1]], error="InvalidInput:h_gas")

    def outcome(self, fname: str, ar: list[float]) -> str | mp.mpf | None:
        """Return the error text, the oracle value, or None (no row) at rounded inputs."""
        fn = FUNCS[fname]
        for an, rule, v in zip(fn.args, fn.rules, ar, strict=True):
            if not rule_ok(rule, v):
                return f"InvalidInput:{an}"
        rel = relation_error(fn, ar)
        if rel is not None:
            return rel
        try:
            o = fn.o(*[mp.mpf(v) for v in ar])
        except F.NoValueError:
            return "NoValue"
        if abs(o) > self.typ.max:
            return "NoValue"
        if o != 0 and abs(o) < self.typ.tiny:
            self.bump("below the smallest normal value (not written)")
            return None
        return o

    def row(self, fname: str, args: list[float], x_value: float | None = None) -> None:
        """Add one value or error row at the inputs rounded to the type."""
        ar = [self.typ.r(v) for v in args]
        o = self.outcome(fname, ar)
        if o is None:
            return
        if isinstance(o, str):
            self.add(fname, ar, error=o)
            return
        fn = FUNCS[fname]
        am = [mp.mpf(v) for v in ar]
        sc = abs(o) if fn.scale is None else fn.scale(*am)
        s = fn.s(*am)
        d = abs(o - s) / max(abs(o), abs(sc), mp.mpf(10) ** -300)
        if d > S_TOL:
            msg = f"{fname} {ar}: routes O and S differ: {o} {s}"
            raise SystemExit(msg)
        self.s_diff = max(self.s_diff, d)
        self.bump("route S rows")
        dt = self.typ.dt
        with np.errstate(all="ignore"):
            mv = fn.m(dt, *[dt(v) for v in ar])
        if not np.isfinite(mv):
            msg = f"{fname} {ar}: the mirror gives {mv}, the oracle {o}"
            raise SystemExit(msg)
        unit = self.typ.eps * float(sc)
        e = abs(float(mp.mpf(float(mv)) - o)) / unit if unit > 0 else float(mv != 0) * INF
        self.mirror_err[fname] = max(self.mirror_err.get(fname, 0.0), e)
        self.add(fname, ar, o=o, scale=sc, x=self.route_x(fname, ar, o, sc, x_value))

    def route_x(self, fname: str, ar: list[float], o: mp.mpf, sc: mp.mpf,
                x_value: float | None) -> float | None:
        """Return the route X value of a row when it is within 1e-6 scale of the oracle."""
        if x_value is None:
            with np.errstate(all="ignore"):
                try:
                    x_value = F.x_fluids(fname, *ar)
                except (OverflowError, ValueError, ZeroDivisionError):
                    x_value = None
        if x_value is not None and np.isfinite(x_value) and abs(
                x_value - float(o)) <= 1e-6 * float(sc):
            self.bump("route X rows")
            return float(x_value)
        self.bump("route X values dropped (farther than 1e-6 scale or none)")
        return None

    def seed_rows(self) -> None:
        """Rows of the seed functions and of the void fraction rows (x times phase sets)."""
        names = ["homogeneous_void_fraction", "homogeneous_density", "mcadams_viscosity",
                 "lockhart_martinelli_xtt", "zivi_void_fraction", "chisholm_void_fraction",
                 "smith_void_fraction", "armand_void_fraction",
                 "lockhart_martinelli_void_fraction"]
        for fname in names:
            for p in FL:
                for x in XQ:
                    self.row(fname, [x, *p])
            self.bad_rows(fname)
        for s in [1.0, 2.5, 10.0]:
            for p in FL:
                for x in XQ:
                    self.row("slip_void_fraction", [x, *p, s])
        self.bad_rows("slip_void_fraction")

    def drift_rows(self) -> None:
        """Rows of the drift-flux functions."""
        for p in FL[:2]:
            for gm in [50.0, 1000.0]:
                for c0, vgj in [(1.0, 0.0), (1.13, 0.24), (1.2, 1.5)]:
                    for x in XQ:
                        self.row("drift_flux_void_fraction", [x, *p, gm, c0, vgj])
        self.bad_rows("drift_flux_void_fraction")
        for p, sig in zip(FL, SIGMA, strict=True):
            for gm in [50.0, 300.0, 2000.0]:
                for x in XQ:
                    self.row("rouhani_axelsson_void_fraction", [x, *p, sig, gm, G0])
        self.bad_rows("rouhani_axelsson_void_fraction")

    def chisholm_rows(self) -> None:
        """Rows of the Lockhart-Martinelli and Chisholm functions."""
        for dg in [1e-30, 1.0, 400.0, 1e30]:
            for dl in DP:
                self.row("martinelli_parameter", [dl, dg])
        self.bad_rows("martinelli_parameter")
        for c in [0.0, 5.0, 10.0, 12.0, 20.0]:
            for xm in XM:
                self.row("chisholm_liquid_multiplier", [xm, c])
            for xm in [0.0, *XM]:
                self.row("chisholm_gas_multiplier", [xm, c])
        self.bad_rows("chisholm_liquid_multiplier")
        self.bad_rows("chisholm_gas_multiplier")
        for c in [5.0, 20.0]:
            for dg in [0.0, 1e-30, 1.0, 400.0, 1e30]:
                for dl in DP:
                    self.row("lockhart_martinelli_gradient", [dl, dg, c])
        self.bad_rows("lockhart_martinelli_gradient")

    def friedel_rows(self) -> None:
        """Rows of the Friedel multiplier and of the Froude and Weber numbers."""
        cases = [(p, sig) for p, sig in zip(FL, SIGMA, strict=True)]
        cases += [((958.35, 0.5975, 1e-3, 1e-3 * (1 - 1e-6)), 0.0589),
                  ((958.35, 0.5975, 1e-3, 1e-3), 0.0589)]
        for p, sig in cases:
            for gm in [50.0, 500.0, 3000.0]:
                for d in [0.005, 0.05]:
                    flo = float(fluids.friction_factor(gm * d / p[2]))
                    fgo = float(fluids.friction_factor(gm * d / p[3]))
                    for x in XQ:
                        self.row("friedel_multiplier", [x, *p, sig, gm, d, flo, fgo, G0])
        self.bad_rows("friedel_multiplier")
        for rho in [0.6, 50.0, 1000.0]:
            for d in [0.005, 0.05]:
                for gm in [0.0, 1.0, 50.0, 500.0, 5000.0, 1e20]:
                    self.row("two_phase_froude_number", [gm, rho, d, G0])
                    self.row("two_phase_weber_number", [gm, rho, d, 0.0589])
        self.bad_rows("two_phase_froude_number")
        self.bad_rows("two_phase_weber_number")

    def gradient_rows(self) -> None:
        """Rows of the friction gradient and of Muller-Steinhagen and Heck."""
        for f in [0.01, 0.02, 0.05]:
            for rho in [1.0, 1000.0]:
                for gm in [0.0, 1.0, 100.0, 1000.0, 1e18]:
                    self.row("friction_gradient", [f, gm, 0.01, rho])
        self.bad_rows("friction_gradient")
        for a, b in [(100.0, 2000.0), (100.0, 100.0), (2000.0, 100.0), (0.0, 1.0),
                     (1e-30, 1e30)]:
            for x in XQ:
                self.row("muller_steinhagen_heck_gradient", [x, a, b])
        for p in FL[:2]:
            for gm in [100.0, 1000.0]:
                for x in [0.1, 0.3, 0.5, 0.7, 0.9]:
                    a, b, dp = F.x_msh_fluids(x, gm, 0.02, p)
                    self.row("muller_steinhagen_heck_gradient", [x, a, b], x_value=dp)
        self.bad_rows("muller_steinhagen_heck_gradient")

    def separated_rows(self) -> None:
        """Rows of the separated flow functions."""
        for p in FL:
            for al in AQ:
                self.row("void_weighted_density", [al, *p])
            for s in [-1.0, -0.5, 0.0, 0.5, 1.0]:
                for al in AQ:
                    self.row("hydrostatic_gradient", [al, *p, G0, s])
        self.bad_rows("void_weighted_density")
        self.bad_rows("hydrostatic_gradient")
        for p in FL[:2]:
            for al in [1e-6, 0.3, 0.8, 1 - 1e-6]:
                for x in XQ:
                    self.row("momentum_density", [x, al, *p])
                    self.row("gas_velocity", [x, al, *p, 300.0])
                    self.row("liquid_velocity", [x, al, *p, 300.0])
        for fname in ["momentum_density", "gas_velocity", "liquid_velocity"]:
            self.bad_rows(fname)

    def flow_rows(self) -> None:
        """Rows of the flow quantities."""
        for p in FL:
            for gm in [0.0, 300.0]:
                for x in XQ:
                    self.row("superficial_gas_velocity", [x, *p, gm])
                    self.row("superficial_liquid_velocity", [x, *p, gm])
            for s in [1.0, 3.0]:
                for al in AQ:
                    self.row("slip_quality", [al, *p, s])
        for fname in ["superficial_gas_velocity", "superficial_liquid_velocity",
                      "slip_quality"]:
            self.bad_rows(fname)
        self.quality_rows()

    def quality_rows(self) -> None:
        """Rows of the equilibrium quality and of the slip ratio."""
        for hl, hg in [(4.19e5, 2.676e6), (2.0e5, 4.0e5), (-1.0e3, 1.0e3)]:
            for t in [-0.5, 0.0, 1e-9, 0.1, 0.5, 0.9, 1.0, 1.5]:
                self.row("equilibrium_quality", [hl + t * (hg - hl), hl, hg])
        self.bad_rows("equilibrium_quality")
        for p in FL[:2]:
            for al in [1e-6, 0.3, 0.9, 1 - 1e-6]:
                for x in [1e-6, 0.1, 0.5, 0.9, 0.999]:
                    self.row("slip_ratio", [x, al, *p])
        self.bad_rows("slip_ratio")

    def run(self) -> None:
        """Make every row, then the tolerance factors and the monotone groups."""
        self.seed_rows()
        self.drift_rows()
        self.chisholm_rows()
        self.friedel_rows()
        self.gradient_rows()
        self.separated_rows()
        self.flow_rows()
        self.set_k()
        self.set_mono()

    def set_k(self) -> None:
        """Set k of each value row from the mirror errors."""
        for row in self.rows:
            if row["o"] is not None:
                e = self.mirror_err[str(row["function"])]
                k = K_FLOOR
                while k < 4 * e:
                    k *= 2
                row["k"] = k

    def set_mono(self) -> None:
        """Mark the monotone groups (route P): the first argument rises, the others fixed."""
        groups: dict[tuple[object, ...], list[dict[str, object]]] = {}
        for row in self.rows:
            if row["o"] is not None:
                a = row["a"]
                key = (row["function"], *[text(z) for z in a[1:]])
                groups.setdefault(key, []).append(row)
        for rs in groups.values():
            vals = [r["o"] for r in rs]
            firsts = [r["a"][0] for r in rs]
            if len(vals) < 3 or vals[-1] == vals[0] or firsts != sorted(firsts):
                continue
            if all(b >= a for a, b in itertools.pairwise(vals)):
                tag = "up"
            elif all(b <= a for a, b in itertools.pairwise(vals)):
                tag = "down"
            else:
                continue
            for r in rs:
                r["mono"] = tag
                self.bump(f"mono {tag} rows")


def versions() -> str:
    """Return the versions of the tools of the oracle."""
    return (f"python {platform.python_version()}, mpmath {mp.__version__}, numpy {np.__version__}, "
            f"fluids {fluids.__version__}")


def write(gen: Gen, path: pathlib.Path, date: str) -> int:
    """Write one fixture file; return its number of data rows."""
    lines = [
        f"# generator: tools/oracle/gen_fixtures.py {VERSION}; {versions()}; date {date}",
        f"# type: {gen.typ.name}; eps = {gen.typ.eps!r}; mpmath at {mp.mp.dps} digits",
        ("# Column args: the arguments in the order of the signature, separated by one space; a"
         " Phases argument is four numbers: rho_liquid rho_gas mu_liquid mu_gas."),
        ("# Route O: |y - o| <= k * eps * scale (o: the oracle at the inputs of the row, which"
         " are values of the type; a row with scale 0 must give exactly o)."),
        ("# Route X: |y - x| <= k * eps * scale + |x - o| where x is given (fluids where it has"
         " the relation, else numpy float64 of the textbook form)."),
        ("# Route P: column mono: up or down over the rows of one function with the same"
         " arguments after the first, in file order; a step against it may be at most"
         " 2 * k * eps * scale (the larger bound)."),
        ("# Column error: InvalidInput:<argument> or NoValue; o, scale and k are - there."),
        f"# Routes O and S agree to {mp.nstr(gen.s_diff, 3)} relative (limit {mp.nstr(S_TOL, 3)}).",
        ("# k = the smallest power of two at least 4 times the largest mirror error of the"
         f" function, at least {K_FLOOR}."),
        "# Counts: " + "; ".join(f"{k} {v}" for k, v in sorted(gen.counts.items())),
        ("# Largest mirror error in units of eps * scale: "
         + ", ".join(f"{k} {v:.3g}" for k, v in sorted(gen.mirror_err.items()))),
        "\t".join(COLUMNS),
    ]
    for row in gen.rows:
        o = row["o"]
        fields = [row["function"], " ".join(text(z) for z in row["a"]), row["error"],
                  "-" if o is None else text(float(o)),
                  "-" if o is None else mp.nstr(o, 40, strip_zeros=False),
                  "-" if o is None else text(float(row["scale"])),
                  "-" if row["k"] is None else str(row["k"]), text(row["x"]), row["mono"]]
        lines.append("\t".join(str(f) for f in fields))
    path.write_text("\n".join(lines) + "\n", encoding="utf-8")
    return len(gen.rows)


def main() -> None:
    """Write both fixture files and the MANIFEST."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    FIX.mkdir(parents=True, exist_ok=True)
    counts = {}
    for dt, name in [(np.float64, "values.tsv"), (np.float32, "values_f32.tsv")]:
        gen = Gen(Typ(dt))
        gen.run()
        counts[name] = write(gen, FIX / name, args.date)
        print(f"{name}: {counts[name]} rows; S diff {mp.nstr(gen.s_diff, 3)}; {gen.counts}")
        print("  mirror:", {k: round(v, 2) for k, v in sorted(gen.mirror_err.items())})
    manifest = ["# sha256  rows  path (tools/check_fixtures.py checks this file)"]
    for rel in ["tests/fixtures/values.tsv", "tests/fixtures/values_f32.tsv",
                "tools/oracle/formulas.py", "tools/oracle/mirror.py",
                "tools/oracle/gen_fixtures.py"]:
        data = (ROOT / rel).read_bytes()
        rows = counts.get(rel.rsplit("/", 1)[-1], 0)
        manifest.append(f"{hashlib.sha256(data).hexdigest()} {rows} {rel}")
    (FIX / "MANIFEST").write_text("\n".join(manifest) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
