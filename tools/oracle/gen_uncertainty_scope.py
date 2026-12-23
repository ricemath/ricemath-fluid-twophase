"""Write the uncertainty scope table and seam measurements.

List every public function of src/, in scope or not for uncertain numbers, the input limits
read from the source, and the seams with step and slopes (mpmath, 50
digits). Run from the repository root: python3 -I tools/oracle/gen_uncertainty_scope.py
Route O only: no code of the crate is called.
"""

import re
from collections.abc import Callable
from pathlib import Path
from typing import Any, TypeAlias

from mpmath import diff, log, mp, mpf, nstr, sqrt

# mpmath creates its concrete scalar class dynamically; retain container and callable types.
MpNumber: TypeAlias = Any

mp.dps = 50
REL_STD = mpf("0.01")  # typical std_dev of a result: 1 % of its value
STEP_RULE = mpf("0.01")  # corner when |step| <= 1 % of std_dev


def functions() -> list[tuple[str, str, str, str]]:
    """Return module, name, signature and body for public functions, excluding test code."""
    out = []
    for path in sorted(Path("src").glob("*.rs")):
        module = path.stem
        text = path.read_text(encoding="utf-8").split("#[cfg(test)]")[0]
        text = "\n".join(
            line for line in text.split("\n") if not line.lstrip().startswith("//")
        )
        for m in re.finditer(
            r"^\s*pub fn (\w+)(<[^>]*>)?\(([^)]*)\)", text, re.MULTILINE
        ):
            end = text.find(
                "\n    }\n" if text[m.start() : m.start() + 4] == "    " else "\n}\n",
                m.end(),
            )
            out.append(
                (module, m.group(1), " ".join(m.group(3).split()), text[m.end() : end])
            )
    return out


def limits(sig: str, body: str) -> str:
    """Extract the input limits checked by the function body."""
    found = []
    for m in re.finditer(
        (
            'check_(finite|non_negative|positive|between|fraction)\\(\\s*"(\\w+)"\\s*,\\s*[^,)]+(?:,\\s*([^)]*))?\\)'
        ),
        body,
    ):
        kind, name, rest = m.group(1), m.group(2), (m.group(3) or "").strip()
        if kind == "positive":
            found.append(f"{name} > 0")
        elif kind == "non_negative":
            found.append(f"{name} >= 0")
        elif kind == "finite":
            found.append(f"{name} finite")
        elif kind == "fraction":
            found.append(f"0 < {name} < 1" if rest == "true" else f"0 <= {name} <= 1")
        else:
            lo, hi = [s.strip() for s in rest.split(",")]
            found.append(f"{lo} <= {name}" + ("" if "MAX" in hi else f" <= {hi}"))
    if "Phases<" in sig:
        found.append("Phases: all four properties > 0, rho_gas < rho_liquid")
    seen = list(dict.fromkeys(found))
    return "; ".join(seen) if seen else "none checked here (see callee)"


# ---- seams ------------------------------------------------------------------------------------
def b_branches() -> dict[str, Callable[[MpNumber, MpNumber], MpNumber]]:
    """Return the branches of chisholm_b_coefficient as functions of (gamma, G)."""
    return {
        "G<=500": lambda _g, _G: mpf("4.8"),
        "500<G<1900": lambda _g, G: mpf(2400) / G,
        "G>=1900": lambda _g, G: mpf(55) / sqrt(G),
        "g<=28,G<=600": lambda g, G: mpf(520) / g / sqrt(G),
        "g<=28,G>600": lambda g, _G: mpf(21) / g,
        "g>28": lambda g, G: mpf(15000) / g / g / sqrt(G),
    }


def mult(
    Bf: Callable[[MpNumber, MpNumber], MpNumber], x: MpNumber
) -> Callable[[MpNumber, MpNumber], MpNumber]:
    """Wrap a B-coefficient branch as a multiplier at quality x."""
    return lambda g, G: (
        1 + (g * g - 1) * (Bf(g, G) * (x * (1 - x)) ** mpf("0.875") + x ** mpf("1.75"))
    )


def seam(
    left: Callable[..., MpNumber],
    right: Callable[..., MpNumber],
    var_index: int,
    point: tuple[MpNumber, ...],
) -> tuple[MpNumber, MpNumber, MpNumber, MpNumber]:
    """Step (right - left) and the slopes of both branches at `point` along variable var_index."""

    def along(f: Callable[..., MpNumber]) -> Callable[[MpNumber], MpNumber]:
        def h(v: MpNumber) -> MpNumber:
            p = list(point)
            p[var_index] = v
            return f(*p)

        return h

    lf, rf = along(left), along(right)
    v0 = point[var_index]
    step = rf(v0) - lf(v0)
    value = (rf(v0) + lf(v0)) / 2
    return step, diff(lf, v0), diff(rf, v0), value


def verdict(step: MpNumber, value: MpNumber) -> str:
    """Classify the step relative to the typical result uncertainty."""
    std = REL_STD * abs(value)
    return "corner" if abs(step) <= STEP_RULE * std else "jump"


