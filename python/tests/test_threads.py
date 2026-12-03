# Copyright (c) 2026 Kevin J. Rice
"""Concurrent calls must give the serial result bits and error details."""

import time
from concurrent.futures import ThreadPoolExecutor

from ricemath_fluid_twophase import FluidTwophaseError

from .test_replay import TABLE, ReplayRow, bits, call_function, load_rows

WORKERS = 8
REPEATS = 4
LIMIT_SECONDS = 20


def snapshot(row: ReplayRow) -> tuple[object, ...]:
    """Capture result bits or the complete public error information."""
    try:
        return (bits(call_function(row)()),)
    except FluidTwophaseError as error:
        return (
            type(error),
            error.status,
            error.name,
            error.kind,
            error.kind_name,
            error.position,
            error.reason,
            error.expected,
            error.found,
            error.index,
            error.expected_value,
            error.found_value,
        )


def check_batch(rows: list[ReplayRow], expected: list[tuple[object, ...]]) -> None:
    """Compare a batch of calls with serial snapshots, preserving row order."""
    for row, result in zip(rows, expected, strict=True):
        assert snapshot(row) == result, f"{row['case']} {row['precision']} {row['function']}"


def test_threads_equal_serial_bits() -> None:
    """Given every R row, when eight threads call four times, then serial bits match."""
    started = time.monotonic()
    rows, count = load_rows()
    assert rows
    assert len(rows) == count
    assert {(row["precision"], row["function"]) for row in rows} == {
        (precision, number) for precision in ("f64", "f32") for number in range(len(TABLE))
    }
    serial = [snapshot(row) for row in rows]
    assert any(row["status"] != 0 for row in rows), "error cases must run concurrently too"
    repeated = rows * REPEATS
    expected = serial * REPEATS
    # The C library has no state. Each call makes its own detail struct, and
    # ctypes.CDLL releases the Python lock (GIL) while the native call runs.
    with ThreadPoolExecutor(max_workers=WORKERS) as pool:
        list(
            pool.map(
                check_batch,
                [repeated[i::WORKERS] for i in range(WORKERS)],
                [expected[i::WORKERS] for i in range(WORKERS)],
            ),
        )
    assert time.monotonic() - started < LIMIT_SECONDS
