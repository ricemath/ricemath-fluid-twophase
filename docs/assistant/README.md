# Assistant discovery metadata

`functions.json` describes the 60 plain Python functions, sorted by name. Precision
and uncertainty forms are listed within their base entry when the Python package
exports them. `questions.tsv` exercises plain-language search across all nine groups.

Input and output units use the SI examples in `docs/pages/functions.md` and `spec/`.
A unit of `1` denotes a pure number. A `record` unit denotes `Phases`, whose meaning
lists the units of each density and viscosity field. These are supplied properties;
the library does not look up material data.

`source` names a work key from `docs/bibliography/`, or uses `derivation` or
`definition` to match the function register. The fitting Chisholm entry names its
function-register key because that register has no named work. A key does not mean
that a source has been read: the bibliography retains citation status and missing
locators. Each notice repeats the README sentence about unchecked validity ranges.

Run from the repository root with the built C library available:

```sh
PYTHONPATH=python python3 tools/check_assistant.py pyrmathfluidtwophase --write
PYTHONPATH=python python3 tools/check_assistant.py pyrmathfluidtwophase --self-test
PYTHONPATH=python node --test tests/assistant.test.mjs
```

The write command evaluates every example and updates the catalog and its package
copy together. The regular check never writes either file. The gate also runs the
Node tests using the installed wheel interpreter, including the resource comparison
through `importlib.resources.files("pyrmathfluidtwophase")`.
