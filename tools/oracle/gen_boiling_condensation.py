"""Generate reference fixtures for Thom, boiling and condensation correlations.

Run from the repository root:

    python3 -I tools/oracle/gen_boiling_condensation.py

Writes tests/fixtures/boiling_condensation.tsv (f64),
tests/fixtures/boiling_condensation_f32.tsv (f32), and updates only its own
entries in tests/fixtures/MANIFEST.

All values are computed analytically in mpmath at 70 digits (route O), verified
against an independent 120-digit arrangement (route S), with tolerance factors k
derived from a numpy float64/float32 mirror. No GPL or CeCILL code is read or
copied, and no external data table with an unclear licence is embedded.
"""

import argparse
import hashlib
import pathlib
import platform
from collections.abc import Callable
from dataclasses import dataclass

import mpmath as mp
import numpy as np

ROOT = pathlib.Path(__file__).resolve().parents[2]
FIX = ROOT / "tests" / "fixtures"
SELF = "tools/oracle/gen_boiling_condensation.py"
OUT_F64 = "tests/fixtures/boiling_condensation.tsv"
OUT_F32 = "tests/fixtures/boiling_condensation_f32.tsv"
VERSION = "1.0"
DEFAULT_DATE = "2026-12-18"
S_TOL = mp.mpf("1e-45")
K_FLOOR = 16
K_MAX = 128
COLUMNS = ["function", "args", "error", "o", "o_dec", "scale", "k", "x", "source"]


@dataclass(frozen=True)
class Correlation:
    """Definition of one correlation for oracle fixture generation."""

    name: str
    source: str
    oracle_o: Callable[[list[mp.mpf]], mp.mpf]
    oracle_s: Callable[[list[mp.mpf]], mp.mpf]
    mirror: Callable[[type, list[float]], np.floating]
    valid_cases: list[list[float]]
    error_cases: list[tuple[list[float], str]]


def thom_void_o(a: list[mp.mpf]) -> mp.mpf:
    """Thom (1964) void fraction from quality x and slip factor gamma."""
    x, gamma = a
    return gamma * x / (1 + x * (gamma - 1))


def thom_void_s(a: list[mp.mpf]) -> mp.mpf:
    """Independent arrangement of Thom (1964) void fraction."""
    x, gamma = a
    if x == 0:
        return mp.mpf(0)
    return 1 / (1 + (1 - x) / (x * gamma))


def thom_void_m(dt: type, a: list[float]) -> np.floating:
    """Float mirror of Thom (1964) void fraction."""
    x, gamma = dt(a[0]), dt(a[1])
    return (gamma * x) / (dt(1.0) + x * (gamma - dt(1.0)))


def thom_superheat_o(a: list[mp.mpf]) -> mp.mpf:
    """Thom et al. (1965) nucleate boiling wall superheat (SI: W/m^2, Pa -> K)."""
    q, p = a
    return mp.mpf("0.02265") * mp.sqrt(q) * mp.exp(-p / mp.mpf("8.7e6"))


def thom_superheat_s(a: list[mp.mpf]) -> mp.mpf:
    """Independent log-exp arrangement of Thom et al. (1965) superheat."""
    q, p = a
    if q == 0:
        return mp.mpf(0)
    return mp.mpf("22.65") * mp.exp(
        mp.mpf("0.5") * mp.log(q / mp.mpf("1e6")) - p / mp.mpf("8.7e6")
    )


def thom_superheat_m(dt: type, a: list[float]) -> np.floating:
    """Float mirror of Thom et al. (1965) superheat."""
    q, p = dt(a[0]), dt(a[1])
    return dt(0.02265) * np.sqrt(q) * np.exp(-p / dt(8.7e6))


def cooper_o(a: list[mp.mpf]) -> mp.mpf:
    """Cooper (1984) nucleate pool boiling heat transfer coefficient."""
    pr, rp, mol, q = a
    lpr = -mp.log10(pr)
    exp_pr = mp.mpf("0.12") - mp.mpf("0.2") * mp.log10(rp)
    return (
        mp.mpf(55)
        * (pr**exp_pr)
        * (lpr ** mp.mpf("-0.55"))
        * (mol ** mp.mpf("-0.5"))
        * (q ** mp.mpf("0.67"))
    )


