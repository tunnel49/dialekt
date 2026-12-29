Feature: lamps
  Uses:
    lamps v0

  Rule: A lamp is lit once it has been switched on

    Scenario: a new lamp
      Given a lamp -> $A
      Then $A isn't lit

    Scenario: a lamp that is switched on
      Given a lamp -> $A
      When $A is switched on
      Then $A is lit

    Scenario: two lamps
      Given a lamp -> $A
      And a lamp -> $B
      When $A is switched on
      Then $B isn't lit
