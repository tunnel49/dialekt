## MODIFIED Requirements

### Requirement: A step can give its result a name
A step that gives a result SHALL be able to end in an arrow and a name, after the colon if a block follows. The result
then has that name too, and keeps it when the next one comes. On a step that gives none, the arrow is an unknown word.
On the page of its vocabulary, such an action has either `gives` or a `<new …>`. Only a thing can be new, and a check
gives nothing.

#### Scenario: A name that lasts
- **GIVEN** a specification: -> $S
  ````
  scenarios: |
    Scenario: two results in one scenario
      Given a lamp with {label: Desk} -> $A
      And a lamp with {label: Shelf} -> $B
      When the label of $A is read -> $a
      And the label of $B is read -> $b
      Then $a equals "Desk"
      And $b equals "Shelf"
      And $result equals "Shelf"
  ````
- **WHEN** $S is run
- **THEN** $S passes

#### Scenario: The name stands after the colon
- **GIVEN** a vocabulary: -> $V
  ````
  text: |
    language: lists
    version: v0
    about: Putting things in order.
    actions:
      - sentence: the labels are sorted
        takes: seq
        gives: seq
        means: Gives them from A to Z.
        calls: sort_labels(seq)
  ````
- **AND** a specification: -> $S
  ````
  text: |
    Feature: labels
      Uses:
        data v0
        lists v0

      Scenario: sorted
        When the labels are sorted: -> $sorted
          | label |
          | Shelf |
          | Desk  |
        Then $sorted equals $result
  ````
- **WHEN** $S is read
- **THEN** $S isn't refused

#### Scenario: The name stands before the colon
- **GIVEN** a specification: -> $S
  ````
  scenarios: |
    Scenario: the colon isn't the end of the sentence
      Given a lamp -> $A:
        ```
        label: Desk
        ```
      Then $A isn't lit
  ````
- **WHEN** $S is read
- **THEN** $S.mistakes equals:
  | at              | word | cause            |
  |-----------------|------|------------------|
  | "a lamp -> $A:" |      | unreadable block |

#### Scenario: Nothing to name, or a name that can't be given
- **GIVEN** a specification: -> $S
  ````
  scenarios: |
    Scenario: an action that gives no result
      Given a lamp -> $A
      When $A is switched on -> $x
      Then $A is lit

    Scenario: a check
      Given a lamp -> $B
      Then $B isn't lit -> $x

    Scenario: only the language gives this name
      Given a lamp with {label: Desk} -> $D
      When the label of $D is read -> $result
      Then $result equals "Desk"

    Scenario: nor is it a name for a thing
      Given a lamp -> $result
      Then $result isn't lit
  ````
- **WHEN** $S is read
- **THEN** $S.mistakes equals:
  | at                                 | word    | cause        |
  |------------------------------------|---------|--------------|
  | $A is switched on -> $x            | ->      | unknown word |
  | $B isn't lit -> $x                 | ->      | unknown word |
  | the label of $D is read -> $result | $result | taken name   |
  | a lamp -> $result                  | $result | taken name   |

#### Scenario: Vocabularies that give a result in another way
- **GIVEN** a vocabulary: -> $V
  ````
  entries: |
    kinds:
      - name: lamp
        means: Something that shines when it is switched on.
        calls: add_lamp()
    actions:
      - sentence: the label of <lamp> is read as <new str>
        means: Gives the text on it.
        calls: read_label(lamp, str)
  ````
- **AND** a vocabulary: -> $W
  ````
  entries: |
    kinds:
      - name: lamp
        means: Something that shines when it is switched on.
        calls: add_lamp()
      - name: room
        means: A place that has the lamps it got.
        calls: add_room()
    actions:
      - sentence: <room> gets <new lamp>
        gives: str
        means: The lamp is in the room from then on.
        calls: put_lamp(room, lamp)
  ````
- **AND** a vocabulary: -> $X
  ````
  entries: |
    kinds:
      - name: lamp
        means: Something that shines when it is switched on.
        calls: add_lamp()
    checks:
      - sentence: <lamp> is bright
        gives: int
        means: It has many watts.
        calls: is_bright(lamp)
  ````
- **THEN** $V isn't sound
- **AND** $W isn't sound
- **AND** $X isn't sound