def cooper_s(a: list[mp.mpf]) -> mp.mpf:
    """Independent log-exp arrangement of Cooper (1984)."""
    pr, rp, mol, q = a
    ln10 = mp.log(10)
    lpr = -mp.log(pr) / ln10
    exp_pr = mp.mpf("0.12") - mp.mpf("0.2") * mp.log(rp) / ln10
    return mp.mpf(55) * mp.exp(
        exp_pr * mp.log(pr)
        - mp.mpf("0.55") * mp.log(lpr)
        - mp.mpf("0.5") * mp.log(mol)
        + mp.mpf("0.67") * mp.log(q)
    )


def cooper_m(dt: type, a: list[float]) -> np.floating:
    """Float mirror of Cooper (1984)."""
    pr, rp, mol, q = dt(a[0]), dt(a[1]), dt(a[2]), dt(a[3])
    lpr = -np.log10(pr)
    exp_pr = dt(0.12) - dt(0.2) * np.log10(rp)
    return (
        dt(55.0)
        * (pr**exp_pr)
        * (lpr ** dt(-0.55))
        * (mol ** dt(-0.5))
        * (q ** dt(0.67))
    )


def chen_f_o(a: list[mp.mpf]) -> mp.mpf:
    """Chen (1966) convective boiling enhancement factor F(Xtt)."""
    (xtt,) = a
    inv = 1 / xtt
    if inv <= mp.mpf("0.1"):
        return mp.mpf(1)
    return mp.mpf("2.35") * (inv + mp.mpf("0.213")) ** mp.mpf("0.736")


def chen_f_s(a: list[mp.mpf]) -> mp.mpf:
    """Independent log-exp arrangement of Chen (1966) factor F."""
    (xtt,) = a
    if xtt >= 10:
        return mp.mpf(1)
    return mp.mpf("2.35") * mp.exp(
        mp.mpf("0.736") * mp.log((1 + mp.mpf("0.213") * xtt) / xtt)
    )


def chen_f_m(dt: type, a: list[float]) -> np.floating:
    """Float mirror of Chen (1966) factor F."""
    xtt = dt(a[0])
    inv = dt(1.0) / xtt
    if inv <= dt(0.1):
        return dt(1.0)
    return dt(2.35) * ((inv + dt(0.213)) ** dt(0.736))


def chen_s_o(a: list[mp.mpf]) -> mp.mpf:
    """Chen (1966) nucleate boiling suppression factor S(Re_tp)."""
    (re_tp,) = a
    return 1 / (1 + mp.mpf("2.53e-6") * (re_tp ** mp.mpf("1.17")))


def chen_s_s(a: list[mp.mpf]) -> mp.mpf:
    """Independent log-exp arrangement of Chen (1966) factor S."""
    (re_tp,) = a
    if re_tp == 0:
        return mp.mpf(1)
    return 1 / (1 + mp.mpf("2.53e-6") * mp.exp(mp.mpf("1.17") * mp.log(re_tp)))


def chen_s_m(dt: type, a: list[float]) -> np.floating:
    """Float mirror of Chen (1966) factor S."""
    re_tp = dt(a[0])
    return dt(1.0) / (dt(1.0) + dt(2.53e-6) * (re_tp ** dt(1.17)))


def nusselt_o(a: list[mp.mpf]) -> mp.mpf:
    """Nusselt (1916) laminar film condensation HTC on a vertical plate."""
    rl, rg, ml, kl, hfg, g, length, dt_sat = a
    num = rl * (rl - rg) * g * hfg * (kl**3)
    den = ml * length * dt_sat
    return mp.mpf("0.943") * (num / den) ** mp.mpf("0.25")


def nusselt_s(a: list[mp.mpf]) -> mp.mpf:
    """Independent log-exp arrangement of Nusselt (1916) condensation HTC."""
    rl, rg, ml, kl, hfg, g, length, dt_sat = a
    expr = (
        mp.log(rl)
        + mp.log(rl - rg)
        + mp.log(g)
        + mp.log(hfg)
        + 3 * mp.log(kl)
        - mp.log(ml)
        - mp.log(length)
        - mp.log(dt_sat)
    )
    return mp.mpf("0.943") * mp.exp(mp.mpf("0.25") * expr)


