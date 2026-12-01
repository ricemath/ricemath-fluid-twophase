# tools/oracle

Python tools that make the fixtures. They need mpmath, numpy and `fluids` (the owner's oracle
environment). The gate does not run them; it checks their output with `tools/check_fixtures.py`.

| File | Job |
|---|---|
| `formulas.py` | The only Python text of the oracle: route O (the commonly quoted form of each relation in mpmath at 70 digits), route S (an independent mpmath calculation at 120 digits: another algebraic arrangement, every power as `exp(p log b)`) and route X (`fluids` where it has the relation, else numpy float64 of the textbook form). `fluids` is called for values only; its source was not read. |
| `mirror.py` | A float64 and float32 mirror (numpy) of the methods of the crate and of the stub module docs. It sets the tolerance factor `k` of each fixture row. It is not code under test. |
| `gen_fixtures.py` | The grids, the input error rows, the scales and the tolerance factors. Writes `values.tsv`, `values_f32.tsv` and `MANIFEST`. It stops when routes O and S differ, when the mirror gives no finite value where the oracle has one, or when a row cannot be computed. |

Run from the repository root (about 4 seconds):

```
nice -n 10 <python with mpmath, numpy, fluids> -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD
python3 -I tools/check_fixtures.py
```

A change of `formulas.py`, `mirror.py` or `gen_fixtures.py` changes their sha256 in `MANIFEST`, so the gate
fails until the generator is run again. Function rows do not run it and do not edit this directory.
