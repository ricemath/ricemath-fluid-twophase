# Copyright (c) 2026 Kevin J. Rice
"""Tests of the package over the C library: bits of the Rust core, errors, stubs, version."""

import ast
import inspect
import multiprocessing
import re
import struct
from pathlib import Path

import pyrmathfluidtwophase as package
import pytest
from pyrmathfluidtwophase import InvalidInputError, Phases

ROOT = Path(__file__).resolve().parents[2]
MISSING_EXIT = 7
PHASES = Phases(1000.0, 1.2, 1e-3, 1e-5)
# Inputs of two valid calls per function: numbers, and P for PHASES.
INPUTS = {
    "slip_void_fraction": ("0.3 P 1.5", "0.7 P 2.0"),
    "homogeneous_void_fraction": ("0.3 P", "0.8 P"),
    "homogeneous_density": ("0.3 P", "0.8 P"),
    "mcadams_viscosity": ("0.3 P", "0.8 P"),
    "lockhart_martinelli_xtt": ("0.3 P", "0.6 P"),
    "martinelli_parameter": ("100.0 400.0", "250.0 30.0"),
    "chisholm_liquid_multiplier": ("0.5 20.0", "2.0 5.0"),
    "chisholm_gas_multiplier": ("0.5 20.0", "2.0 5.0"),
    "lockhart_martinelli_gradient": ("100.0 400.0 20.0", "50.0 200.0 12.0"),
    "chisholm_b_coefficient": ("5.0 500.0", "12.0 1000.0"),
    "chisholm_b_multiplier": ("0.3 100.0 400.0 500.0", "0.6 150.0 300.0 1200.0"),
    "chisholm_b_gradient": ("0.3 100.0 400.0 500.0", "0.6 150.0 300.0 1200.0"),
    "drift_flux_quality": ("0.6 P 500.0 1.2 0.1", "0.3 P 800.0 1.1 0.2"),
    "total_superficial_velocity": ("0.3 P 500.0", "0.6 P 800.0"),
    "superficial_gas_velocity": ("0.3 P 500.0", "0.6 P 800.0"),
    "superficial_liquid_velocity": ("0.3 P 500.0", "0.6 P 800.0"),
    "equilibrium_quality": ("900.0 100.0 2000.0", "1500.0 200.0 2500.0"),
    "slip_quality": ("0.6 P 1.5", "0.4 P 2.0"),
    "slip_ratio": ("0.3 0.6 P", "0.5 0.9 P"),
    "friedel_multiplier": (
        "0.3 P 0.0589 500.0 0.05 0.02 0.025 9.80665",
        "0.6 P 0.07 800.0 0.1 0.03 0.02 9.81",
    ),
    "two_phase_froude_number": ("500.0 1000.0 0.05 9.80665", "800.0 500.0 0.1 9.81"),
    "two_phase_weber_number": ("500.0 1000.0 0.05 0.0589", "800.0 500.0 0.1 0.07"),
}
# Rows: function, index of the input, 64-bit hex, 32-bit hex of the Rust core. The hex values come
# from one run of the Rust functions of the crate at these inputs (`to_bits`); the 32-bit input is
# the 64-bit input rounded to f32. They are not computed here.
BITS = [
    ("slip_void_fraction", 0, "3fefddbcccf69150", "3f7eede6"),
    ("slip_void_fraction", 1, "3feff7952552aef4", "3f7fbcaa"),
    ("homogeneous_void_fraction", 0, "3fefe9205ec309b4", "3f7f4903"),
    ("homogeneous_void_fraction", 1, "3feffd8b0b07c125", "3f7fec59"),
    ("homogeneous_density", 0, "400fe9205ec309b3", "407f4903"),
    ("homogeneous_density", 1, "3ff7fe284845d0db", "3fbff142"),
    ("mcadams_viscosity", 0, "3f0113e9b80511ea", "38089f4d"),
    ("mcadams_viscosity", 1, "3eea2626a9682979", "37513135"),
    ("lockhart_martinelli_xtt", 0, "3fbe2177b58abfc4", "3df10bbe"),
    ("lockhart_martinelli_xtt", 1, "3fa383f42e2cf66f", "3d1c1fa1"),
    ("martinelli_parameter", 0, "3fe0000000000000", "3f000000"),
    ("martinelli_parameter", 1, "4007181116f43fe3", "4038c088"),
    ("chisholm_liquid_multiplier", 0, "4046800000000000", "42340000"),
    ("chisholm_liquid_multiplier", 1, "400e000000000000", "40700000"),
    ("chisholm_gas_multiplier", 0, "4026800000000000", "41340000"),
    ("chisholm_gas_multiplier", 1, "402e000000000000", "41700000"),
    ("lockhart_martinelli_gradient", 0, "40b1940000000000", "458ca000"),
    ("lockhart_martinelli_gradient", 1, "4096a80000000000", "44b54000"),
    ("chisholm_b_coefficient", 0, "4013333333333333", "4099999a"),
    ("chisholm_b_coefficient", 1, "3ffc000000000000", "3fe00000"),
    ("chisholm_b_multiplier", 0, "4014292ff7b67b7a", "40a14980"),
    ("chisholm_b_multiplier", 1, "3fffb976082eda4c", "3ffdcbb2"),
    ("chisholm_b_gradient", 0, "407f805af30d20ef", "43fc02d8"),
    ("chisholm_b_gradient", 1, "407296ab28cb73e9", "4394b55a"),
    ("drift_flux_quality", 0, "3f6d6685c2b0cfa6", "3b6b3430"),
    ("drift_flux_quality", 1, "3f47c146cd5919de", "3a3e0a37"),
    ("total_superficial_velocity", 0, "405f566666666666", "42fab332"),
    ("total_superficial_velocity", 1, "4079051eb851eb85", "43c828f6"),
    ("superficial_gas_velocity", 0, "405f400000000000", "42f9ffff"),
    ("superficial_gas_velocity", 1, "4079000000000000", "43c80000"),
    ("superficial_liquid_velocity", 0, "3fd6666666666666", "3eb33333"),
    ("superficial_liquid_velocity", 1, "3fd47ae147ae147b", "3ea3d709"),
    ("equilibrium_quality", 0, "3fdaf286bca1af28", "3ed79436"),
    ("equilibrium_quality", 1, "3fe21642c8590b21", "3f10b216"),
    ("slip_quality", 0, "3f660f1036548200", "3b307883"),
    ("slip_quality", 1, "3f5a2c2a87c51ca0", "3ad16154"),
    ("slip_ratio", 0, "406dc30c30c30c31", "436e1860"),
    ("slip_ratio", 1, "405725ed097b425d", "42b92f6b"),
    ("friedel_multiplier", 0, "406792c1488a5d04", "433c960a"),
    ("friedel_multiplier", 1, "4074357a66cbeeda", "43a1abd4"),
    ("two_phase_froude_number", 0, "3fe050c1f29f0f0b", "3f02860f"),
    ("two_phase_froude_number", 1, "4004e06c8f014e07", "40270365"),
    ("two_phase_weber_number", 0, "406a872be5ec01bd", "43543960"),
    ("two_phase_weber_number", 1, "409c924924924924", "44e49249"),
]


