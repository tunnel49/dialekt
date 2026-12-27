# dialekt

dialekt is a language for executable specifications: a specification is written in it, and that text is what runs
as the test. It knows no domain. What a domain can say comes from vocabularies, and a specification names the
ones it uses.

```
Feature: lamps
  Uses:
    data v0
    lamps v0

  Scenario: two lamps
    Given a lamp $A with watts 40
    And a lamp $B
    When $A is switched on
    Then $A is lit
    And $B isn't lit
    And the watts of $A equals 40
```

The vocabulary `lamps v0` is a text too. It has the kinds of things there are, what can be done with them, and what can
be asked about them:

```
Kinds
  lamp: watts <number>
Actions
  <lamp> is switched on
Checks
  <lamp> [is | isn't] lit
```

A module brings vocabularies and answers for them, in Rust so far. `dialekt::run` takes the modules and the text of a
specification, and gives the outcome of each scenario, or every mistake in the text. The vocabulary `data v0`, for
comparing values, comes with dialekt. There is no program to start from the command line yet.

dialekt runs [its own specification](openspec/specs/dialekt/spec.md), which says all that the language can do. The test
that does it is `crates/dialekt/tests/itself.rs`.

`crates/gherkin` reads Gherkin files, and knows nothing about dialekt. [Its
specification](openspec/specs/gherkin/spec.md) says which part of Gherkin.
