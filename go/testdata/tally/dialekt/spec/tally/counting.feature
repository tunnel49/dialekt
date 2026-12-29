Feature: counting
  Uses:
    data v0
    /dialekt/dsl/tally.yaml

  @task_55 @slow
  Scenario: Empty input
    When "" is counted -> $n
    Then $n equals 0

  @task_551
  Scenario: Two lines
    When "a\nb\n" is counted -> $n
    Then $n equals 2

  Scenario: One line
    When "a\n" is counted -> $n
    Then $n equals 1
