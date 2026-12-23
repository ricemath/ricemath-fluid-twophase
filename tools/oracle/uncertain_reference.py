"""Reference derivatives for the uncertain forms (50 digits, mpmath).

Writes tests/data/uncertain_reference.tsv: function, inputs, value, one derivative per input.
The formulas are those of spec/ (boiling_condensation, chisholm); no Rust code is read.
Usage: python3 -I tools/oracle/uncertain_reference.py <output.tsv>
"""

import sys
from collections.abc import Callable
from pathlib import Path
from typing import Any

from mpmath import diff, log10, mp, mpf, sqrt

Num = Any  # mpmath numbers have no static type

mp.prec = 170  # about 50 decimal digits
assert mp.prec >= 170

F = {
    "thom_void_fraction": (
        lambda x, g: g * x / (1 + x * (g - 1)),
        [[0.3, 20.0], [0.9, 3.5]],
    ),
    "thom_boiling_superheat": (
        lambda q, p: mpf("0.02265") * sqrt(q) * mp.exp(-p / mpf("8.7e6")),
        [[1e5, 1e6], [2.5e4, 3e6]],
    ),
    "cooper_pool_boiling_htc": (
        lambda p, r, m, q: (
            55
            * p ** (mpf("0.12") - mpf("0.2") * log10(r))
            * (-log10(p)) ** mpf("-0.55")
            * m ** mpf("-0.5")
            * q ** mpf("0.67")
        ),
        [[0.1, 1.0, 50.0, 1e4], [0.4, 2.5, 18.0, 3e4]],
    ),
    "chen_enhancement_factor": (
        lambda x: mpf("2.35") * (1 / x + mpf("0.213")) ** mpf("0.736"),
        [[2.0], [0.5]],
    ),
    "chen_suppression_factor": (
        lambda re: 1 / (1 + mpf("2.53e-6") * re ** mpf("1.17")),
        [[5e4], [2e5]],
    ),
    "nusselt_vertical_condensation_htc": (
        lambda rl, rg, mu, k, h, g, L, dt: (
            mpf("0.943")
            * ((rl / mu) * ((rl - rg) / L) * (g / dt) * h * k**3) ** mpf("0.25")
        ),
        [[1000.0, 1.0, 3e-4, 0.6, 2.2e6, 9.81, 2.0, 10.0]],
    ),
    "shah_condensation_htc": (
        lambda h, x, p: (
            h
            * (
                (1 - x) ** mpf("0.8")
                + 3.8 * x ** mpf("0.76") * (1 - x) ** mpf("0.04") / p ** mpf("0.38")
            )
        ),
        [[500.0, 0.3, 0.1], [800.0, 0.7, 0.5]],
    ),
    "martinelli_parameter": (lambda a, b: sqrt(a) / sqrt(b), [[4000.0, 1000.0]]),
    "chisholm_liquid_multiplier": (
        lambda m, c: 1 + c / m + 1 / m**2,
        [[0.5, 20.0], [2.0, 5.0]],
    ),
    "chisholm_gas_multiplier": (
        lambda m, c: 1 + c * m + m**2,
        [[0.5, 20.0], [2.0, 5.0]],
    ),
    "lockhart_martinelli_gradient": (
        lambda a, b, c: a + c * sqrt(a) * sqrt(b) + b,
        [[4000.0, 1000.0, 20.0]],
    ),
}


def _leung_ratio(w: Num) -> Num:
    """Root in (0, 1) of the Leung omega equation, found at 50 digits."""

    def residual(r: Num) -> Num:
        t = 1 - r
        return r**2 + (w**2 - 2 * w) * t**2 + 2 * w**2 * mp.log(r) + 2 * w**2 * t

    return mp.findroot(
        residual,
        (mpf("1e-12"), 1 - mpf("1e-12")),
        solver="illinois",
        tol=mpf(10) ** -48,
        maxsteps=300,
        verify=False,
    )


def _drop_mu(f: Callable[..., Num], at: int) -> Callable[..., Num]:
    """Wrap `f` so that it ignores the two viscosities, which sit at `at + 2` and `at + 3`."""

    def wrapped(*a: Num) -> Num:
        return f(*a[: at + 2], *a[at + 4 :])

    return wrapped


def _friedel(*a: Num) -> Num:
    """Friedel multiplier from the formula of spec/friedel.yaml (inputs in function order)."""
    x, rl, rg, ml, mg, sig, G, d, fl, fg, g = a
    w = 1 - x
    r = rl / rg
    rho_h = 1 / (x / rg + w / rl)
    v = G / rho_h
    fr = v * v / (g * d)
    we = G * v * d / sig
    e = w * w + x * x * r * (fg / fl)
    f = x ** mpf("0.78") * w ** mpf("0.224")
    h = r ** mpf("0.91") * (mg / ml) ** mpf("0.19") * ((ml - mg) / ml) ** mpf("0.7")
    return e + mpf("3.24") * f * h / (fr ** mpf("0.045") * we ** mpf("0.035"))


