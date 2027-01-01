# Copyright (c) 2026 Kevin J. Rice
"""Type dispatch and coverage of the Python number forms."""

from fractions import Fraction

import pyrmathfluidtwophase as fluid
import pytest


def test_exact_result() -> None:
    """Given rational inputs, when an exact form runs, then it returns a Fraction."""
    result = fluid.equilibrium_quality(Fraction(3), Fraction(2), Fraction(4))
    assert isinstance(result, Fraction)
    assert result == Fraction(1, 2)


def test_large_integer_is_refused() -> None:
    """Given 2^53+1, when rounding is required, then it is refused."""
    with pytest.raises((ValueError, OverflowError)):
        fluid.martinelli_parameter(2**53 + 1, 1)


def test_bool_is_refused() -> None:
    """Given a bool, when a real argument is required, then it is refused."""
    with pytest.raises(TypeError):
        fluid.martinelli_parameter(True, 1.0)
