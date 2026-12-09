# Releasing the Python package pyrmathfluidtwophase

The workflow `.github/workflows/wheels.yml` builds the platform wheels and publishes them to PyPI
when a tag `py-v*` is pushed. It uses PyPI trusted publishing, so no token or secret is stored in
GitHub.

The Python version follows the crate version: `version` in `python/pyproject.toml` equals `version` in
the root `Cargo.toml`, and the gate fails when they differ. The first PyPI release is 0.1.1 and its tag
is `py-v0.1.1`.

## Release steps

1. Bump `version` in `python/pyproject.toml` (for example `0.1.1`).
2. Merge the change to the main branch.
3. Push the tag `py-v<version>` on main (for example `py-v0.1.1`). The workflow checks that the
   version in `python/pyproject.toml` equals the tag without `py-v`, and fails otherwise.

The Rust tag `v*` does not start this workflow.

## Trusted publisher (set up once on PyPI)

The PyPI trusted publisher must exist before the first tag is pushed. Its fields are:

- PyPI project: `pyrmathfluidtwophase`
- Owner: `ricemath`
- Repository: `ricemath-fluid-twophase`
- Workflow: `wheels.yml`
- Environment: `pypi`
