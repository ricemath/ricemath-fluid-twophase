"""Reference derivatives for the uncertain forms (50 digits, mpmath).

Writes tests/data/uncertain_reference.tsv: function, inputs, value, one derivative per input.
The formulas are those of spec/ (boiling_condensation, chisholm); no Rust code is read.
Usage: python3 -I tools/oracle/uncertain_reference.py <output.tsv>
"""
import sys
from pathlib import Path

from mpmath import diff, log10, mp, mpf, sqrt

mp.prec = 170  # about 50 decimal digits
assert mp.prec >= 170

F = {
    "thom_void_fraction": (lambda x, g: g * x / (1 + x * (g - 1)), [[0.3, 20.0], [0.9, 3.5]]),
    "thom_boiling_superheat": (
        lambda q, p: mpf("0.02265") * sqrt(q) * mp.exp(-p / mpf("8.7e6")),
        [[1e5, 1e6], [2.5e4, 3e6]],
    ),
    "cooper_pool_boiling_htc": (
        lambda p, r, m, q: 55 * p ** (mpf("0.12") - mpf("0.2") * log10(r))
        * (-log10(p)) ** mpf("-0.55") * m ** mpf("-0.5") * q ** mpf("0.67"),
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
        lambda rl, rg, mu, k, h, g, L, dt: mpf("0.943")
        * ((rl / mu) * ((rl - rg) / L) * (g / dt) * h * k ** 3) ** mpf("0.25"),
        [[1000.0, 1.0, 3e-4, 0.6, 2.2e6, 9.81, 2.0, 10.0]],
    ),
    "shah_condensation_htc": (
        lambda h, x, p: h * ((1 - x) ** mpf("0.8")
                            + 3.8 * x ** mpf("0.76") * (1 - x) ** mpf("0.04") / p ** mpf("0.38")),
        [[500.0, 0.3, 0.1], [800.0, 0.7, 0.5]],
    ),
    "martinelli_parameter": (lambda a, b: sqrt(a) / sqrt(b), [[4000.0, 1000.0]]),
    "chisholm_liquid_multiplier": (lambda m, c: 1 + c / m + 1 / m ** 2, [[0.5, 20.0], [2.0, 5.0]]),
    "chisholm_gas_multiplier": (lambda m, c: 1 + c * m + m ** 2, [[0.5, 20.0], [2.0, 5.0]]),
    "lockhart_martinelli_gradient": (
        lambda a, b, c: a + c * sqrt(a) * sqrt(b) + b,
        [[4000.0, 1000.0, 20.0]],
    ),
}


def main(path: str) -> None:
    """Write the reference table to `path`."""
    lines = []
    for name, (f, points) in F.items():
        for pt in points:
            args = [mpf(x) for x in pt]
            n = len(args)
            grad = [diff(f, args, tuple(1 if j == i else 0 for j in range(n))) for i in range(n)]
            row: list[str] = [name, str(n), *(repr(x) for x in pt), str(mp.nstr(f(*args), 40))]
            row += [str(mp.nstr(g, 40)) for g in grad]
            lines.append("\t".join(row))
    with Path(path).open("w") as out:
        out.write(
            "# uncertain_reference.tsv: function n inputs.. value derivatives.."
            " (mpmath, 50 digits)\n"
        )
        out.write("\n".join(lines) + "\n")


main(sys.argv[1])
