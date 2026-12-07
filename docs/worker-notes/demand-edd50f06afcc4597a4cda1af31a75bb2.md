I will generalize the five basic functions and Phases to Real while preserving value operation order and error behavior.
I will first add derivative tests against the existing independent fixtures and show they fail before implementation.
I will keep changes within the authorized files and avoid fixture or formula changes.
I will run focused Rust tests and the declared project gate, recording results here.
The new derivative test first failed to compile at all six Float-only entry points, as expected. Generalized the authorized APIs to Real, checking BaseFloat values and retaining the original arithmetic order; now running the derivative replay.
