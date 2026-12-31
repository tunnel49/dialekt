Feature: lamps
  Uses:
    lamps v0

  Rule: A lamp is lit once it has been switched on

    Scenario: a new lamp
      Given a lamp with {watts: 40} -> $A
      Then $A isn't lit

    Scenario: a lamp that is switched on
      Given a lamp -> $A
      When $A is switched on
      Then $A is lit

  Rule: A lamp has a label

    Scenario: the label it was given
      Given a lamp with {label: hall} -> $A
      Then $A.label equals "hall"
