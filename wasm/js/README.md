# @ricemath/fluid-twophase

Gas-liquid two-phase flow functions as a WebAssembly module, with a small JavaScript wrapper
(ES module, Node 22 or later, and browsers). The wrapper computes nothing: every number comes
from the module.

## Install

```sh
npm install @ricemath/fluid-twophase
```

## Node example

```js
import { load } from '@ricemath/fluid-twophase';

// With no argument, load() reads the .wasm file packaged with the wrapper.
const module = await load();
// Illustrative SI properties: kg/m^3 for density and Pa s for viscosity.
const phases = [1000, 1.2, 1e-3, 1e-5];
console.log(module.f64.homogeneousVoidFraction(0.3, phases));
```

`load(bytes)` also accepts the module bytes or a compiled `WebAssembly.Module`.

## Documentation

See [docs/wasm.md](https://github.com/ricemath/ricemath-fluid-twophase-rust/blob/HEAD/docs/wasm.md)
for the functions, the status codes and the errors.

## Licence

MIT OR Apache-2.0, at your option. See LICENSE-MIT, LICENSE-APACHE and NOTICE.