def nusselt_m(dt: type, a: list[float]) -> np.floating:
    """Overflow-safe float mirror of Nusselt (1916) condensation HTC."""
    rl, rg, ml, kl, hfg, g, length, dt_sat = (dt(v) for v in a)
    grouped = (rl / ml) * ((rl - rg) / length) * (g / dt_sat) * hfg * kl * kl * kl
    return dt(0.943) * np.sqrt(np.sqrt(grouped))


def shah_o(a: list[mp.mpf]) -> mp.mpf:
    """Shah (1979) in-tube film condensation heat transfer coefficient."""
    hl, x, pr = a
    t1 = (1 - x) ** mp.mpf("0.8")
    num = mp.mpf("3.8") * (x ** mp.mpf("0.76")) * ((1 - x) ** mp.mpf("0.04"))
    t2 = num / (pr ** mp.mpf("0.38"))
    return hl * (t1 + t2)


def shah_s(a: list[mp.mpf]) -> mp.mpf:
    """Independent log-exp arrangement of Shah (1979) condensation HTC."""
    hl, x, pr = a
    if hl == 0 or x == 1:
        return mp.mpf(0)
    if x == 0:
        return hl
    t1 = mp.exp(mp.mpf("0.8") * mp.log(1 - x))
    t2 = mp.mpf("3.8") * mp.exp(
        mp.mpf("0.76") * mp.log(x)
        + mp.mpf("0.04") * mp.log(1 - x)
        - mp.mpf("0.38") * mp.log(pr)
    )
    return hl * (t1 + t2)


def shah_m(dt: type, a: list[float]) -> np.floating:
    """Float mirror of Shah (1979) condensation HTC."""
    hl, x, pr = dt(a[0]), dt(a[1]), dt(a[2])
    one_m_x = dt(1.0) - x
    t1 = one_m_x ** dt(0.8)
    t2 = dt(3.8) * (x ** dt(0.76)) * (one_m_x ** dt(0.04)) / (pr ** dt(0.38))
    return hl * (t1 + t2)


