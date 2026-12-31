Implement the assistant function catalog and natural-language search questions from repository documentation.
Preserve the supplied checker, adapting only package records and repository lint requirements.
Package the catalog and add focused resource/checker validation and a gate part.
Run focused checks only; the factory runs the full gate under the session rule.
Read API, package layout, bibliography and gate environment; discovered compiled functions need checker adaptation and Phases is a dataclass. Building the C backend for example validation.
Added Node regression tests first and observed all three fail without the checker/catalog. Supplied checker is written and passes strict Ruff; catalog metadata is being taken from the function page and bibliography.
C backend built successfully. Extracted documented input units, meanings, result descriptions and original README examples; next generate all 60 entries, add plain-language queries, and compare example outputs.