def expect(*, ok: bool, what: object) -> None:
    """Fail the test with `what` unless `ok`."""
    if not ok:
        pytest.fail(str(what))


def arguments(text: str) -> list[object]:
    """Read an input row of `INPUTS`."""
    return [PHASES if word == "P" else float(word) for word in text.split()]


@pytest.mark.parametrize(("name", "index", "hex64", "hex32"), BITS)
def test_bits_of_rust_core(name: str, index: int, hex64: str, hex32: str) -> None:
    """Both precisions return the bits of the Rust core."""
    args = arguments(INPUTS[name][index])
    got64 = getattr(package, name)(*args)
    expect(ok=f"{struct.unpack('<Q', struct.pack('<d', got64))[0]:x}" == hex64, what=name)
    got32 = getattr(package, name + "_f32")(*args)
    expect(ok=f"{struct.unpack('<I', struct.pack('<f', got32))[0]:x}" == hex32, what=name)


# One error case per module: function, arguments, status, field, position.
ERRORS = [
    ("homogeneous_void_fraction", (1.5, PHASES), 257, "x", 0),
    ("martinelli_parameter", (-1.0, 400.0), 257, "dp_liquid", 0),
    ("slip_ratio", (0.3, 2.0, PHASES), 513, "alpha", 1),
    ("two_phase_froude_number", (500.0, 1000.0, -0.05, 9.80665), 769, "diameter", 2),
]


@pytest.mark.parametrize(("name", "args", "status", "field", "position"), ERRORS)
def test_error_class(name: str, args: tuple, status: int, field: str, position: int) -> None:
    """An invalid input raises the class with status, name, reason and position."""
    for suffix in ("", "_f32"):
        with pytest.raises(InvalidInputError) as caught:
            getattr(package, name + suffix)(*args)
        error = caught.value
        expect(ok=isinstance(error, ValueError), what="not a ValueError")
        expect(
            ok=(error.status, error.name, error.position) == (status, field, position),
            what=error,
        )
        expect(ok=(error.kind, error.kind_name) == (1, "invalid_input"), what=error)
        expect(ok=bool(error.reason), what="empty reason")


def test_stub_names_and_parameters() -> None:
    """Every name of `__all__` is in the stub, functions with the same parameter names."""
    tree = ast.parse(Path(package.__file__).with_suffix(".pyi").read_text())
    stub: dict[str, list[str] | None] = {
        node.name: [a.arg for a in node.args.args]
        for node in tree.body
        if isinstance(node, ast.FunctionDef)
    }
    stub.update({node.name: None for node in tree.body if isinstance(node, ast.ClassDef)})
    stub["__version__"] = None
    for name in vars(package)["__all__"]:
        expect(ok=name in stub, what=name)
        member = getattr(package, name)
        if inspect.isfunction(member):
            expect(ok=list(inspect.signature(member).parameters) == stub[name], what=name)


def test_version_is_cargo_version() -> None:
    """The version of the C library is the version of `Cargo.toml`."""
    match = re.search(r'^version = "([^"]+)"', (ROOT / "Cargo.toml").read_text(), re.MULTILINE)
    expect(ok=match is not None, what="no version in Cargo.toml")
    expect(ok=package.__version__ == match.group(1), what=package.__version__)


def test_missing_library_fails_import(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> None:
    """A missing library file makes the import in a new process fail with the error class."""
    monkeypatch.setenv("RICEMATH_FLUID_TWOPHASE_LIB", str(tmp_path / "missing.so"))
    code = (
        "try:\n    import pyrmathfluidtwophase\nexcept OSError as error:\n"
        "    raise SystemExit(7 if type(error).__name__ == 'LibraryNotFoundError' else 1)\n"
    )
    child = multiprocessing.get_context("spawn").Process(target=exec, args=(code,))
    child.start()
    child.join()
    expect(ok=child.exitcode == MISSING_EXIT, what=child.exitcode)
