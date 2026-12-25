"""Scenarios of tests/features/ada_uncertain_remaining.feature (pytest-bdd is not installed here).

The reference, bits, correlated, near-limit and unavailable scenarios run in
ada/tests/measured/measured_tests.adb (Reference_Rows and the blocks before it).
"""

import importlib.util
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parent.parent
_spec = importlib.util.spec_from_file_location(
    "check_ada_uncertain", ROOT / "tools" / "check_ada_uncertain.py"
)
assert _spec is not None
assert _spec.loader is not None
tool = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(tool)

SECOND_HALF = [
    "gronnerud_multiplier",
    "homogeneous_acceleration_pressure_change",
    "hydrostatic_gradient",
    "liquid_velocity",
    "lockhart_martinelli_gradient",
    "martinelli_parameter",
    "momentum_density",
    "muller_steinhagen_heck_gradient",
    "nicklin_wilkes_davidson_void_fraction",
    "nusselt_vertical_condensation_htc",
    "rouhani_axelsson_2_void_fraction",
    "rouhani_axelsson_void_fraction",
    "shah_condensation_htc",
    "slip_quality",
    "slip_ratio",
    "superficial_gas_velocity",
    "superficial_liquid_velocity",
    "thom_boiling_superheat",
    "thom_void_fraction",
    "total_superficial_velocity",
    "two_phase_froude_number",
    "two_phase_weber_number",
    "void_weighted_density",
]


def test_no_form_is_missing(capsys: pytest.CaptureFixture[str]) -> None:
    """Scenario: No form is missing."""
    assert tool.main(["x"]) == 0
    assert capsys.readouterr().out == ""


def test_the_exceptions_have_real_reasons() -> None:
    """Every exception entry names a reason that is not 'not written yet'."""
    assert tool.bad_exceptions(tool.EXCEPTIONS) == []
    assert set(tool.EXCEPTIONS) == {"phases"}


def test_every_new_form_has_an_ada_test_line() -> None:
    """Each new form has a value-bits line in the Ada measured tests."""
    text = (ROOT / "ada" / "tests" / "measured" / "measured_tests.adb").read_text()
    for name in SECOND_HALF:
        assert f'"{name}"' in text
