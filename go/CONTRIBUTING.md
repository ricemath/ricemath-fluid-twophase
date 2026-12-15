# Contributing to fluidtwophase for Go

## The Go code is a port

The Go code ports the Rust crate of this repository. The behaviour comes from the Rust crate and from the files in `spec/`. A change starts there. Then change the Go code to match.

## Test

Run the tests of this folder:

```sh
go test ./...
```

Run everything from the repository root:

```sh
tools/gate.sh
```

The last line of a good run is `GATE GREEN`.

## Format and lint

The Go steps of `tools/gate.sh` run `gofumpt`, `goimports`, `go vet`, `staticcheck` and `golangci-lint`. The file `.golangci.yml` in this folder sets the linters. Do not add a `nolint` comment without a reason.

The library keeps the standard library only. Do not add a `require` line to `go.mod`. Do not add `go.sum`.

## Fixtures

The files in `testdata/fixtures` are copies of the files in `tests/fixtures` of the repository. The gate checks that they are the same. Do not edit them by hand.

## Problems

Report problems at https://github.com/ricemath/ricemath-fluid-twophase/issues.
