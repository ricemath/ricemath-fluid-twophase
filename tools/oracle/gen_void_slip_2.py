"""Write tests/data/void_slip_2.tsv and its _f32 twin (Fauske, Huq-Loth and Baroczy void fractions).

Run from the repository root with the oracle Python (mpmath, numpy, fluids):

    nice -n 10 <python> -I tools/oracle/gen_void_slip_2.py --date YYYY-MM-DD

Route O: mpmath at 70 digits, the commonly quoted forms. The tolerance factor k comes from a
numpy mirror of the Rust operation order. Route X: fluids. Stops (exit 1) when fluids and the
oracle differ by more than 1e-9 relative at 0 < x < 1.
"""

import argparse
import itertools
import pathlib
import platform
from collections.abc import Callable

import fluids
import mpmath as mp
import numpy as np

ROOT = pathlib.Path(__file__).resolve().parent.parent.parent
OUT = ROOT / "tests" / "data"
mp.mp.dps = 70
K_FLOOR = 16
COLUMNS = ["function", "args", "error", "o", "o_dec", "scale", "k", "x", "mono"]
NAN = float("nan")
FASES = [(958.35, 0.5975, 2.82e-4, 1.227e-5), (1260.0, 20.2, 2.4e-4, 1.1e-5),
         (998.0, 1.2, 1.0e-3, 1.8e-5), (603.5, 96.7, 6.8e-5, 2.3e-5)]
QUALITIES = [0.0, 1e-30, 1e-6, 0.01, 0.1, 0.5, 0.99, 1.0]
BAD_X = [-0.1, 1.1, NAN]
FLUIDS_LIMIT = 1e-9


def o_fauske(x: mp.mpf, rl: mp.mpf, rg: mp.mpf, *_: mp.mpf) -> mp.mpf:
    """Return the slip form with S = sqrt(rho_l / rho_g)."""
    if x == 0:
        return mp.mpf(0)
    s = mp.sqrt(rl / rg)
    a = x * rl
    return a / (a + s * (1 - x) * rg)


def o_huq_loth(x: mp.mpf, rl: mp.mpf, rg: mp.mpf, *_: mp.mpf) -> mp.mpf:
    """Return the quoted form (the limit 1 at x = 1)."""
    if x == 1:
        return mp.mpf(1)
    r = rl / rg
    return 1 - 2 * (1 - x) ** 2 / (1 - 2 * x + mp.sqrt(1 + 4 * x * (1 - x) * (r - 1)))


def o_baroczy(x: mp.mpf, rl: mp.mpf, rg: mp.mpf, ml: mp.mpf, mg: mp.mpf) -> mp.mpf:
    """Return the quoted form (0 at x = 0)."""
    if x == 0:
        return mp.mpf(0)
    return 1 / (1 + ((1 - x) / x) ** mp.mpf("0.74") * (rg / rl) ** mp.mpf("0.65")
                * (ml / mg) ** mp.mpf("0.13"))


def m_fauske(dt: type, x: np.floating, rl: np.floating, rg: np.floating, *_: np.floating
             ) -> np.floating:
    """Mirror: the slip form with S = sqrt(rho_l / rho_g)."""
    s = np.sqrt(rl / rg)
    a = x * rl
    return a / (a + s * (dt(1) - x) * rg)


def m_huq_loth(dt: type, x: np.floating, rl: np.floating, rg: np.floating, *_: np.floating
               ) -> np.floating:
    """Mirror: the stable form of the Rust code."""
    r = rl / rg
    two = dt(2)
    s = np.sqrt(dt(1) + dt(4) * x * (dt(1) - x) * (r - dt(1)))
    lift = dt(4) * (dt(1) - x) * (r - dt(1)) / (s + dt(1)) + two
    return (two * r - dt(1) + s) * x * lift / (two * r * (s + dt(1)))


def m_baroczy(dt: type, x: np.floating, *rest: np.floating) -> np.floating:
    """Mirror: the quoted form."""
    rl, rg, ml, mg = rest
    t = (((dt(1) - x) / x) ** dt(0.74)) * ((rg / rl) ** dt(0.65)) * ((ml / mg) ** dt(0.13))
    return dt(1) / (dt(1) + t)


Oracle = Callable[..., mp.mpf]
FUNCS: dict[str, tuple[Oracle, Callable[..., np.floating], Callable[..., float]]] = {
    "fauske_void_fraction": (o_fauske, m_fauske, lambda x, rl, rg, *_: fluids.Fauske(x, rl, rg)),
    "huq_loth_void_fraction": (o_huq_loth, m_huq_loth,
                               lambda x, rl, rg, *_: fluids.Huq_Loth(x, rl, rg)),
    "baroczy_void_fraction": (o_baroczy, m_baroczy,
                              fluids.Baroczy),
}


def text(v: float | None) -> str:
    """Return the shortest round-trip text of a float, or `-`."""
    return "-" if v is None else repr(float(v))