def correlations() -> list[Correlation]:
    """Return all Thom, boiling and condensation correlation definitions."""
    return [
        Correlation(
            name="thom_void_fraction",
            source="Thom-1964",
            oracle_o=thom_void_o,
            oracle_s=thom_void_s,
            mirror=thom_void_m,
            valid_cases=[
                [x, g]
                for g in (1.0, 10.0, 60.0, 200.0)
                for x in (0.0, 0.01, 0.1, 0.5, 0.9, 1.0)
            ],
            error_cases=[
                ([-0.1, 10.0], "InvalidInput:x"),
                ([1.1, 10.0], "InvalidInput:x"),
                ([0.5, 0.0], "InvalidInput:gamma"),
                ([0.5, -2.0], "InvalidInput:gamma"),
            ],
        ),
        Correlation(
            name="thom_boiling_superheat",
            source="Thom-1965",
            oracle_o=thom_superheat_o,
            oracle_s=thom_superheat_s,
            mirror=thom_superheat_m,
            valid_cases=[
                [q, p]
                for p in (1.0e5, 1.0e6, 5.0e6, 1.5e7)
                for q in (0.0, 1.0e4, 1.0e5, 5.0e5, 2.0e6)
            ],
            error_cases=[
                ([-1.0, 1.0e6], "InvalidInput:heat_flux"),
                ([1.0e5, -1.0], "InvalidInput:pressure"),
                ([float("nan"), 1.0e6], "InvalidInput:heat_flux"),
            ],
        ),
        Correlation(
            name="cooper_pool_boiling_htc",
            source="Cooper-1984",
            oracle_o=cooper_o,
            oracle_s=cooper_s,
            mirror=cooper_m,
            valid_cases=[
                [pr, rp, mol, q]
                for pr in (0.005, 0.05, 0.2, 0.5)
                for rp in (0.5, 1.0, 2.5)
                for mol, q in ((18.015, 5.0e4), (102.03, 2.0e5))
            ],
            error_cases=[
                ([0.0, 1.0, 18.015, 5.0e4], "InvalidInput:p_r"),
                ([1.0, 1.0, 18.015, 5.0e4], "InvalidInput:p_r"),
                ([0.1, 0.0, 18.015, 5.0e4], "InvalidInput:roughness_um"),
                ([0.1, 1.0, 0.0, 5.0e4], "InvalidInput:molar_mass"),
                ([0.1, 1.0, 18.015, 0.0], "InvalidInput:heat_flux"),
            ],
        ),
        Correlation(
            name="chen_enhancement_factor",
            source="Chen-1966",
            oracle_o=chen_f_o,
            oracle_s=chen_f_s,
            mirror=chen_f_m,
            valid_cases=[[xtt] for xtt in (0.01, 0.05, 0.2, 0.5, 1.0, 5.0, 9.9, 10.0, 25.0)],
            error_cases=[
                ([0.0], "InvalidInput:x_tt"),
                ([-1.0], "InvalidInput:x_tt"),
                ([float("nan")], "InvalidInput:x_tt"),
            ],
        ),
        Correlation(
            name="chen_suppression_factor",
            source="Chen-1966",
            oracle_o=chen_s_o,
            oracle_s=chen_s_s,
            mirror=chen_s_m,
            valid_cases=[[re] for re in (0.0, 1.0e3, 1.0e4, 5.0e4, 2.0e5, 1.0e6, 5.0e6)],
            error_cases=[
                ([-1.0], "InvalidInput:re_tp"),
                ([float("inf")], "InvalidInput:re_tp"),
                ([float("nan")], "InvalidInput:re_tp"),
            ],
        ),
        Correlation(
            name="nusselt_vertical_condensation_htc",
            source="Nusselt-1916",
            oracle_o=nusselt_o,
            oracle_s=nusselt_s,
            mirror=nusselt_m,
            valid_cases=[
                [958.35, 0.5975, 2.82e-4, 0.679, 2.257e6, 9.80665, length, dt_sat]
                for length in (0.2, 1.0, 3.0)
                for dt_sat in (2.0, 10.0, 30.0)
            ]
            + [
                [1260.0, 20.2, 2.4e-4, 0.088, 1.9e5, 9.80665, 0.5, 5.0],
                [603.5, 96.7, 6.8e-5, 0.45, 1.0e6, 9.80665, 1.0, 8.0],
            ],
            error_cases=[
                ([100.0, 100.0, 2.82e-4, 0.679, 2.257e6, 9.80665, 1.0, 10.0],
                 "InvalidInput:rho_gas"),
                ([958.35, 0.5975, 0.0, 0.679, 2.257e6, 9.80665, 1.0, 10.0],
                 "InvalidInput:mu_liquid"),
                ([958.35, 0.5975, 2.82e-4, 0.679, 2.257e6, 9.80665, 0.0, 10.0],
                 "InvalidInput:length"),
                ([958.35, 0.5975, 2.82e-4, 0.679, 2.257e6, 9.80665, 1.0, 0.0],
                 "InvalidInput:delta_t"),
            ],
        ),
        Correlation(
            name="shah_condensation_htc",
            source="Shah-1979",
            oracle_o=shah_o,
            oracle_s=shah_s,
            mirror=shah_m,
            valid_cases=[
                [hl, x, pr]
                for hl in (500.0, 2500.0)
                for pr in (0.02, 0.2, 0.6)
                for x in (0.0, 0.1, 0.5, 0.9, 1.0)
            ],
            error_cases=[
                ([-1.0, 0.5, 0.2], "InvalidInput:h_liquid"),
                ([1000.0, -0.1, 0.2], "InvalidInput:x"),
                ([1000.0, 1.1, 0.2], "InvalidInput:x"),
                ([1000.0, 0.5, 0.0], "InvalidInput:p_r"),
                ([1000.0, 0.5, 1.0], "InvalidInput:p_r"),
            ],
        ),
    ]


def round_to_type(dt: type, values: list[float]) -> list[float]:
    """Round each input to dt and return exact Python floats."""
    with np.errstate(all="ignore"):
        return [float(dt(v)) for v in values]


