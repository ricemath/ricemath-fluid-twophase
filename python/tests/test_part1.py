"""Tests of the package over the C library: bits of the Rust core, errors, stubs, version."""

import ast
import inspect
import os
import re
import struct
import subprocess
import sys
from pathlib import Path

import pytest
import ricemath_fluid_twophase as package
from ricemath_fluid_twophase import InvalidInputError, Phases

ROOT = Path(__file__).resolve().parents[2]
PHASES = Phases(1000.0, 1.2, 1e-3, 1e-5)
# Each row: function, arguments, 64-bit hex of the Rust core, 32-bit hex of the Rust core.
# The hex values come from one run of the Rust functions of the crate at these inputs
# (`to_bits`); a 32-bit input is the 64-bit input rounded to f32. They are not computed here.
CASES = [
    (
        "slip_void_fraction",
        (
            0.3,
            PHASES,
            1.5,
        ),
        "3fefddbcccf69150",
        "3f7eede6",
    ),
    (
        "slip_void_fraction",
        (
            0.7,
            PHASES,
            2.0,
        ),
        "3feff7952552aef4",
        "3f7fbcaa",
    ),
    (
        "homogeneous_void_fraction",
        (
            0.3,
            PHASES,
        ),
        "3fefe9205ec309b4",
        "3f7f4903",
    ),
    (
        "homogeneous_void_fraction",
        (
            0.8,
            PHASES,
        ),
        "3feffd8b0b07c125",
        "3f7fec59",
    ),
    (
        "homogeneous_density",
        (
            0.3,
            PHASES,
        ),
        "400fe9205ec309b3",
        "407f4903",
    ),
    (
        "homogeneous_density",
        (
            0.8,
            PHASES,
        ),
        "3ff7fe284845d0db",
        "3fbff142",
    ),
    (
        "mcadams_viscosity",
        (
            0.3,
            PHASES,
        ),
        "3f0113e9b80511ea",
        "38089f4d",
    ),
    (
        "mcadams_viscosity",
        (
            0.8,
            PHASES,
        ),
        "3eea2626a9682979",
        "37513135",
    ),
    (
        "lockhart_martinelli_xtt",
        (
            0.3,
            PHASES,
        ),
        "3fbe2177b58abfc4",
        "3df10bbe",
    ),
    (
        "lockhart_martinelli_xtt",
        (
            0.6,
            PHASES,
        ),
        "3fa383f42e2cf66f",
        "3d1c1fa1",
    ),
    (
        "martinelli_parameter",
        (
            100.0,
            400.0,
        ),
        "3fe0000000000000",
        "3f000000",
    ),
    (
        "martinelli_parameter",
        (
            250.0,
            30.0,
        ),
        "4007181116f43fe3",
        "4038c088",
    ),
    (
        "chisholm_liquid_multiplier",
        (
            0.5,
            20.0,
        ),
        "4046800000000000",
        "42340000",
    ),
    (
        "chisholm_liquid_multiplier",
        (
            2.0,
            5.0,
        ),
        "400e000000000000",
        "40700000",
    ),
    (
        "chisholm_gas_multiplier",
        (
            0.5,
            20.0,
        ),
        "4026800000000000",
        "41340000",
    ),
    (
        "chisholm_gas_multiplier",
        (
            2.0,
            5.0,
        ),
        "402e000000000000",
        "41700000",
    ),
    (
        "lockhart_martinelli_gradient",
        (
            100.0,
            400.0,
            20.0,
        ),
        "40b1940000000000",
        "458ca000",
    ),
    (
        "lockhart_martinelli_gradient",
        (
            50.0,
            200.0,
            12.0,
        ),
        "4096a80000000000",
        "44b54000",
    ),
    (
        "chisholm_b_coefficient",
        (
            5.0,
            500.0,
        ),
        "4013333333333333",
        "4099999a",
    ),
    (
        "chisholm_b_coefficient",
        (
            12.0,
            1000.0,
        ),
        "3ffc000000000000",
        "3fe00000",
    ),
    (
        "chisholm_b_multiplier",
        (
            0.3,
            100.0,
            400.0,
            500.0,
        ),
        "4014292ff7b67b7a",
        "40a14980",
    ),
    (
        "chisholm_b_multiplier",
        (
            0.6,
            150.0,
            300.0,
            1200.0,
        ),
        "3fffb976082eda4c",
        "3ffdcbb2",
    ),
    (
        "chisholm_b_gradient",
        (
            0.3,
            100.0,
            400.0,
            500.0,
        ),
        "407f805af30d20ef",
        "43fc02d8",
    ),
    (
        "chisholm_b_gradient",
        (
            0.6,
            150.0,
            300.0,
            1200.0,
        ),
        "407296ab28cb73e9",
        "4394b55a",
    ),
    (
        "drift_flux_quality",
        (
            0.6,
            PHASES,
            500.0,
            1.2,
            0.1,
        ),
        "3f6d6685c2b0cfa6",
        "3b6b3430",
    ),
    (
        "drift_flux_quality",
        (
            0.3,
            PHASES,
            800.0,
            1.1,
            0.2,
        ),
        "3f47c146cd5919de",
        "3a3e0a37",
    ),
    (
        "total_superficial_velocity",
        (
            0.3,
            PHASES,
            500.0,
        ),
        "405f566666666666",
        "42fab332",
    ),
    (
        "total_superficial_velocity",
        (
            0.6,
            PHASES,
            800.0,
        ),
        "4079051eb851eb85",
        "43c828f6",
    ),
    (
        "superficial_gas_velocity",
        (
            0.3,
            PHASES,
            500.0,
        ),
        "405f400000000000",
        "42f9ffff",
    ),
    (
        "superficial_gas_velocity",
        (
            0.6,
            PHASES,
            800.0,
        ),
        "4079000000000000",
        "43c80000",
    ),
    (
        "superficial_liquid_velocity",
        (
            0.3,
            PHASES,
            500.0,
        ),
        "3fd6666666666666",
        "3eb33333",
    ),
    (
        "superficial_liquid_velocity",
        (
            0.6,
            PHASES,
            800.0,
        ),
        "3fd47ae147ae147b",
        "3ea3d709",
    ),
    (
        "equilibrium_quality",
        (
            900.0,
            100.0,
            2000.0,
        ),
        "3fdaf286bca1af28",
        "3ed79436",
    ),
    (
        "equilibrium_quality",
        (
            1500.0,
            200.0,
            2500.0,
        ),
        "3fe21642c8590b21",
        "3f10b216",
    ),
    (
        "slip_quality",
        (
            0.6,
            PHASES,
            1.5,
        ),
        "3f660f1036548200",
        "3b307883",
    ),
    (
        "slip_quality",
        (
            0.4,
            PHASES,
            2.0,
        ),
        "3f5a2c2a87c51ca0",
        "3ad16154",
    ),
    (
        "slip_ratio",
        (
            0.3,
            0.6,
            PHASES,
        ),
        "406dc30c30c30c31",
        "436e1860",
    ),
    (
        "slip_ratio",
        (
            0.5,
            0.9,
            PHASES,
        ),
        "405725ed097b425d",
        "42b92f6b",
    ),
    (
        "friedel_multiplier",
        (
            0.3,
            PHASES,
            0.0589,
            500.0,
            0.05,
            0.02,
            0.025,
            9.80665,
        ),
        "406792c1488a5d04",
        "433c960a",
    ),
    (
        "friedel_multiplier",
        (
            0.6,
            PHASES,
            0.07,
            800.0,
            0.1,
            0.03,
            0.02,
            9.81,
        ),
        "4074357a66cbeeda",
        "43a1abd4",
    ),
    (
        "two_phase_froude_number",
        (
            500.0,
            1000.0,
            0.05,
            9.80665,
        ),
        "3fe050c1f29f0f0b",
        "3f02860f",
    ),
    (
        "two_phase_froude_number",
        (
            800.0,
            500.0,
            0.1,
            9.81,
        ),
        "4004e06c8f014e07",
        "40270365",
    ),
    (
        "two_phase_weber_number",
        (
            500.0,
            1000.0,
            0.05,
            0.0589,
        ),
        "406a872be5ec01bd",
        "43543960",
    ),
    (
        "two_phase_weber_number",
        (
            800.0,
            500.0,
            0.1,
            0.07,
        ),
        "409c924924924924",
        "44e49249",
    ),
]


