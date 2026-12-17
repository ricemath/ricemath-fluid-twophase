# Install fluidtwophase for Go

## Requirements

- Go 1.24 or newer. This is the `go` line of `go.mod`.
- No C compiler. The package uses only the Go standard library.
- No other module.

## Install

Run this command in your module:

```sh
go get ricemath.com/fluid-twophase@latest
```

To use a fixed version, write the version after `@v`:

```sh
go get ricemath.com/fluid-twophase@v0.1.1
```

Then write the import line:

```go
import "ricemath.com/fluid-twophase"
```

The package name is `fluidtwophase`.

## Check the install

Put this program in `main.go` and run `go run .`. It prints `invalid input x: outside its interval`.

```go
package main

import (
	"fmt"

	"ricemath.com/fluid-twophase"
)

func main() {
	p, _ := fluidtwophase.NewPhases(958.35, 0.5975, 0.000282, 1.227e-05)
	_, err := fluidtwophase.HomogeneousVoidFraction(-0.1, p)
	fmt.Println(err)
}
```

## GOPROXY=direct

With `GOPROXY=direct`, use Go 1.25 or later. The `ricemath.com` go-import page names the `go/` folder of the repository. Go reads this from version 1.25.

## Offline builds

Run `go mod vendor` in your module while you have network access. Then build with `go build -mod=vendor`. The build then needs no network.

## Work from a clone

```sh
git clone https://github.com/ricemath/ricemath-fluid-twophase
cd ricemath-fluid-twophase/go
go test ./...
```

Some tests read files of the repository outside `go/`. These tests run only in a clone.

## For maintainers

The optional package `cgo/` returns the Rust results through the C library. It needs cgo and a C compiler. Build the C library first. Then run `go test -tags ricemath_capi ./cgo/...` in this folder. The tag is `ricemath_capi`. Read [CONTRIBUTING.md](CONTRIBUTING.md) for more.
