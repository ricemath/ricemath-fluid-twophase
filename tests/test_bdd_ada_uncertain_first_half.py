"""Scenarios of tests/features/ada_uncertain_first_half.feature (pytest-bdd is not installed here).

The value, gradient, correlated and near-limit scenarios run in
ada/tests/measured/measured_tests.adb.
"""

import importlib.util
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
_spec = importlib.util.spec_from_file_location(
    "check_ada_uncertain", ROOT / "tools" / "check_ada_uncertain.py"
)
assert _spec is not None
assert _spec.loader is not None
tool = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(tool)

# The 24 names written in this task: the first half (rounded up) of the 48 names that were missing.
FIRST_HALF = [
    "acceleration_pressure_change",
    "chen_enhancement_factor",
    "chen_suppression_factor",
    "chisholm_b_coefficient",
    "chisholm_b_gradient",
    "chisholm_b_multiplier",
    "chisholm_gas_multiplier",
    "chisholm_liquid_multiplier",
    "cooper_pool_boiling_htc",
    "critical_mass_flux_leung",
    "critical_pressure_ratio_leung",
    "critical_slip_ratio_fauske",
    "critical_slip_ratio_moody",
    "dix_void_fraction",
    "drift_flux_quality",
    "drift_flux_void_fraction",
    "equilibrium_quality",
    "fitting_multiplier_chisholm",
    "fitting_multiplier_homogeneous",
    "friction_gradient",
    "friedel_multiplier",
    "gas_velocity",
    "gregory_scott_void_fraction",
    "gronnerud_gradient",
]


def test_the_first_half_is_written() -> None:
    """Scenario: The first half is written."""
    assert len(FIRST_HALF) == 24
    assert sorted(FIRST_HALF) == FIRST_HALF
    missing, bad = tool.check(tool.DEFAULT_HEADER, tool.DEFAULT_ADA)
    assert bad == []
    assert [n for n in missing if n in FIRST_HALF] == []
    assert missing == []  # the second half was written by the next task


def test_every_new_form_has_an_ada_test_line() -> None:
    """Each new form has a value-bits line in the Ada measured tests."""
    text = (ROOT / "ada" / "tests" / "measured" / "measured_tests.adb").read_text()
    for name in FIRST_HALF:
        assert f'"{name}"' in text
