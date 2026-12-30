Feature: lamps

  Rule: A lamp is lit once it has been switched on

    ~ Scenario: a new lamp
      Given a lamp with {watts: 40} -> $A
      Then $A isn't lit

    x Scenario: two lamps

  + Rule: A lamp has a label

    + Scenario: the label it was given
      Given a lamp with {label: hall} -> $A
      Then $A.label equals "hall"
