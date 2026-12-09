# pyrmathfluidtwophase wheels

The workflow `.github/workflows/wheels.yml` builds one wheel for each platform in this table.
Each wheel is an abi3 wheel with the tag `cp311-abi3`. It works with every CPython from 3.11.

| Operating system | CPU | Wheel platform tag | Python ABI |
| --- | --- | --- | --- |
| Linux (glibc) | x86_64 | manylinux (`manylinux: auto`) | abi3 |
| Linux (glibc) | aarch64 | manylinux (`manylinux: auto`) | abi3 |
| macOS | x86_64 | macosx 11.0 | abi3 |
| macOS | arm64 | macosx 11.0 | abi3 |
| Windows | AMD64 | win_amd64 | abi3 |

The workflow builds no musllinux wheel and no per-version wheel.

## What is inside a wheel

- The compiled pyo3 module `pyrmathfluidtwophase._native_pyo3`.
- The ctypes layer (Python files). The package uses it only when the compiled module is missing.
- The type stubs (`.pyi` files) and the marker file `py.typed`.

The workflow test checks that `pyrmathfluidtwophase.BACKEND` is `"pyo3"` after the wheel install.

## Runtime dependencies

The package has no runtime dependency (`dependencies = []`).

## Minimum versions

The workflow sets `MACOSX_DEPLOYMENT_TARGET` to `11.0`, so macOS 11.0 is the minimum.
The workflow builds the Linux wheels with `manylinux: auto`. It sets no other glibc version.

## Source distribution

The workflow builds wheels only. It builds no source distribution.

## How a release is made

1. Change `version` in `python/pyproject.toml`.
2. Push the tag `py-v<version>`.
3. The workflow builds the wheels, then checks that the version equals the tag.
4. The workflow publishes the wheels to PyPI with PyPI trusted publishing. It stores no token.

See [the release guide](python-release.md).