@pytest.mark.parametrize(("name", "args", "hex64", "hex32"), CASES)
def test_bits_of_rust_core(name: str, args: tuple, hex64: str, hex32: str) -> None:
    """Both precisions return the bits of the Rust core."""
    got64 = getattr(package, name)(*args)
    assert f"{struct.unpack('<Q', struct.pack('<d', got64))[0]:x}" == hex64
    got32 = getattr(package, name + "_f32")(*args)
    assert f"{struct.unpack('<I', struct.pack('<f', got32))[0]:x}" == hex32


# One error case per module: function, arguments, status, field, position.
ERRORS = [
    ("homogeneous_void_fraction", (1.5, PHASES), 257, "x", 0),
    ("martinelli_parameter", (-1.0, 400.0), 257, "dp_liquid", 0),
    ("slip_ratio", (0.3, 2.0, PHASES), 513, "alpha", 1),
    ("two_phase_froude_number", (500.0, 1000.0, -0.05, 9.80665), 769, "diameter", 2),
]


@pytest.mark.parametrize(("name", "args", "status", "field", "position"), ERRORS)
@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_error_class(
    name: str, args: tuple, status: int, field: str, position: int, suffix: str,
) -> None:
    """An invalid input raises the class with status, name, reason and position."""
    with pytest.raises(InvalidInputError) as caught:
        getattr(package, name + suffix)(*args)
    error = caught.value
    assert isinstance(error, ValueError)
    assert (error.status, error.name, error.position) == (status, field, position)
    assert error.kind == 1
    assert error.kind_name == "invalid_input"
    assert error.reason


def test_stub_names_and_parameters() -> None:
    """Every name of `__all__` is in the stub, functions with the same parameter names."""
    tree = ast.parse((Path(package.__file__).with_suffix(".pyi")).read_text())
    stub = {
        node.name: [a.arg for a in node.args.args]
        for node in tree.body
        if isinstance(node, ast.FunctionDef)
    }
    stub.update({node.name: None for node in tree.body if isinstance(node, ast.ClassDef)})
    stub["__version__"] = None
    for name in package.__all__:
        assert name in stub, name
        member = getattr(package, name)
        if inspect.isfunction(member):
            assert list(inspect.signature(member).parameters) == stub[name], name


def test_version_is_cargo_version() -> None:
    """The version of the C library is the version of `Cargo.toml`."""
    text = (ROOT / "Cargo.toml").read_text()
    match = re.search(r'^version = "([^"]+)"', text, re.MULTILINE)
    assert match
    assert package.__version__ == match.group(1)


def test_missing_library_fails_import(tmp_path: Path) -> None:
    """A missing library file makes the import fail with `LibraryNotFoundError`."""
    environment = {**os.environ, "RICEMATH_FLUID_TWOPHASE_LIB": str(tmp_path / "missing.so")}
    code = "import ricemath_fluid_twophase"
    done = subprocess.run(
        [sys.executable, "-c", code], env=environment, capture_output=True, text=True, check=False,
    )
    assert done.returncode != 0
    assert "LibraryNotFoundError" in done.stderr
