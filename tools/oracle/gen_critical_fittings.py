"""Generate reference fixtures for critical flow and two-phase fitting methods.

Run from the repository root:

    python3 -I tools/oracle/gen_critical_fittings.py

Writes tests/fixtures/critical_fittings.tsv and updates only its own entries in
tests/fixtures/MANIFEST. With `--check` it writes nothing: it builds the fixture twice and
exits with an error unless both builds and the file on disk are byte-identical.

Six methods are defined from the published relations, with mpmath at 50 digits:
Leung (1986) omega critical pressure ratio and mass flux, the Fauske and Moody critical slip
ratios, the homogeneous fitting multiplier and the Chisholm B-form fitting multiplier. The
Leung root is found by bisection (no root-finder library). No GPL or CeCILL code is read or
copied, and no data table is embedded: B is an argument.
"""

import argparse
import hashlib
import pathlib
import platform
import sys
from collections.abc import Callable
from dataclasses import dataclass

import mpmath as mp

ROOT = pathlib.Path(__file__).resolve().parents[2]
FIX = ROOT / "tests" / "fixtures"
SELF = "tools/oracle/gen_critical_fittings.py"
OUT = "tests/fixtures/critical_fittings.tsv"
VERSION = "1.0"
DIGITS = 50
COLUMNS = ["function", "args", "error", "o", "o_dec", "source"]
NAN = float("nan")
INF = float("inf")


def leung_ratio(w: mp.mpf) -> mp.mpf:
    """Root r in (0, 1) of r^2 + (w^2 - 2w)(1-r)^2 + 2 w^2 ln r + 2 w^2 (1-r) = 0."""

    def f(r: mp.mpf) -> mp.mpf:
        return r * r + (w * w - 2 * w) * (1 - r) ** 2 + 2 * w * w * mp.log(r) + 2 * w * w * (1 - r)

    lo, hi = mp.mpf(0), mp.mpf(1)  # f(0+) is -inf, f(1) = 1
    for _ in range(220):
        mid = (lo + hi) / 2
        if f(mid) < 0:
            lo = mid
        else:
            hi = mid
    root = (lo + hi) / 2
    if abs(f(root)) > mp.mpf(10) ** (-(DIGITS - 8)) * (1 + w * w):
        msg = f"Leung root residual too large at w={w}"
        raise SystemExit(msg)
    return root


def leung_flux(a: list[mp.mpf]) -> mp.mpf:
    """Leung omega critical mass flux G = r sqrt(p0 rho0 / w)."""
    w, p0, rho0 = a
    return leung_ratio(w) * mp.sqrt(p0 * rho0 / w)


def fauske(a: list[mp.mpf]) -> mp.mpf:
    """Fauske critical slip ratio (rho_l / rho_g)^(1/2)."""
    return mp.sqrt(a[0] / a[1])


def moody(a: list[mp.mpf]) -> mp.mpf:
    """Moody critical slip ratio (rho_l / rho_g)^(1/3)."""
    return mp.cbrt(a[0] / a[1])


def homogeneous(a: list[mp.mpf]) -> mp.mpf:
    """Homogeneous fitting multiplier 1 + x (rho_l / rho_g - 1)."""
    x, rho_liquid, rho_gas = a
    return 1 + x * (rho_liquid / rho_gas - 1)


def chisholm(a: list[mp.mpf]) -> mp.mpf:
    """Chisholm B-form fitting multiplier 1 + (rho_l / rho_g - 1)(B x (1-x) + x^2)."""
    x, rho_liquid, rho_gas, b = a
    return 1 + (rho_liquid / rho_gas - 1) * (b * x * (1 - x) + x * x)


@dataclass(frozen=True)
class Method:
    """One method: oracle, source key, valid argument rows and error rows."""

    name: str
    source: str
    oracle: Callable[[list[mp.mpf]], mp.mpf]
    valid: list[list[float]]
    errors: list[tuple[list[float], str]]


