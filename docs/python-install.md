# Install pyrmathfluidtwophase

Use pip to install the package from PyPI.

```sh
pip install pyrmathfluidtwophase
```

## Python versions

The package needs Python 3.11 or later (`requires-python = ">=3.11"`).
The wheels have the tag `cp311-abi3`. One wheel works with every CPython from 3.11.
The package has no runtime dependency.

## Use a virtual environment

On Linux and macOS:

```sh
python3 -m venv .venv
source .venv/bin/activate
pip install pyrmathfluidtwophase
```

On Windows (Command Prompt):

```bat
py -m venv .venv
.venv\Scripts\activate
pip install pyrmathfluidtwophase
```

## Check the install

Run this code. It imports the package and calls one function.

```python
import pyrmathfluidtwophase as fluid

phases = fluid.Phases(958.35, 0.5975, 2.82e-4, 1.227e-5)
print(f"{fluid.homogeneous_void_fraction(0.1, phases):.6g}")
```

The output is `0.99442`.
`pyrmathfluidtwophase.BACKEND` is `"pyo3"` when the compiled module is in use.

## When no wheel matches your platform

Pip then builds the package from source, or you build it yourself.
The wheels cover Linux (x86_64, aarch64), macOS (x86_64, arm64) and Windows (AMD64).
See [the wheel list](python-wheels.md).

1. Install the Rust toolchain. The file `rust-toolchain.toml` sets the channel `stable`.
2. Install maturin: `pip install maturin`.
3. Build the wheel from the `python` folder of the repository:

```sh
cd python
maturin build --release --locked -i python3 -o ../target/pyo3/wheels
pip install ../target/pyo3/wheels/pyrmathfluidtwophase-*.whl
```

### Use a self-built C library

A source checkout without the compiled module uses the ctypes layer.
That layer loads the C library. Set `RICEMATH_FLUID_TWOPHASE_LIB` to the path of the library file.
The file name is `libricemath_fluid_twophase_capi.so` on Linux,
`libricemath_fluid_twophase_capi.dylib` on macOS and `ricemath_fluid_twophase_capi.dll` on Windows.

```sh
export RICEMATH_FLUID_TWOPHASE_LIB=/absolute/location/of/libricemath_fluid_twophase_capi.so
```

If the library is not found, the package raises `LibraryNotFoundError` (an `OSError`).
The message starts with `library not found at` and the path.
It then tells you to set `RICEMATH_FLUID_TWOPHASE_LIB`, to install a wheel, or to build the library.

## Uninstall

```sh
pip uninstall pyrmathfluidtwophase
```
