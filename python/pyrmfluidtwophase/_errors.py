# Copyright (c) 2026 Kevin J. Rice
"""Error classes: one per kind of C status."""

import enum

from ._native import Detail, load

POSITION_BASE = 256
FIELDS = ("expected", "found", "index", "expected_value", "found_value")


class ErrorKind(enum.IntEnum):
    """The kinds of the C status."""

    INVALID_INPUT = 1
    NO_VALUE = 2
    NULL_POINTER = 3
    PANIC = 4
    UNKNOWN_ERROR = 5


class FluidTwophaseError(Exception):
    """Base class: a C call returned a status other than 0."""

    def __init__(self, status: int, detail: Detail) -> None:
        """Read the status and the detail struct of the failed call."""
        self.status = status
        self.kind = load().rm_fluidtwophase_error_kind(status)
        self.kind_name = load().rm_fluidtwophase_error_kind_name(status).decode()
        self.name = detail.field.decode()
        self.reason = detail.reason.decode()
        self.position = (status >> 8) - 1 if status >= POSITION_BASE else None
        for field in FIELDS:
            value = getattr(detail, field) if detail.set & self._bit(field) else None
            setattr(self, field, value)
        super().__init__(f"{self.kind_name}: {self.name}: {self.reason}")

    @staticmethod
    def _bit(field: str) -> int:
        """Return the bit that `set` uses for a number field."""
        return 1 << FIELDS.index(field)


class InvalidInputError(FluidTwophaseError, ValueError):
    """Kind 1: an input is outside its domain."""


class NoValueError(FluidTwophaseError, ArithmeticError):
    """Kind 2: the result has no value."""


class NullPointerError(FluidTwophaseError, ValueError):
    """Kind 3: a required pointer is null."""


class PanicError(FluidTwophaseError):
    """Kind 4: the library panicked."""


class UnknownError(FluidTwophaseError):
    """Kind 5: an error of an unknown kind."""


CLASSES = {
    ErrorKind.INVALID_INPUT: InvalidInputError,
    ErrorKind.NO_VALUE: NoValueError,
    ErrorKind.NULL_POINTER: NullPointerError,
    ErrorKind.PANIC: PanicError,
    ErrorKind.UNKNOWN_ERROR: UnknownError,
}


def check(code: int, detail: Detail) -> None:
    """Raise the class of the kind of `code`, unless `code` is 0."""
    if code == 0:
        return
    kind = load().rm_fluidtwophase_error_kind(code)
    cls = CLASSES.get(kind, FluidTwophaseError)
    raise cls(code, detail)
