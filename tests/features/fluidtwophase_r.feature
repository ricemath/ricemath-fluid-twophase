Feature: R functions accept uncertain inputs
  Each scenario is proved by the test of the same name in r/tests/testthat/test-uncertain.R and by
  the test of the same scenario in tests/test_bdd_fluidtwophase_r.py. The project has no pytest-bdd;
  the Python module builds the R package offline and runs the testthat file. The test doubles are
  offline S3 objects; no uncertainty package is imported.

  Scenario: Unchanged plain R calls
    Given plain numeric arguments for every scoped R function
    When the function runs
    Then its signature, error messages, return type and result bits are unchanged
    And the package has no Imports entry

  Scenario: R measured arguments
    Given an offline S3 uncertain object in any scalar position, alone or mixed with plain numbers
    When the existing R function runs
    Then each result uses the caller's operators and the full gradient, keeps the plain nominal bits and agrees with tests/data/uncertain_reference.tsv

  Scenario: R shared input cancellation
    Given correlated S3 objects with covariance support and one measured input shared by two calls
    When the C propagation arguments are inspected and the results are subtracted
    Then the C call receives the correlation matrix and the difference has the combined derivative's std_dev, zero for identical calls

  Scenario: R binding errors
    Given invalid std_dev, invalid nominal inputs or C propagation errors
    When the R function runs
    Then the binding raises its error class naming std_dev or the input
    And an uncertain element in an array argument raises a type error

  Scenario: R limit and corner warnings
    Given a C near_limit result at an input limit or corner
    When the R function runs
    Then a fluidtwophase_near_limit warning names the input and the result keeps the value and the gradient

  Scenario: R unavailable outputs
    Given a jump that leaves no value
    When the R result is returned or printed
    Then value is NA and unavailable maps the field name to a reason

  Scenario: R usage examples
    Given r/README.md
    When its examples are checked
    Then plain usage comes first and a later section shows plain and uncertain calls side by side and states that a plain call does not change

  Scenario: Complete offline acceptance
    Given the complete head
    When the page checks run
    Then they pass