# Entries: function, seam, variable, point, step, slopes, value and verdict.
SEAMS: list[tuple[str, str, str, str, MpNumber, MpNumber, MpNumber, MpNumber, str]] = []


def add(func: str, desc: str, var: str, ptxt: str, res: tuple[MpNumber, MpNumber, MpNumber, MpNumber]) -> None:
    """Append a seam measurement and its uncertainty classification."""
    step, sl, sr, val = res
    SEAMS.append((func, desc, var, ptxt, step, sl, sr, val, verdict(step, val)))


B = b_branches()
for fn, wrap in (
    ("chisholm_b_coefficient", lambda Bf: Bf),
    ("chisholm_b_multiplier", lambda Bf: mult(Bf, mpf("0.3"))),
):
    pts = [
        ("G = 500, gamma <= 9.5", "G", 1, (mpf(5), mpf(500)), "G<=500", "500<G<1900"),
        (
            "G = 1900, gamma <= 9.5",
            "G",
            1,
            (mpf(5), mpf(1900)),
            "500<G<1900",
            "G>=1900",
        ),
        (
            "G = 600, 9.5 < gamma <= 28",
            "G",
            1,
            (mpf(15), mpf(600)),
            "g<=28,G<=600",
            "g<=28,G>600",
        ),
    ]
    for desc, var, idx, pt, lname, rname in pts:
        add(
            fn,
            desc,
            var,
            f"gamma={pt[0]}, G={pt[1]}",
            seam(wrap(B[lname]), wrap(B[rname]), idx, pt),
        )
    for G in (300, 1000, 3000):
        left = (
            B["G<=500"] if G <= 500 else (B["500<G<1900"] if G < 1900 else B["G>=1900"])
        )
        right = B["g<=28,G<=600"] if G <= 600 else B["g<=28,G>600"]
        add(
            fn,
            "gamma = 9.5",
            "gamma",
            f"gamma=9.5, G={G}",
            seam(wrap(left), wrap(right), 0, (mpf("9.5"), mpf(G))),
        )
    for G in (300, 1000):
        left = B["g<=28,G<=600"] if G <= 600 else B["g<=28,G>600"]
        add(
            fn,
            "gamma = 28",
            "gamma",
            f"gamma=28, G={G}",
            seam(wrap(left), wrap(B["g>28"]), 0, (mpf(28), mpf(G))),
        )

# chen_enhancement_factor: F = 1 for x_tt >= 10 (1/x_tt <= 0.1), else 2.35 (1/x_tt + 0.213)^0.736
add(
    "chen_enhancement_factor",
    "1/x_tt = 0.1",
    "x_tt",
    "x_tt=10",
    seam(
        lambda t: 2.35 * (1 / t + mpf("0.213")) ** mpf("0.736"),
        lambda _t: mpf(1),
        0,
        (mpf(10),),
    ),
)
SEAMS[-1] = (
    *SEAMS[-1][:4],
    -SEAMS[-1][4],
    SEAMS[-1][6],
    SEAMS[-1][5],
    SEAMS[-1][7],
    SEAMS[-1][8],
)
# (left of the seam is x_tt < 10, the formula; right is the constant 1: the swap above puts the
# formula slope on the left.)
CH = SEAMS.pop()
step = CH[4]
SEAMS.append(
    (
        CH[0],
        CH[1],
        CH[2],
        CH[3],
        mpf(1) - 2.35 * (mpf("0.1") + mpf("0.213")) ** mpf("0.736"),
        diff(lambda t: 2.35 * (1 / t + mpf("0.213")) ** mpf("0.736"), mpf(10)),
        mpf(0),
        (mpf(1) + 2.35 * (mpf("0.1") + mpf("0.213")) ** mpf("0.736")) / 2,
        verdict(
            mpf(1) - 2.35 * (mpf("0.1") + mpf("0.213")) ** mpf("0.736"),
            (mpf(1) + 2.35 * (mpf("0.1") + mpf("0.213")) ** mpf("0.736")) / 2,
        ),
    )
)


# gronnerud_multiplier at Froude = 1 (water and air, x = 0.3, d = 0.05 m, g = 9.80665): vary G.
def gronnerud(G: MpNumber, branch: str) -> MpNumber:
    """Evaluate one branch of the Gronnerud multiplier at mass flux G."""
    rl, rg, ml, mg = mpf(998), mpf("1.2"), mpf("1e-3"), mpf("1.8e-5")
    d, g, x = mpf("0.05"), mpf("9.80665"), mpf("0.3")
    fr = (G / rl) ** 2 / (g * d)
    factor = (
        fr ** mpf("0.3") + mpf("0.0055") * log(1 / fr) ** 2
        if branch == "low"
        else mpf(1)
    )
    dpfr = factor * (x + 4 * (x ** mpf("1.8") - x**10 * sqrt(factor)))
    ratio = (rl / rg) / (ml / mg) ** mpf("0.25")
    return 1 + dpfr * (ratio - 1)


G1 = mpf(998) * sqrt(mpf("9.80665") * mpf("0.05"))
add(
    "gronnerud_multiplier",
    "Froude = 1",
    "mass_flux",
    "x=0.3, d=0.05, water and air",
    seam(lambda G: gronnerud(G, "low"), lambda G: gronnerud(G, "high"), 0, (G1,)),
)
# gronnerud_gradient = multiplier * dp_liquid_only: same seam, the step scales with dp_liquid_only.

