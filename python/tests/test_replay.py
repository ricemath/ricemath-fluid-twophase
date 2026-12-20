# Copyright (c) 2026 Kevin J. Rice
"""Part 3: replay of every fixture row through the package with the bits of the Rust core."""

import functools
import os
import struct
from collections.abc import Callable
from pathlib import Path
from typing import TypedDict

import pyrmathfluidtwophase as package
import pytest
from pyrmathfluidtwophase import FluidTwophaseError, Phases

VARIABLE = "RICEMATH_FLUID_TWOPHASE_RESULTS"
MAX_REPORTED = 10
COLUMNS = 8
PHASE_VALUES = 4

# Function number -> (name, kinds). `d` is one real argument; `p` is four values of a Phases.
# The numbers and the order are those of the function list of the reference stream.
BASE_TABLE: tuple[tuple[str, str], ...] = (
    ("homogeneous_void_fraction", "dp"),
    ("homogeneous_density", "dp"),
    ("mcadams_viscosity", "dp"),
    ("lockhart_martinelli_xtt", "dp"),
    ("slip_void_fraction", "dpd"),
    ("zivi_void_fraction", "dp"),
    ("chisholm_void_fraction", "dp"),
    ("smith_void_fraction", "dp"),
    ("armand_void_fraction", "dp"),
    ("lockhart_martinelli_void_fraction", "dp"),
    ("martinelli_parameter", "dd"),
    ("chisholm_liquid_multiplier", "dd"),
    ("chisholm_gas_multiplier", "dd"),
    ("lockhart_martinelli_gradient", "ddd"),
    ("equilibrium_quality", "ddd"),
    ("two_phase_froude_number", "dddd"),
    ("two_phase_weber_number", "dddd"),
    ("friction_gradient", "dddd"),
    ("muller_steinhagen_heck_gradient", "ddd"),
    ("superficial_gas_velocity", "dpd"),
    ("superficial_liquid_velocity", "dpd"),
    ("slip_quality", "dpd"),
    ("slip_ratio", "ddp"),
    ("friedel_multiplier", "dpdddddd"),
    ("void_weighted_density", "dp"),
    ("momentum_density", "ddp"),
    ("hydrostatic_gradient", "dpdd"),
    ("gas_velocity", "ddpd"),
    ("liquid_velocity", "ddpd"),
    ("drift_flux_void_fraction", "dpddd"),
    ("rouhani_axelsson_void_fraction", "dpddd"),
    ("chisholm_b_coefficient", "dd"),
    ("chisholm_b_multiplier", "dddd"),
    ("chisholm_b_gradient", "dddd"),
    ("drift_flux_quality", "dpddd"),
    ("total_superficial_velocity", "dpd"),
    ("fauske_void_fraction", "dp"),
    ("huq_loth_void_fraction", "dp"),
    ("baroczy_void_fraction", "dp"),
    ("gronnerud_multiplier", "dpddd"),
    ("gronnerud_gradient", "dpdddd"),
    ("gregory_scott_void_fraction", "dp"),
    ("nicklin_wilkes_davidson_void_fraction", "dpddd"),
    ("dix_void_fraction", "dpddd"),
    ("rouhani_axelsson_2_void_fraction", "dpdddd"),
    ("acceleration_pressure_change", "dddpddp"),
    ("homogeneous_acceleration_pressure_change", "ddpdp"),
)

# The expansion stream also covers functions outside the release 0.1 fresh-point set.
TABLE: tuple[tuple[str, str], ...] = (
    *BASE_TABLE,
    ("thom_void_fraction", "dd"),
    ("thom_boiling_superheat", "dd"),
    ("cooper_pool_boiling_htc", "dddd"),
    ("chen_enhancement_factor", "d"),
    ("chen_suppression_factor", "d"),
    ("nusselt_vertical_condensation_htc", "dddddddd"),
    ("shah_condensation_htc", "ddd"),
    ("critical_pressure_ratio_leung", "d"),
    ("critical_mass_flux_leung", "ddd"),
    ("critical_slip_ratio_fauske", "dd"),
    ("critical_slip_ratio_moody", "dd"),
    ("fitting_multiplier_homogeneous", "ddd"),
    ("fitting_multiplier_chisholm", "dddd"),
)


class ReplayRow(TypedDict):
    """Decoded fields of one native reference result."""

    precision: str
    function: int
    case: str
    arguments: list[float]
    results: list[str]
    status: int
    detail: str


def bits(value: float) -> str:
    """Return the 64-bit pattern of a real as 16 hex digits."""
    return struct.pack(">d", value).hex()


def real(pattern: str) -> float:
    """Return the real of a 16-digit hex bit pattern."""
    if len(pattern) != 16 or any(c not in "0123456789abcdef" for c in pattern):
        message = f"bad f64 bit pattern: {pattern!r}"
        raise ValueError(message)
    return struct.unpack(">d", bytes.fromhex(pattern))[0]


def decode_line(line: str) -> ReplayRow:
    """Split one `R` line into its fields; the arguments are decoded to reals."""
    columns = line.split("\t")
    if len(columns) != COLUMNS or columns[0] != "R":
        message = f"bad result line: {line!r}"
        raise ValueError(message)
    _, precision, function, case, arguments, results, status, detail = columns
    if precision not in {"f64", "f32"} or not function.isdecimal():
        message = f"bad precision or function number: {line!r}"
        raise ValueError(message)
    if results != "-":
        for pattern in results.split():
            real(pattern)
    return {
        "precision": precision,
        "function": int(function),
        "case": case,
        "arguments": [real(p) for p in arguments.split()],
        "results": results.split() if results != "-" else [],
        "status": int(status),
        "detail": "" if detail == "-" else detail,
    }


