Feature: pyo3 package python/pyo3 with the error classes of the ctypes layer
  Each scenario is proved by the test of the same name in python/tests/test_bdd_pyo3_errors.py.
  The project has no pytest-bdd; the tests are plain pytest tests.

  Scenario: pyo3 package is outside the root workspace
    Given the root Cargo.toml
    When cargo metadata runs at the root
    Then python/pyo3 is not a workspace member
    And the only change to the root Cargo.toml is the workspace exclude

  Scenario: compiled module imports
    Given python/pyo3 built with maturin
    When import pyrmathfluidtwophase._native_pyo3 runs
    Then the import succeeds and the module reports the abi3 build

  Scenario: error classes match the ctypes layer
    Given python/pyrmathfluidtwophase/_errors.py and the pyo3 module
    When each exception class is compared
    Then the name, the base classes, the field names and the status number are equal in both

  Scenario: status maps to the same error class
    Given each C status that the ctypes layer maps to an exception
    When the pyo3 module raises the error for that status
    Then the class is the same class that the ctypes layer raises, and the message is the same

  Scenario: no numpy crate and no unsafe
    Given python/pyo3
    When its sources are searched
    Then they do not use the numpy crate and do not contain an unsafe block

  Scenario: gate runs the pyo3 step
    Given the head
    When tools/gate.sh runs
    Then its pyo3 step builds and tests python/pyo3, and its last line is GATE GREEN
