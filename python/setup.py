# Copyright (c) 2026 Kevin J. Rice
"""Build the C library with cargo and put it in the platform wheel of pyrmfluidtwophase."""

import os
import shutil
import sys
from pathlib import Path

from setuptools import Distribution, setup
from setuptools.command.build_py import build_py
from wheel.bdist_wheel import bdist_wheel

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent
CRATE = "ricemath-fluid-twophase-capi"
BUILD = ROOT / "target" / "python-build"
BUILD.mkdir(parents=True, exist_ok=True)


def library_name() -> str:
    """Return the file name of the C library on this platform."""
    if sys.platform == "darwin":
        return "libricemath_fluid_twophase_capi.dylib"
    if sys.platform == "win32":
        return "ricemath_fluid_twophase_capi.dll"
    return "libricemath_fluid_twophase_capi.so"


def release_folder() -> Path:
    """Return the cargo release folder, under the target triple when one is set."""
    triple = os.environ.get("CARGO_BUILD_TARGET")
    target = Path(os.environ.get("CARGO_TARGET_DIR", ROOT / "target"))
    return target / triple / "release" if triple else target / "release"


class BuildWithLibrary(build_py):
    """Run cargo, then copy the C library into `pyrmfluidtwophase/_lib/` of the build copy."""

    def run(self) -> None:
        """Build the Python files and add the C library."""
        cargo = shutil.which("cargo")
        if cargo is None:
            message = "cargo is not on PATH; it is needed to build the C library"
            raise RuntimeError(message)
        manifest = str(ROOT / "Cargo.toml")
        self.spawn(
            [cargo, "build", "--release", "--locked", "--manifest-path", manifest, "-p", CRATE],
        )
        super().run()
        source = release_folder() / library_name()
        if not source.is_file():
            message = f"cargo did not make {source}"
            raise FileNotFoundError(message)
        folder = Path(self.build_lib) / "pyrmfluidtwophase" / "_lib"
        folder.mkdir(parents=True, exist_ok=True)
        shutil.copy2(source, folder / library_name())


class PlatformDistribution(Distribution):
    """Mark the distribution as not pure: the C library in `_lib/` is native code for one platform."""

    def has_ext_modules(self) -> bool:
        """Return True, so the wheel goes to platlib with a platform tag."""
        return True


class PlatformWheel(bdist_wheel):
    """Tag the wheel `py3-none-<platform>`: ctypes needs no Python ABI, the library needs one OS."""

    def get_tag(self) -> tuple[str, str, str]:
        """Return the tag with the platform of the build and no Python ABI."""
        _, _, platform = super().get_tag()
        return "py3", "none", platform


setup(
    distclass=PlatformDistribution,
    cmdclass={"build_py": BuildWithLibrary, "bdist_wheel": PlatformWheel},
    options={
        "build": {"build_base": str(BUILD)},
        "egg_info": {"egg_base": str(BUILD)},
    },
)
