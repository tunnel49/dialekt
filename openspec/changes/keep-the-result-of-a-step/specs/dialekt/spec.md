## MODIFIED Requirements

### Requirement: A domain brings a vocabulary
A domain SHALL bring a vocabulary with a name, a version and three lists: kinds, actions and checks. A kind has
properties, each of a type of YAML's or another kind. An action or a check is a pattern with one function behind it. In
a pattern, `<lamp>` points at a thing, `<new lamp>` introduces one, and `[is | isn't]` holds a wording and its
opposite. An action can end in what it gives: `-> <str>`. Every kind can be introduced. A kind that is brought
twice, or used and not brought, is refused.

#### Scenario: The vocabularies that the examples use
- **WHEN** the vocabulary "lamps v0" is read as $l
- **THEN** $l equals:
  ````
  |
    Kinds
      lamp: watts <number>, label <str>, timer <seq>
    Actions
      <lamp> is switched on
      <lamp> gets lost
      the label of <lamp> is read -> <str>
    Checks
      <lamp> [is | isn't] lit
  ````
- **WHEN** the vocabulary "rooms v0" is read as $r
- **THEN** $r equals:
  ````
  |
    Kinds
      room: label <str>
    Actions
      <room> gets <new lamp>
    Checks
      <room> [has | doesn't have] <new lamp>
  ````
- **WHEN** the vocabulary "stage v0" is read as $s
- **THEN** $s equals:
  ````
  |
    Kinds
      lamp: colour <str>
    Actions
      <lamp> is switched on
    Checks
      <lamp> [is | isn't] lit
  ````
- **WHEN** the vocabulary "data v0" is read as $d
- **THEN** $d equals:
  ````
  |
    Checks
      <value> [equals | doesn't equal] <value>
      <value> [equals | doesn't equal]: <value>
  ````

#### Scenario: The vocabulary that these scenarios are written in
- **WHEN** the vocabulary "dialekt v0" is read as $v
- **THEN** $v equals:
  ````
  |
    Kinds
      vocabulary: name <str>, version <str>, text <str>
      specification: text <str>, scenarios <str>, OpenSpec text <str>, mistakes <seq>, results <seq>, shown values <seq>, lines <seq>
    Actions
      the vocabulary <str> is read -> <str>
      <specification> is read
      <specification> is run
    Checks
      <vocabulary> [is | isn't] sound
      <specification> [is | isn't] refused
      <specification> [passes | doesn't pass]
      <specification> runs <int> steps
  ````

### Requirement: A value is written out, or held by a name or a thing
Where a pattern has a type, such as `<str>`, a step SHALL be able to give a value of it in three ways: written out, as
a name that holds one, as in "$t", or as a property of a thing, as in "the label of $A". It is the same clause with the
same function, which gets the value and can't tell which way it was written.

#### Scenario: The three ways to give a value
- **GIVEN** a specification $S with scenarios:
  ````
  |
    Background:
      Given a lamp $A with label "Desk: left"
      And a room $R with label "Study"
      When the label of $A is read as $t

    Scenario: written out
      Then the label of $A equals "Desk: left"
      And the label of $R equals "Study"

    Scenario: held by a name
      Given a lamp $B with label $t
      Then the label of $A equals $t
      And the label of $B equals "Desk: left"

    Scenario: held by a thing
      Given a lamp $B with label the label of $R
      Then the label of $B equals the label of $R

    Scenario: another value
      Then the label of $R equals $t
  ````
- **WHEN** $S is run
- **THEN** the results of $S equals:
  | scenario        | result   | at                        |
  |-----------------|----------|---------------------------|
  | written out     | passes   |                           |
  | held by a name  | passes   |                           |
  | held by a thing | passes   |                           |
  | another value   | isn't so | the label of $R equals $t |

## ADDED Requirements

### Requirement: The latest result is $result
An action that gives a result SHALL leave it under the name `$result`, which stands wherever a name can. It is always
the latest one of the scenario. A step that gives none leaves it as it was, also one that introduces or finds a thing.
Before the first result, `$result` is an unknown name. Only an action gives it, so in a step that gives that name itself
it is a taken name.

#### Scenario: The latest result
- **GIVEN** a specification $S with scenarios:
  ````
  |
    Scenario: a result without a name of its own
      Given a lamp $A with label "Desk"
      When the label of $A is read
      Then $result equals "Desk"

    Scenario: another result takes its place
      Given a lamp $A with label "Desk"
      And a lamp $B with label "Shelf"
      When the label of $A is read
      And the label of $B is read
      Then $result equals "Shelf"

    Scenario: a step that gives none leaves it as it was
      Given a lamp $A with label "Desk"
      When the label of $A is read
      And $A is switched on
      Then $result equals "Desk"
  ````
- **WHEN** $S is run
- **THEN** $S passes

#### Scenario: No result to point at
- **GIVEN** a specification $S with scenarios:
  ````
  |
    Scenario: no step has given one yet
      Given a lamp $A with label "Desk"
      Then $result equals "Desk"

    Scenario: the step before it gives none
      Given a lamp $B
      When $B is switched on
      Then $result is lit

    Scenario: a text isn't lit
      Given a lamp $C with label "Desk"
      When the label of $C is read
      Then $result isn't lit
  ````
- **WHEN** $S is read
- **THEN** the mistakes of $S equals:
  | at                    | word    | cause        |
  |-----------------------|---------|--------------|
  | $result equals "Desk" | $result | unknown name |
  | $result is lit        | $result | unknown name |
  | $result isn't lit     | $result | wrong kind   |

### Requirement: A step can give its result a name
A step whose action gives a result SHALL be able to end in `as` and a name, before the colon if a block follows. The
result then has that name too, and keeps it when the next one comes. On every other step `as` is an unknown word. No
pattern of a vocabulary ends in `as` and a place, since a step like that could be meant in both ways.

#### Scenario: A name that lasts
- **GIVEN** a specification $S with scenarios:
  ````
  |
    Scenario: two results in one scenario
      Given a lamp $A with label "Desk"
      And a lamp $B with label "Shelf"
      When the label of $A is read as $a
      And the label of $B is read as $b
      Then $a equals "Desk"
      And $b equals "Shelf"
      And $result equals "Shelf"
  ````
- **WHEN** $S is run
- **THEN** $S passes

#### Scenario: The name stands before the colon
- **GIVEN** a vocabulary $V with name "lists", version "v0" and text:
  ````
  |
    Actions
      the labels are sorted: <seq> -> <seq>
  ````
- **AND** a specification $S with text:
  ````
  |
    Feature: labels
      Uses:
        data v0
        lists v0

      Scenario: sorted
        When the labels are sorted as $sorted:
          | label |
          | Shelf |
          | Desk  |
        Then $sorted equals $result
  ````
- **WHEN** $S is read
- **THEN** $S isn't refused

#### Scenario: Nothing to name, or a name that can't be given
- **GIVEN** a specification $S with scenarios:
  ````
  |
    Scenario: an action that gives no result
      Given a lamp $A
      When $A is switched on as $x
      Then $A is lit

    Scenario: a check
      Given a lamp $B
      Then $B isn't lit as $x

    Scenario: a thing is named where it is introduced
      Given a lamp as $C
      Then $C isn't lit

    Scenario: only the language gives this name
      Given a lamp $D with label "Desk"
      When the label of $D is read as $result
      Then $result equals "Desk"

    Scenario: nor is it a name for a thing
      Given a lamp $result
      Then $result isn't lit
  ````
- **WHEN** $S is read
- **THEN** the mistakes of $S equals:
  | at                                 | word    | cause        |
  |------------------------------------|---------|--------------|
  | $A is switched on as $x            | as      | unknown word |
  | $B isn't lit as $x                 | as      | unknown word |
  | a lamp as $C                       | as      | unknown word |
  | the label of $D is read as $result | $result | taken name   |
  | a lamp $result                     | $result | taken name   |

#### Scenario: Vocabularies that name a result themselves
- **GIVEN** a vocabulary $V with text:
  ````
  |
    Kinds
      lamp:
    Actions
      <lamp> is known as <str>
  ````
- **AND** a vocabulary $W with text:
  ````
  |
    Kinds
      lamp:
    Actions
      the label of <lamp> is read as <new str>
  ````
- **THEN** $V isn't sound
- **AND** $W isn't sound