SEAM_BY_FUNC = {}
for s in SEAMS:
    SEAM_BY_FUNC.setdefault(s[0], []).append(s)

INHERIT = {
    "chisholm_b_gradient": "chisholm_b_multiplier",
    "gronnerud_gradient": "gronnerud_multiplier",
}
NOTES = {
    "chisholm_b_multiplier": (
        "x = 0 and equal gradients return 1 early; the formula also gives 1 "
        "there, so these are no seams."
    ),
    "critical_pressure_ratio_leung": (
        "bisection on a smooth residual (at most 200 steps): no seam; the "
        "slope follows the implicit function rule."
    ),
    "drift_flux_quality": (
        "an alpha with denominator <= 0 or quality > 1 gives an error (domain edge), not a jump."
    ),
}

NOT_SCOPE = {
    "batch": "batch and SIMD function: takes slices of numbers and writes a slice of results",
}
HELPER_PHASES = "helper: accessor of a checked record, takes no real number"


def main() -> None:
    """Generate the scope and seam tables from the source inventory and oracle."""
    rows = []
    for module, name, sig, body in functions():
        key = f"{module}::{name}"
        if module == "batch":
            scope, why = "no", NOT_SCOPE["batch"]
        elif module == "phases" and name != "new":
            scope, why = "no", HELPER_PHASES
        elif module == "phases":
            scope, why = (
                "yes",
                "takes four real numbers, returns a small record (`Phases`)",
            )
        else:
            scope, why = "yes", "takes real numbers, returns a number"
        rows.append((key, scope, why, limits(sig, body) if scope == "yes" else "-"))
    lines = [
        "# Uncertain numbers: scope, limits and seams",
        "",
        (
            "This page lists every public function of the crate. It says which "
            "functions can take a number with an"
        ),
        (
            "uncertainty, which input limits each function checks, and where the "
            "result changes its formula (a seam)."
        ),
        (
            "It is written by `python3 -I tools/oracle/gen_uncertainty_scope.py` "
            "(mpmath, 50 digits). Do not edit it by hand."
        ),
        "",
        "## Rules",
        "",
        (
            "- In scope: a function that takes real numbers (f64 or f32) and "
            "returns a number or a small record of numbers."
        ),
        (
            "- Not in scope: functions with exact or integer arguments (the crate "
            "has none), functions that take slices or"
        ),
        "  callbacks, batch and SIMD functions, and helpers (accessors, kernel names).",
        (
            "- A seam is a place where the formula, a table row, a clamp or a "
            "regime changes. The step is the value on the"
        ),
        (
            "  right minus the value on the left. The slopes are the derivatives "
            "of the two branches at the seam."
        ),
        (
            "- Result: corner when the step is at most 1 % of the std_dev that the "
            "caller can expect, else jump."
        ),
        (
            "- Typical std_dev: 1 % of the value of the result (an input "
            "uncertainty of about 1 % with a slope near 1)."
        ),
        "  So a step above 0.0001 of the value is a jump.",
        (
            "- Limits are read from the `check_*` calls in the body of each "
            "function. A function that passes its inputs to"
        ),
        "  another function also has the limits of that function.",
        "",
        "## Functions",
        "",
        "| Function | In scope | Reason | Input limits |",
        "|---|---|---|---|",
    ]
    for key, scope, why, lim in rows:
        lines.append(f"| `{key}` | {scope} | {why} | {lim} |")
    lines += [
        "",
        "## Seams",
        "",
        "Values are at the stated point; step, slopes and value use 6 significant digits.",
        "The slope is along the variable named in the column Variable.",
        "",
        "| Function | Seam | Variable | Point | Step | Slope left | Slope right | Value | Result |",
        "|---|---|---|---|---|---|---|---|---|",
    ]
    names = [r[0].split("::")[1] for r in rows]
    for name in names:
        src = INHERIT.get(name, name)
        for s in SEAM_BY_FUNC.get(src, []):
            tail = " (times dp_liquid_only)" if name != src else ""
            lines.append(
                f"| `{name}` | {s[1]} | {s[2]} | {s[3]} | {nstr(s[4], 6)} | {nstr(s[5], 6)} | "
                f"{nstr(s[6], 6)} | {nstr(s[7], 6)} | {s[8]}{tail} |"
            )
    lines += ["", "Functions with a seam note:", ""]
    for k, v in NOTES.items():
        lines.append(f"- `{k}`: {v}")
    lines.extend(
        (
            "- Every other function in scope has no seam: one formula over the whole input range.",
            (
                "- `chisholm_b_gradient` and `gronnerud_gradient` have the seams of "
                "the multiplier they scale; their"
            ),
            (
                "  step and slopes are those of the multiplier times `dp_liquid_only`. "
                "Rows above show the multiplier."
            ),
        )
    )
    Path("docs/uncertainty-scope.md").write_text(
        "\n".join(lines) + "\n", encoding="utf-8"
    )


main()