def generate_file(dt: type, date: str) -> tuple[str, int]:
    """Build one fixture file (f64 or f32) and return (text, data_row_count)."""
    eps = float(np.finfo(dt).eps)
    type_name = "f32" if dt is np.float32 else "f64"
    max_s_diff = mp.mpf(0)
    data_lines: list[str] = []

    for corr in correlations():
        computed: list[tuple[list[float], mp.mpf, float]] = []
        worst_err = 0.0
        for raw_args in corr.valid_cases:
            ar = round_to_type(dt, raw_args)
            mp.mp.dps = 70
            o_val = corr.oracle_o([mp.mpf(v) for v in ar])
            mp.mp.dps = 120
            s_val = corr.oracle_s([mp.mpf(v) for v in ar])
            mp.mp.dps = 70
            denom = max(abs(o_val), mp.mpf("1e-300"))
            diff = abs(o_val - s_val) / denom
            if diff > S_TOL:
                msg = f"{corr.name} {ar}: routes O and S differ by {diff}"
                raise SystemExit(msg)
            max_s_diff = max(max_s_diff, diff)
            with np.errstate(all="ignore"):
                m_val = corr.mirror(dt, ar)
                x_val = float(corr.mirror(np.float64, ar))
            if not np.isfinite(m_val):
                msg = f"{corr.name} {ar}: non-finite mirror {m_val}"
                raise SystemExit(msg)
            unit = eps * float(abs(o_val))
            err = (
                abs(float(mp.mpf(float(m_val)) - o_val)) / unit
                if unit > 0
                else float(m_val != 0) * float("inf")
            )
            worst_err = max(worst_err, err)
            computed.append((ar, o_val, x_val))

        k = K_FLOOR
        while k < 4 * worst_err:
            k *= 2
        if k > K_MAX:
            msg = f"{corr.name}: tolerance factor k={k} exceeds C9 limit {K_MAX}"
            raise SystemExit(msg)

        for ar, o_val, x_val in computed:
            fields = [
                corr.name,
                " ".join(repr(v) for v in ar),
                "-",
                repr(float(o_val)),
                mp.nstr(o_val, 40, strip_zeros=False),
                repr(float(abs(o_val))),
                str(k),
                repr(x_val),
                corr.source,
            ]
            data_lines.append("\t".join(fields))

        for raw_args, err_kind in corr.error_cases:
            ar = round_to_type(dt, raw_args)
            fields = [
                corr.name,
                " ".join(repr(v) for v in ar),
                err_kind,
                "-",
                "-",
                "-",
                "-",
                "-",
                corr.source,
            ]
            data_lines.append("\t".join(fields))

    header = [
        (
            f"# generator: {SELF} {VERSION}; python {platform.python_version()}, "
            f"mpmath {mp.__version__}, numpy {np.__version__}, fluids none; date {date}"
        ),
        f"# type: {type_name}; eps = {eps!r}; mpmath at 70 digits (route S at 120 digits)",
        (
            "# Reference fixtures for Thom, boiling and condensation correlations "
            "(no GPL/CeCILL code, no unlicenced data tables)."
        ),
        (
            "# Tolerance bound: |y - o| <= k * eps * scale "
            "(k is a power of two in 16..=128 from the numpy mirror)."
        ),
        f"# Routes O and S agree to {mp.nstr(max_s_diff, 3)} relative (limit {mp.nstr(S_TOL, 3)}).",
        "# Column source: citation key matching PROVENANCE.md (read: none).",
        "\t".join(COLUMNS),
    ]
    return "\n".join(header + data_lines) + "\n", len(data_lines)


def sha256(path: pathlib.Path) -> str:
    """Return the hex sha256 digest of a file."""
    return hashlib.sha256(path.read_bytes()).hexdigest()


def main() -> None:
    """Generate both fixture files and update only this generator's MANIFEST lines."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", default=DEFAULT_DATE)
    args = parser.parse_args()

    FIX.mkdir(parents=True, exist_ok=True)
    text_f64, rows_f64 = generate_file(np.float64, args.date)
    text_f32, rows_f32 = generate_file(np.float32, args.date)
    (ROOT / OUT_F64).write_text(text_f64, encoding="utf-8")
    (ROOT / OUT_F32).write_text(text_f32, encoding="utf-8")

    manifest_path = FIX / "MANIFEST"
    own_paths = (OUT_F64, OUT_F32, SELF)
    kept = [
        line
        for line in manifest_path.read_text(encoding="utf-8").splitlines()
        if not any(line.endswith(f" {p}") for p in own_paths)
    ]
    kept.append(f"{sha256(ROOT / OUT_F64)} {rows_f64} {OUT_F64}")
    kept.append(f"{sha256(ROOT / OUT_F32)} {rows_f32} {OUT_F32}")
    kept.append(f"{sha256(ROOT / SELF)} 0 {SELF}")
    manifest_path.write_text("\n".join(kept) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
