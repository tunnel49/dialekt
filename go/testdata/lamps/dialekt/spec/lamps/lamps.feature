Feature: lamps
  Uses:
    data v0
    /go/testdata/lamps/dialekt/dsl/lamps.yaml

  Scenario: Two lamps
    Given a lamp with {watts: 40, label: Desk, more: [1, 1.5, null]} -> $A
    When $A gets a lamp with {watts: 60} -> $B
    And $B is switched on
    Then $B is lit
    And $A isn't lit
    And $A has a lamp with {watts: 60} -> $C
    And $C.watts equals 60
    And $A.label equals: <- "/go/testdata/lamps/dialekt/snippets/desk.txt"
    And $A.more equals:
      ```
      [1, 1.5, null]
      ```

  Scenario: Nothing is left from another scenario
    Given a lamp -> $A
    Then $A isn't lit
