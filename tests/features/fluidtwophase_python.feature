Feature: Python functions accept uncertain inputs
  Each scenario is proved by the test of the same name in tests/test_bdd_fluidtwophase_python.py.
  The project has no pytest-bdd; the tests are plain pytest tests. The test doubles are offline
  objects with numeric nominal and std_dev attributes; no uncertainty package is imported.

  Scenario: Unchanged plain Python calls
    Given plain numeric arguments for every scoped Python function
    When the function runs
    Then its signature, return type and result bits are unchanged
    And the plain path makes no nominal or std_dev probe and imports nothing new

  Scenario: Python measured arguments
    Given an offline test object with numeric nominal and std_dev in any scalar position
    When the existing function runs
    Then each output uses the caller's operators, keeps the plain nominal bits and agrees with tests/data/uncertain_reference.tsv
    And zero deviations give a zero std_dev

  Scenario: Python shared input cancellation
    Given correlated objects with covariance support and one measured input shared by two calls
    When the C propagation arguments are inspected and the two results are subtracted
    Then the C call receives the correlation matrix and the difference has the combined derivative's std_dev, zero for identical calls

  Scenario: Python binding errors
    Given invalid std_dev, invalid nominal inputs or C propagation errors
    When the Python function runs
    Then the binding raises its error class naming std_dev or the input
    And an uncertain element in an array argument raises a TypeError

  Scenario: Python limit and corner warnings
    Given a C near_limit result at an input limit
    When the Python function runs
    Then NearLimitWarning, a UserWarning, names the input and the result keeps the value and the gradient

  Scenario: Python unavailable outputs
    Given a jump that leaves no value
    When the Python result is returned or printed
    Then value is None and unavailable maps the field name to a reason

  Scenario: Python signatures and examples
    Given the Python stubs and user pages
    When their signatures and examples are checked
    Then the plain signature precedes the uncertain overload and plain usage comes first
    And a later section of both pages shows plain and uncertain calls side by side

  Scenario: Python change guardrails
    Given the changed head
    When the page checks run
    Then they pass