PHASES = [1000.0, 1.0, 1e-3, 1.8e-5]
PHASES_B = [800.0, 5.0, 2e-4, 1e-5]

# Part 2: critical_fittings, flow, friedel (the phases are four inputs, densities then viscosities).
F.update(
    {
        "critical_pressure_ratio_leung": (_leung_ratio, [[1.0], [0.3], [4.0]]),
        "critical_mass_flux_leung": (
            lambda w, p0, rho0: _leung_ratio(w) * sqrt(p0 * rho0 / w),
            [[1.0, 1.0e6, 800.0], [2.5, 3.0e6, 500.0]],
        ),
        "critical_slip_ratio_fauske": (
            lambda rl, rg: sqrt(rl / rg),
            [[1000.0, 10.0], [800.0, 2.0]],
        ),
        "critical_slip_ratio_moody": (
            lambda rl, rg: (rl / rg) ** (mpf(1) / 3),
            [[1000.0, 10.0], [800.0, 2.0]],
        ),
        "fitting_multiplier_homogeneous": (
            lambda x, rl, rg: 1 + x * (rl / rg - 1),
            [[0.3, 1000.0, 1.0], [0.8, 700.0, 20.0]],
        ),
        "fitting_multiplier_chisholm": (
            lambda x, rl, rg, b: 1 + (rl / rg - 1) * (b * x * (1 - x) + x * x),
            [[0.3, 1000.0, 1.0, 5.0], [0.8, 700.0, 20.0, 2.0]],
        ),
        "drift_flux_quality": (
            _drop_mu(
                lambda al, rl, rg, G, c0, vd: (
                    al * (c0 * rg / rl + rg * vd / G) / (1 - al * c0 * (rl - rg) / rl)
                ),
                1,
            ),
            [[0.5, *PHASES, 300.0, 1.2, 0.2], [0.2, *PHASES_B, 500.0, 1.1, 0.1]],
        ),
        "total_superficial_velocity": (
            _drop_mu(lambda x, rl, rg, G: G * x / rg + G * (1 - x) / rl, 1),
            [[0.3, *PHASES, 300.0], [0.6, *PHASES_B, 100.0]],
        ),
        "superficial_gas_velocity": (
            _drop_mu(lambda x, _rl, rg, G: G * x / rg, 1),
            [[0.3, *PHASES, 300.0], [0.6, *PHASES_B, 100.0]],
        ),
        "superficial_liquid_velocity": (
            _drop_mu(lambda x, rl, _rg, G: G * (1 - x) / rl, 1),
            [[0.3, *PHASES, 300.0], [0.6, *PHASES_B, 100.0]],
        ),
        "equilibrium_quality": (
            lambda h, hl, hg: (h - hl) / (hg - hl),
            [[2.0e5, 1.0e5, 2.7e6], [3.0e6, 1.0e5, 2.7e6]],
        ),
        "slip_quality": (
            _drop_mu(
                lambda al, rl, rg, s: al * s * rg / (al * s * rg + (1 - al) * rl), 1
            ),
            [[0.6, *PHASES, 2.0], [0.2, *PHASES_B, 1.5]],
        ),
        "slip_ratio": (
            _drop_mu(
                lambda x, al, rl, rg: (x * (1 - al)) / ((1 - x) * al) * (rl / rg), 2
            ),
            [[0.2, 0.7, *PHASES], [0.05, 0.4, *PHASES_B]],
        ),
        "friedel_multiplier": (
            _friedel,
            [
                [0.3, *PHASES, 0.07, 300.0, 0.05, 0.02, 0.02, 9.81],
                [0.7, *PHASES_B, 0.02, 500.0, 0.02, 0.03, 0.025, 9.81],
            ],
        ),
    }
)


def main(path: str) -> None:
    """Write the reference table to `path`."""
    lines = []
    for name, (f, points) in F.items():
        for pt in points:
            args = [mpf(x) for x in pt]
            n = len(args)
            grad = [
                diff(f, args, tuple(1 if j == i else 0 for j in range(n)))
                for i in range(n)
            ]
            row: list[str] = [
                name,
                str(n),
                *(repr(x) for x in pt),
                str(mp.nstr(f(*args), 40)),
            ]
            row += [str(mp.nstr(g, 40)) for g in grad]
            lines.append("\t".join(row))
    with Path(path).open("w") as out:
        out.write(
            "# uncertain_reference.tsv: function n inputs.. value derivatives.."
            " (mpmath, 50 digits)\n"
        )
        out.write("\n".join(lines) + "\n")


main(sys.argv[1])