def read_results() -> tuple[list[ReplayRow], int | None]:
    """Read the file named by the variable: the decoded `R` lines and the `END` count."""
    name = os.environ.get(VARIABLE)
    if not name:
        pytest.fail(f"{VARIABLE} is not set: the pytest step writes the result file and names it")
    lines = Path(name).read_text(encoding="utf-8").splitlines()
    if not lines or not lines[-1].startswith("END "):
        pytest.fail("the result stream must end with END <count>")
    trailer = lines[-1].split()
    if len(trailer) != 2 or not trailer[1].isdecimal():
        pytest.fail("bad END count in the result stream")
    return [decode_line(line) for line in lines[:-1]], int(trailer[1])


@functools.cache
def load_rows() -> tuple[list[ReplayRow], int | None]:
    """Return the rows of the result file, read once."""
    return read_results()


def package_arguments(kinds: str, values: list[float]) -> list[object]:
    """Group the flat reals of a line into reals and `Phases` by the kinds."""
    out: list[object] = []
    at = 0
    for kind in kinds:
        if kind == "p":
            out.append(Phases(*values[at : at + PHASE_VALUES]))
            at += PHASE_VALUES
        else:
            out.append(values[at])
            at += 1
    if at != len(values):
        message = f"{len(values)} values for kinds {kinds}"
        raise ValueError(message)
    return out


def call_function(row: ReplayRow) -> Callable[[], float]:
    """Return the package call (the `_f32` twin for an f32 line) of a decoded line."""
    name, kinds = TABLE[row["function"]]
    function = getattr(package, name + ("_f32" if row["precision"] == "f32" else ""))
    arguments = package_arguments(kinds, row["arguments"])
    return lambda: function(*arguments)


def compare_call(row: ReplayRow) -> str | None:
    """Make the call of one line; return None when it equals the line, else the difference."""
    try:
        value = call_function(row)()
    except FluidTwophaseError as error:
        if (error.status, error.name) == (row["status"], row["detail"]):
            return None
        return f"want {row['status']}/{row['detail']}, got error {error.status}/{error.name}"
    if row["status"] != 0:
        return f"want error {row['status']}/{row['detail']}, got value {bits(value)}"
    if row["detail"]:
        return f"want detail {row['detail']}, got an empty success detail"
    if [bits(value)] != row["results"]:
        return f"want {row['results']}, got {bits(value)}"
    return None


def differences(rows: list[ReplayRow]) -> list[str]:
    """Return the differences of the lines, each with its case, in file order."""
    found = []
    for row in rows:
        problem = compare_call(row)
        if problem is not None:
            name = TABLE[row["function"]][0]
            found.append(f"{row['case']} {row['precision']} {name}: {problem}")
    return found


def test_fixture_rows_replay() -> None:
    """Every `R` line gives the same status, result bits and detail field in the package."""
    rows, _ = load_rows()
    assert rows, "no R line"
    found = differences(rows)
    shown = "\n".join(found[:MAX_REPORTED])
    assert not found, f"{len(found)} of {len(rows)} lines differ; first {MAX_REPORTED}:\n{shown}"


def test_every_function_covered() -> None:
    """Every function of the file has a table entry, and the `R` count equals `END`."""
    rows, end = load_rows()
    numbers = {row["function"] for row in rows}
    missing = sorted(n for n in numbers if not 0 <= n < len(TABLE))
    assert not missing, f"function numbers without a table entry: {missing}"
    assert numbers == set(range(len(TABLE))), "some table function has no line in the file"
    covered = {(row["precision"], row["function"]) for row in rows}
    expected = {(precision, number) for precision in ("f64", "f32") for number in range(len(TABLE))}
    assert covered == expected, f"missing precision/function pairs: {sorted(expected - covered)}"
    absent = [
        name + suffix
        for name, _ in TABLE
        for suffix in ("", "_f32")
        if not callable(getattr(package, name + suffix, None))
    ]
    assert not absent, f"table names without a package function: {absent}"
    assert end is not None, "the file has no single END line"
    assert len(rows) == end, f"{len(rows)} R lines, END {end}"


def test_missing_results_variable(monkeypatch: pytest.MonkeyPatch) -> None:
    """An unset results variable fails explicitly, even if rows were previously cached."""
    monkeypatch.delenv(VARIABLE, raising=False)
    with pytest.raises(pytest.fail.Exception, match=VARIABLE):
        read_results()


@pytest.mark.parametrize("pattern", ["", "0", "g" * 16, "0" * 18])
def test_invalid_bit_pattern(pattern: str) -> None:
    """Reject damaged patterns instead of silently accepting a malformed stream."""
    with pytest.raises(ValueError, match="bad f64 bit pattern"):
        real(pattern)


def test_compare_detects_changed_results() -> None:
    """A changed expected result, status or error field cannot pass the replay helper."""
    rows, _ = load_rows()
    success = next(row for row in rows if row["status"] == 0)
    error = next(row for row in rows if row["status"] != 0)
    changed_bits = f"{int(success['results'][0], 16) ^ 1:016x}"
    changed = success.copy()
    changed["results"] = [changed_bits]
    assert compare_call(changed) is not None
    changed = success.copy()
    changed["status"] = error["status"]
    assert compare_call(changed) is not None
    changed = success.copy()
    changed["detail"] = "_changed"
    assert compare_call(changed) is not None
    changed = error.copy()
    changed["status"] = 0
    assert compare_call(changed) is not None
    changed = error.copy()
    changed["detail"] += "_changed"
    assert compare_call(changed) is not None