def methods() -> list[Method]:
    """Return the six methods in fixture order."""
    ratios = [(1000.0, 1.0), (800.0, 20.0), (958.0, 0.6), (1000.0, 1000.0), (500.0, 499.0)]
    bad_ratio = [
        ([1.0, 2.0], "InvalidInput:rho_gas"),
        ([NAN, 1.0], "InvalidInput:rho_liquid"),
        ([INF, 1.0], "InvalidInput:rho_liquid"),
        ([1000.0, NAN], "InvalidInput:rho_gas"),
        ([1000.0, INF], "InvalidInput:rho_gas"),
    ]
    xs = [0.0, 0.01, 0.1, 0.5, 0.9, 1.0]
    dens = [(1000.0, 1.0), (800.0, 20.0), (1000.0, 1000.0)]
    bad_x = [
        ([-0.1, 1000.0, 1.0], "InvalidInput:x"),
        ([1.1, 1000.0, 1.0], "InvalidInput:x"),
        ([NAN, 1000.0, 1.0], "InvalidInput:x"),
        ([INF, 1000.0, 1.0], "InvalidInput:x"),
        ([0.5, 1.0, 2.0], "InvalidInput:rho_gas"),
        ([0.5, NAN, 1.0], "InvalidInput:rho_liquid"),
        ([0.5, 1000.0, INF], "InvalidInput:rho_gas"),
    ]
    chisholm_rows = [[x, rl, rg, b] for b in (0.0, 1.0, 2.5, 10.0) for x in xs for rl, rg in dens]
    chisholm_err = [
        ([0.5, 1000.0, 1.0, -1.0], "InvalidInput:b"),
        ([0.5, 1000.0, 1.0, NAN], "InvalidInput:b"),
        ([0.5, 1000.0, 1.0, INF], "InvalidInput:b"),
        ([-0.1, 1000.0, 1.0, 1.0], "InvalidInput:x"),
        ([1.1, 1000.0, 1.0, 1.0], "InvalidInput:x"),
        ([NAN, 1000.0, 1.0, 1.0], "InvalidInput:x"),
        ([0.5, 1.0, 2.0, 1.0], "InvalidInput:rho_gas"),
        ([0.5, INF, 1.0, 1.0], "InvalidInput:rho_liquid"),
    ]
    return [
        Method(
            "critical_pressure_ratio_leung",
            "Leung-1986",
            lambda a: leung_ratio(a[0]),
            [[w] for w in (0.01, 0.1, 0.5, 1.0, 2.0, 5.0, 10.0, 20.0, 100.0)],
            [
                ([0.0], "InvalidInput:w"),
                ([-1.0], "InvalidInput:w"),
                ([NAN], "InvalidInput:w"),
                ([INF], "InvalidInput:w"),
            ],
        ),
        Method(
            "critical_mass_flux_leung",
            "Leung-1986",
            leung_flux,
            [
                [w, p0, rho0]
                for w in (0.5, 1.0, 5.0, 20.0)
                for p0, rho0 in ((1.0e6, 800.0), (5.0e5, 1.2), (1.0e7, 650.0))
            ],
            [
                ([0.0, 1.0e6, 800.0], "InvalidInput:w"),
                ([-1.0, 1.0e6, 800.0], "InvalidInput:w"),
                ([NAN, 1.0e6, 800.0], "InvalidInput:w"),
                ([INF, 1.0e6, 800.0], "InvalidInput:w"),
                ([1.0, 0.0, 800.0], "InvalidInput:p0"),
                ([1.0, -1.0, 800.0], "InvalidInput:p0"),
                ([1.0, NAN, 800.0], "InvalidInput:p0"),
                ([1.0, INF, 800.0], "InvalidInput:p0"),
                ([1.0, 1.0e6, 0.0], "InvalidInput:rho0"),
                ([1.0, 1.0e6, -5.0], "InvalidInput:rho0"),
                ([1.0, 1.0e6, NAN], "InvalidInput:rho0"),
                ([1.0, 1.0e6, INF], "InvalidInput:rho0"),
            ],
        ),
        Method(
            "critical_slip_ratio_fauske",
            "Fauske-1962",
            fauske,
            [list(r) for r in ratios],
            bad_ratio,
        ),
        Method(
            "critical_slip_ratio_moody",
            "Moody-1965",
            moody,
            [list(r) for r in ratios],
            bad_ratio,
        ),
        Method(
            "fitting_multiplier_homogeneous",
            "Homogeneous-model",
            homogeneous,
            [[x, rl, rg] for x in xs for rl, rg in dens],
            bad_x,
        ),
        Method(
            "fitting_multiplier_chisholm",
            "Chisholm-B-form",
            chisholm,
            chisholm_rows,
            chisholm_err,
        ),
    ]


def build() -> str:
    """Return the fixture text; the same bytes on every run."""
    mp.mp.dps = DIGITS
    lines = []
    for m in methods():
        for raw in m.valid:
            o_val = m.oracle([mp.mpf(v) for v in raw])
            args = " ".join(repr(v) for v in raw)
            dec = mp.nstr(o_val, 40, strip_zeros=False)
            lines.append(f"{m.name}\t{args}\t-\t{float(o_val)!r}\t{dec}\t{m.source}")
        for raw, kind in m.errors:
            args = " ".join(repr(v) for v in raw)
            lines.append(f"{m.name}\t{args}\t{kind}\t-\t-\t{m.source}")
    header = [
        (
            f"# generator: {SELF} {VERSION}; python {platform.python_version()}, "
            f"mpmath {mp.__version__}; mpmath at {DIGITS} digits"
        ),
        (
            "# Reference values for the critical flow and two-phase fitting methods "
            "(no GPL/CeCILL code, no data table)."
        ),
        "# Column o is the float64 rounding of the oracle value; o_dec has 40 digits.",
        "# Column error is - for a value row, or InvalidInput:<argument> for an error row.",
        "# Column source: citation key (read: none).",
        "\t".join(COLUMNS),
    ]
    return "\n".join(header + lines) + "\n"


def sha256(path: pathlib.Path) -> str:
    """Return the hex sha256 digest of a file."""
    return hashlib.sha256(path.read_bytes()).hexdigest()


def main() -> None:
    """Write the fixture and this generator's MANIFEST lines, or check them."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args()
    text = build()
    if args.check:
        # The first line records the tool versions; the data lines must match exactly.
        stored = (ROOT / OUT).read_text(encoding="utf-8")
        ok = text == build() and text.split("\n", 1)[1:] == stored.split("\n", 1)[1:]
        print("critical_fittings: reproducible" if ok else "critical_fittings: DIFFERS")
        sys.exit(0 if ok else 1)
    (ROOT / OUT).write_text(text, encoding="utf-8")
    rows = len(text.splitlines()) - sum(1 for t in text.splitlines() if t.startswith("#")) - 1
    manifest = FIX / "MANIFEST"
    kept = [
        line
        for line in manifest.read_text(encoding="utf-8").splitlines()
        if not any(line.endswith(f" {p}") for p in (OUT, SELF))
    ]
    kept.append(f"{sha256(ROOT / OUT)} {rows} {OUT}")
    kept.append(f"{sha256(ROOT / SELF)} 0 {SELF}")
    manifest.write_text("\n".join(kept) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
