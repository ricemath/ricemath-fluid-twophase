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
            mpf("0.943") * ((rl / mu) * ((rl - rg) / L) * (g / dt) * h * k**3) ** mpf("0.25")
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
            _drop_mu(lambda al, rl, rg, s: al * s * rg / (al * s * rg + (1 - al) * rl), 1),
            [[0.6, *PHASES, 2.0], [0.2, *PHASES_B, 1.5]],
        ),
        "slip_ratio": (
            _drop_mu(lambda x, al, rl, rg: (x * (1 - al)) / ((1 - x) * al) * (rl / rg), 2),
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


def _gronnerud(*a: Num) -> Num:
    """Gronnerud multiplier from the formula of spec/gronnerud.yaml (x, phases, G, d, g)."""
    x, rl, rg, ml, mg, G, d, g = a
    fr = (G / rl) ** 2 / (g * d)
    f = mpf(1) if fr >= 1 else fr ** mpf("0.3") + mpf("0.0055") * mp.log(1 / fr) ** 2
    dp_fr = f * (x + 4 * (x ** mpf("1.8") - x**10 * sqrt(f)))
    ratio = (rl / rg) / (ml / mg) ** mpf("0.25")
    return 1 + dp_fr * (ratio - 1)


def _msh(x: Num, a: Num, b: Num) -> Num:
    """Muller-Steinhagen and Heck gradient."""
    return (a + 2 * (b - a) * x) * (1 - x) ** (mpf(1) / 3) + b * x**3


def _inv_momentum(x: Num, al: Num, rl: Num, rg: Num) -> Num:
    """Inverse of the momentum density of the separated-flow model."""
    return x * x / (al * rg) + (1 - x) ** 2 / ((1 - al) * rl)


# Part 3: friedel numbers, gradient, separated, void_drift (the phases are four inputs).
F.update(
    {
        "two_phase_froude_number": (
            lambda G, rho, d, g: (G / rho) ** 2 / (g * d),
            [[4.0, 2.0, 1.0, 2.0], [300.0, 40.0, 0.05, 9.81]],
        ),
        "two_phase_weber_number": (
            lambda G, rho, d, s: G * G * d / (s * rho),
            [[4.0, 2.0, 1.0, 2.0], [300.0, 40.0, 0.05, 0.07]],
        ),
        "friction_gradient": (
            lambda f, G, d, rho: f * G * G / (2 * d * rho),
            [[0.02, 300.0, 0.05, 50.0], [0.03, 80.0, 0.02, 900.0]],
        ),
        "muller_steinhagen_heck_gradient": (
            _msh,
            [[0.3, 100.0, 200.0], [0.9, 50.0, 400.0], [0.05, 10.0, 3.0]],
        ),
        "gronnerud_multiplier": (
            _gronnerud,
            [
                [0.3, *PHASES, 300.0, 0.05, 9.81],
                [0.6, *PHASES_B, 40.0, 0.02, 9.81],
                [0.4, *PHASES, 3000.0, 0.01, 9.81],
            ],
        ),
        "gronnerud_gradient": (
            lambda x, rl, rg, ml, mg, dp, G, d, g: dp * _gronnerud(x, rl, rg, ml, mg, G, d, g),
            [
                [0.3, *PHASES, 100.0, 300.0, 0.05, 9.81],
                [0.4, *PHASES_B, 25.0, 3000.0, 0.01, 9.81],
            ],
        ),
        "void_weighted_density": (
            _drop_mu(lambda al, rl, rg: al * rg + (1 - al) * rl, 1),
            [[0.4, *PHASES], [0.85, *PHASES_B]],
        ),
        "momentum_density": (
            _drop_mu(lambda x, al, rl, rg: 1 / _inv_momentum(x, al, rl, rg), 2),
            [[0.3, 0.9, *PHASES], [0.1, 0.5, *PHASES_B]],
        ),
        "acceleration_pressure_change": (
            lambda G, xi, ai, rli, rgi, _m1, _m2, xo, ao, rlo, rgo, _m3, _m4: (
                G * G * (_inv_momentum(xo, ao, rlo, rgo) - _inv_momentum(xi, ai, rli, rgi))
            ),
            [[300.0, 0.1, 0.5, *PHASES, 0.3, 0.7, *PHASES_B]],
        ),
        "homogeneous_acceleration_pressure_change": (
            lambda G, xi, rli, rgi, _m1, _m2, xo, rlo, rgo, _m3, _m4: (
                G * G * (xo / rgo + (1 - xo) / rlo - xi / rgi - (1 - xi) / rli)
            ),
            [[300.0, 0.1, *PHASES, 0.3, *PHASES_B]],
        ),
        "hydrostatic_gradient": (
            lambda al, rl, rg, _m1, _m2, g, s: (al * rg + (1 - al) * rl) * g * s,
            [[0.4, *PHASES, 9.81, 0.5], [0.8, *PHASES_B, 9.81, -0.3]],
        ),
        "gas_velocity": (
            lambda x, al, _rl, rg, _m1, _m2, G: G * x / (rg * al),
            [[0.3, 0.9, *PHASES, 300.0], [0.1, 0.5, *PHASES_B, 100.0]],
        ),
        "liquid_velocity": (
            lambda x, al, rl, _rg, _m1, _m2, G: G * (1 - x) / (rl * (1 - al)),
            [[0.3, 0.9, *PHASES, 300.0], [0.1, 0.5, *PHASES_B, 100.0]],
        ),
        "drift_flux_void_fraction": (
            _drop_mu(
                lambda x, rl, rg, G, c0, vd: x / (c0 * (x + (1 - x) * rg / rl) + rg * vd / G),
                1,
            ),
            [[0.3, *PHASES, 300.0, 1.2, 0.2], [0.6, *PHASES_B, 500.0, 1.1, 0.1]],
        ),
    }
)


def _slip_alpha(x: Num, rl: Num, rg: Num, s: Num) -> Num:
    """Void fraction of a slip ratio `s`."""
    a = x * rl
    return a / (a + s * (1 - x) * rg)


def _smith_slip(x: Num, rl: Num, rg: Num) -> Num:
    """Smith slip ratio with K = 0.4."""
    k = mpf("0.4")
    q = k * (1 - x)
    return k + (1 - k) * sqrt((x * rl / rg + q) / (x + q))


def _huq_loth(x: Num, rl: Num, rg: Num) -> Num:
    """Huq and Loth void fraction (the published form, valid inside 0 < x < 1)."""
    r = rl / rg
    return 1 - 2 * (1 - x) ** 2 / (1 - 2 * x + sqrt(1 + 4 * x * (1 - x) * (r - 1)))


def _drift_alpha(x: Num, rl: Num, rg: Num, mass_flux: Num, *drift: Num) -> Num:
    """Drift-flux void fraction; `drift` is the distribution parameter and the drift velocity."""
    c0, vgj = drift
    return x / (c0 * (x + (1 - x) * rg / rl) + rg * vgj / mass_flux)


def _q4(rl: Num, rg: Num, s: Num, g: Num) -> Num:
    """Fourth root of g sigma (rl - rg) / rl^2."""
    return (g * s * (rl - rg) / rl / rl) ** (mpf(1) / 4)


def _dix_c0(x: Num, rl: Num, rg: Num) -> Num:
    """Distribution parameter of Dix."""
    ratio = rg / rl
    beta = x / (x + (1 - x) * ratio)
    b = ratio ** mpf("0.1")
    return beta + beta ** (1 - b) * (1 - beta) ** b


# Part 4: void_slip and void_drift (the phases are four inputs).
_SLIP = {
    "zivi_void_fraction": lambda x, rl, rg: _slip_alpha(x, rl, rg, (rl / rg) ** (mpf(1) / 3)),
    "chisholm_void_fraction": lambda x, rl, rg: _slip_alpha(x, rl, rg, sqrt(1 + x * (rl / rg - 1))),
    "smith_void_fraction": lambda x, rl, rg: _slip_alpha(x, rl, rg, _smith_slip(x, rl, rg)),
    "armand_void_fraction": lambda x, rl, rg: mpf("0.833") * x * rl / (x * rl + (1 - x) * rg),
    "fauske_void_fraction": lambda x, rl, rg: _slip_alpha(x, rl, rg, sqrt(rl / rg)),
    "huq_loth_void_fraction": _huq_loth,
}
for _name, _f in _SLIP.items():
    F[_name] = (
        _drop_mu(_f, 1),
        [[0.3, *PHASES], [0.8, *PHASES_B], [0.05, *PHASES]],
    )
F["lockhart_martinelli_void_fraction"] = (
    lambda x, rl, rg, ml, mg: (
        1
        / (
            1
            + mpf("0.28")
            * (((1 - x) / x) ** mpf("0.9") * sqrt(rg / rl) * (ml / mg) ** mpf("0.1")) ** mpf("0.71")
        )
    ),
    [[0.3, *PHASES], [0.8, *PHASES_B]],
)
F["baroczy_void_fraction"] = (
    lambda x, rl, rg, ml, mg: (
        1 / (1 + ((1 - x) / x) ** mpf("0.74") * (rg / rl) ** mpf("0.65") * (ml / mg) ** mpf("0.13"))
    ),
    [[0.3, *PHASES], [0.8, *PHASES_B]],
)
F["gregory_scott_void_fraction"] = (
    _drop_mu(lambda x, rl, rg: _drift_alpha(x, rl, rg, 1, mpf("1.19"), 0), 1),
    [[0.3, *PHASES], [0.8, *PHASES_B]],
)
F["rouhani_axelsson_void_fraction"] = (
    _drop_mu(
        lambda x, rl, rg, s, G, g: _drift_alpha(
            x, rl, rg, G, 1 + mpf("0.12") * (1 - x), mpf("1.18") * (1 - x) * _q4(rl, rg, s, g)
        ),
        1,
    ),
    [[0.3, *PHASES, 0.07, 300.0, 9.81], [0.6, *PHASES_B, 0.02, 500.0, 9.81]],
)
F["nicklin_wilkes_davidson_void_fraction"] = (
    _drop_mu(
        lambda x, rl, rg, G, d, g: _drift_alpha(
            x, rl, rg, G, mpf("1.2"), mpf("0.35") * sqrt(g * d)
        ),
        1,
    ),
    [[0.3, *PHASES, 300.0, 0.05, 9.81], [0.6, *PHASES_B, 500.0, 0.02, 9.81]],
)
F["dix_void_fraction"] = (
    _drop_mu(
        lambda x, rl, rg, s, G, g: _drift_alpha(
            x, rl, rg, G, _dix_c0(x, rl, rg), mpf("2.9") * _q4(rl, rg, s, g)
        ),
        1,
    ),
    [[0.3, *PHASES, 0.07, 300.0, 9.81], [0.6, *PHASES_B, 0.02, 500.0, 9.81]],
)
F["rouhani_axelsson_2_void_fraction"] = (
    _drop_mu(
        lambda x, rl, rg, s, G, d, g: _drift_alpha(
            x,
            rl,
            rg,
            G,
            1 + mpf("0.2") * (1 - x) * (g * d) ** (mpf(1) / 4) * sqrt(rl / G),
            mpf("1.18") * (1 - x) * _q4(rl, rg, s, g),
        ),
        1,
    ),
    [[0.3, *PHASES, 0.07, 300.0, 0.05, 9.81], [0.6, *PHASES_B, 0.02, 500.0, 0.02, 9.81]],
)


# The five basic functions (the phases are four inputs): normal points and points near the
# ends of x.
_BASIC_POINTS = [[0.3, *PHASES], [0.8, *PHASES_B], [0.001, *PHASES], [0.999, *PHASES_B]]
F["homogeneous_void_fraction"] = (
    lambda x, rl, rg, _ml, _mg: x * rl / (x * rl + (1 - x) * rg),
    _BASIC_POINTS,
)
F["homogeneous_density"] = (
    lambda x, rl, rg, _ml, _mg: 1 / (x / rg + (1 - x) / rl),
    _BASIC_POINTS,
)
F["mcadams_viscosity"] = (
    lambda x, _rl, _rg, ml, mg: mg / (x + (1 - x) * mg / ml),
    _BASIC_POINTS,
)
F["lockhart_martinelli_xtt"] = (
    lambda x, rl, rg, ml, mg: ((1 - x) / x) ** mpf("0.9") * sqrt(rg / rl) * (ml / mg) ** mpf("0.1"),
    _BASIC_POINTS,
)
F["slip_void_fraction"] = (
    lambda x, rl, rg, _ml, _mg, s: x * rl / (x * rl + s * (1 - x) * rg),
    [[0.3, *PHASES, 2.0], [0.8, *PHASES_B, 0.5], [0.001, *PHASES, 1.5], [0.999, *PHASES_B, 3.0]],
)


def main(path: str) -> None:
    """Write the reference table to `path`."""
    lines = []
    for name, (f, points) in F.items():
        for pt in points:
            args = [mpf(x) for x in pt]
            n = len(args)
            grad = [diff(f, args, tuple(1 if j == i else 0 for j in range(n))) for i in range(n)]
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
