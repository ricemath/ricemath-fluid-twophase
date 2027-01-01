# Windows XLL

See [the language guide](../docs/excel-xll.md) for installation and the function list.

Phase properties are supplied as four numeric cells in row-major order:
`rho_liquid`, `rho_gas`, `mu_liquid`, `mu_gas`. A worksheet cell cannot hold
the C phases record, so there is no record constructor in the worksheet API.
Each calculation validates the properties supplied in its range.

`=FLUIDTWOPHASE.VERSION()` returns the C library version as text. It takes no
arguments. The XLL harness compares the text with the linked C library.