def set_k_and_mono(rows: list[dict[str, object]], err: dict[str, float]) -> None:
    """Set k of each value row from the mirror errors, then the mono tag."""
    for row in rows:
        if row["o"] is not None:
            k = K_FLOOR
            while k < 4 * err.get(str(row["function"]), 0.0):
                k *= 2
            row["k"] = k
    groups: dict[tuple[str, ...], list[dict[str, object]]] = {}
    for row in rows:
        if row["o"] is not None:
            groups.setdefault((str(row["function"]), *[text(v) for v in row["a"][1:]]),
                              []).append(row)
    for grp in groups.values():
        if all(b["o"] >= a["o"] for a, b in itertools.pairwise(grp)):
            for row in grp:
                row["mono"] = "up"


def make(dt: type) -> tuple[list[dict[str, object]], dict[str, float], int]:
    """Return the rows, the largest mirror error of each function and the count of dropped X."""
    eps = float(np.finfo(dt).eps)
    tiny = float(np.finfo(dt).tiny)
    rows: list[dict[str, object]] = []
    err: dict[str, float] = {}
    dropped = 0
    for name, (fo, fm, fx) in FUNCS.items():
        for ph, x in itertools.product(FASES, QUALITIES):
            ar = [float(dt(v)) for v in (x, *ph)]
            o = fo(*[mp.mpf(v) for v in ar])
            if o != 0 and abs(o) < tiny:
                continue
            with np.errstate(all="ignore"):
                mv = dt(0) if ar[0] == 0 else fm(dt, *[dt(v) for v in ar])
                try:
                    xv = float(fx(*ar))
                except (OverflowError, ValueError, ZeroDivisionError):
                    xv = float("nan")
            if 0.01 <= ar[0] < 1 and np.isfinite(xv):
                rel = abs(mp.mpf(xv) - o) / abs(o)
                if rel > FLUIDS_LIMIT:
                    msg = f"{name} {ar}: fluids {xv} differs from the oracle {o} (relative {rel})"
                    raise SystemExit(msg)
            sc = abs(o)
            if sc > 0:
                e = abs(float(mp.mpf(float(mv)) - o)) / (eps * float(sc))
                err[name] = max(err.get(name, 0.0), e)
            keep = np.isfinite(xv) and abs(xv - float(o)) <= 1e-6 * float(sc)
            dropped += 0 if keep else 1
            rows.append({"function": name, "a": ar, "error": "-", "o": o, "scale": sc,
                         "k": None, "x": xv if keep else None, "mono": "-"})
        rows.extend({"function": name, "a": [bx, *FASES[0]], "error": "InvalidInput:x",
                     "o": None, "scale": None, "k": None, "x": None, "mono": "-"}
                    for bx in BAD_X)
    set_k_and_mono(rows, err)
    return rows, err, dropped


def write(path: pathlib.Path, dt: type, date: str) -> None:
    """Write one data file."""
    rows, err, dropped = make(dt)
    versions = (f"python {platform.python_version()}, mpmath {mp.__version__}, "
                f"numpy {np.__version__}, fluids {fluids.__version__}")
    lines = [
        f"# generator: tools/oracle/gen_void_slip_2.py 1.0; {versions}; date {date}",
        (f"# type: {'f32' if dt is np.float32 else 'f64'}; eps = {float(np.finfo(dt).eps)!r}; "
         f"mpmath at {mp.mp.dps} digits"),
        "# Columns as tests/fixtures/values.tsv; args: x rho_liquid rho_gas mu_liquid mu_gas.",
        "# Route O: |y - o| <= k * eps * scale. Route X: |y - x| <= k * eps * scale + |x - o|.",
        "# Route P: mono up: the rows of one function with the same phases rise with x.",
        ("# k = the smallest power of two at least 4 times the largest mirror error, at least "
         f"{K_FLOOR}."),
        f"# Route X values dropped (farther than 1e-6 scale or none): {dropped}",
        "# Largest mirror error in units of eps * scale: "
        + ", ".join(f"{k} {v:.3g}" for k, v in sorted(err.items())),
        "\t".join(COLUMNS),
    ]
    for row in rows:
        o = row["o"]
        f = [row["function"], " ".join(text(v) for v in row["a"]), row["error"],
             "-" if o is None else text(float(o)),
             "-" if o is None else mp.nstr(o, 40, strip_zeros=False),
             "-" if o is None else text(float(row["scale"])),
             "-" if row["k"] is None else str(row["k"]), text(row["x"]), row["mono"]]
        lines.append("\t".join(str(v) for v in f))
    path.write_text("\n".join(lines) + "\n", encoding="utf-8")
    print(path.name, len(rows), "rows; mirror", {k: round(v, 2) for k, v in err.items()})


def main() -> None:
    """Write both data files."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    OUT.mkdir(parents=True, exist_ok=True)
    write(OUT / "void_slip_2.tsv", np.float64, args.date)
    write(OUT / "void_slip_2_f32.tsv", np.float32, args.date)


if __name__ == "__main__":
    main()
