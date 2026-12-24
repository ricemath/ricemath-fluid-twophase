# Changelog

This file follows the form of [keepachangelog.com](https://keepachangelog.com/en/1.1.0/).
Each release is the git tag `go/v<version>`, for example `go/v0.1.1`.

## [0.1.2]

- Release tag `go/v0.1.2`. The version is the same as the Rust crate version 0.1.2.
- The `Version` constant is `0.1.2`.
- The package has a `doc.go` file with the package documentation.
- New `CONTRIBUTING.md` and `INSTALL.md` files, and an updated `README.md`.
- The function `NewPhases` in `go/cgo` checks the error value before it uses the result.

## [0.1.1]

- First Go release.
- The package `fluidtwophase` has all 47 flow functions and the constructor `NewPhases`.
- The functions work with `float32`, `float64` and types that are defined on them.
- The errors are `InvalidInputError` and `NoValueError`.
