Feature: choices
  Says how one of some words can stand in a sentence, such as "is" or "isn't". What all these features share is in
  [README.md](README.md).

  Uses:
    /dialekt/dsl/data.yaml
    /dialekt/dsl/dialekt.yaml

  Rule: A choice is one of some words
    A `choice` under `values` SHALL list the words that can stand at its place, each with the value that the function
    gets for it. In a list, and without a value in a map, a word stands for itself. A step has the word as it is,
    without quotes, and no name can stand there, since the word decides how the step reads. Two words can have the same
    value. A choice stands only in a sentence, and not in a block, a field or a result.

    # From OpenSpec: dialekt / The vocabulary of beacons
    @task_99
    Scenario: The vocabulary of beacons
      When the vocabulary "beacons v0" is read -> $v
      Then $v equals:
        ```
        |
          language: beacons
          version: v0
          about: Lamps on a coast.
          values:
            - name: is
              means: Whether it is so.
              choice: {is: true, isn't: false}
            - name: lit
              means: Whether it shines.
              choice: {on: true, off: false, lit: true, unlit: false}
            - name: colour
              means: What it shows to a ship.
              choice: [red, green]
          kinds:
            - name: beacon
              means: A lamp that shows a colour. A new one is dark.
              fields: {colour: str}
              calls: add_beacon(colour)
              reads: read_beacon(beacon, field)
          actions:
            - sentence: <beacon> is turned <lit>
              means: It shines from then on, or doesn't.
              calls: turn(beacon, lit)
            - sentence: <beacon> is turned to <colour>
              means: It shows that colour from then on.
              calls: show(beacon, colour)
          checks:
            - sentence: <beacon> <is> <lit>
              means: It shines, or doesn't.
              calls: check_lit(beacon, is, lit)
            - sentence: <beacon> <is> <colour>
              means: It shows that colour.
              calls: check_colour(beacon, colour, is)
        ```

    # From OpenSpec: dialekt / The function gets what the word stands for
    @task_42
    Scenario: The function gets what the word stands for
      Given a specification: -> $S
        ```
        text: |
          Feature: beacons
            Uses:
              data v0
              beacons v0

            Background:
              Given a beacon -> $A
              When $A is turned on
              And $A is turned to green

            Scenario: words with the same value
              Then $A is on
              And $A is lit
              And $A isn't off
              And $A isn't unlit

            Scenario: a word that stands for itself
              Then $A.colour equals "green"
              And $A is green
              And $A isn't red

            Scenario: on, and said to be unlit
              Then $A is unlit

            Scenario: on, and said not to be
              Then $A isn't on

            Scenario: green, and said to be red
              Then $A is red
        ```
      When $S is run
      Then $S.results equals:
        | scenario                     | result   | at          |
        |------------------------------|----------|-------------|
        | words with the same value    | passes   |             |
        | a word that stands for itself | passes   |             |
        | on, and said to be unlit     | isn't so | $A is unlit |
        | on, and said not to be       | isn't so | $A isn't on |
        | green, and said to be red    | isn't so | $A is red   |

    # From OpenSpec: dialekt / What can't stand for a word
    @task_42
    Scenario: What can't stand for a word
      Given a specification: -> $S
        ```
        text: |
          Feature: beacons
            Uses:
              beacons v0

            Scenario: a beacon
              Given a beacon with {colour: red} -> $A
              When $A is turned to blue
              And $A is turned to "red"
              And $A is turned to $A.colour
              And $A is turned true
              Then $A is on
        ```
      When $S is read
      Then $S.errors equals:
        | at                        | word      | cause        |
        |---------------------------|-----------|--------------|
        | $A is turned to blue      | blue      | unknown word |
        | '$A is turned to "red"'   | red       | unknown word |
        | $A is turned to $A.colour | $A.colour | unknown word |
        | $A is turned true         | "true"    | unknown word |

    # From OpenSpec: dialekt / Choices with a flaw
    @task_42
    Scenario: Choices with a flaw
      When each page is read: -> $flaws
        | entries                                                                                                                                         |
        |-------------------------------------------------------------------------------------------------------------------------------------------------|
        | '{values: [{name: side, means: Where it is., choice: []}]}'                                                                                     |
        | '{values: [{name: side, means: Where it is., choice: left}]}'                                                                                   |
        | '{values: [{name: side, means: Where it is., choice: [left, left]}]}'                                                                           |
        | '{values: [{name: side, means: Where it is., choice: [left, <int>]}]}'                                                                          |
        | '{values: [{name: side, means: Where it is., choice: [left, right], type: str}]}'                                                               |
        | '{values: [{name: side, means: Where it is., choice: [left, right]}], kinds: [{name: door, means: A way in., fields: {side: side}}]}'           |
        | '{values: [{name: side, means: Where it is., choice: [left, right]}], actions: [{sentence: it turns <side>, means: It turns., calls: turn()}]}' |
        | '{actions: [{sentence: "it turns [left]", means: It turns., calls: turn()}]}'                                                                   |
      Then $flaws equals:
        | at              | word     | flaw                |
        |-----------------|----------|---------------------|
        | side            | choice   | missing             |
        | side            | choice   | unreadable page     |
        | side            | left     | taken name          |
        | side            | <int>    | unreadable name     |
        | side            | type     | unknown key         |
        | door            | side     | unknown type        |
        | it turns <side> | side     | wrong arguments     |
        | it turns [left] | "[left]" | unreadable sentence |

    # From OpenSpec: dialekt / A word of a choice that is a word of another sentence
    @task_42
    Scenario: A word of a choice that is a word of another sentence
      Given a vocabulary: -> $V
        ```
        entries: |
          values:
            - name: side
              means: Where it is.
              choice: [left, right]
          actions:
            - sentence: it turns <side>
              means: It turns to that side.
              calls: turn(side)
            - sentence: it turns left
              means: It turns to the left.
              calls: turn_left()
        ```
      And a vocabulary: -> $W
        ```
        entries: |
          values:
            - name: side
              means: Where it is.
              choice: {left: , right: }
          actions:
            - sentence: it turns <side>
              means: It turns to that side.
              calls: turn(side)
            - sentence: it turns back
              means: It turns round.
              calls: turn_back()
        ```
      Then $V isn't sound
      And $W is sound

  Rule: A check that finds a thing can say that there is none
    A check that finds a thing SHALL have at most one choice of true and false, such as `<has>` for "has" and "doesn't
    have". Its function doesn't get that one, since it gives all that it finds either way. With true the check holds
    when something is found, and with false when nothing is. Every other choice is passed on as elsewhere.

    # From OpenSpec: dialekt / A choice in a check that finds a thing
    @task_42
    Scenario: A choice in a check that finds a thing
      When each page is read: -> $flaws
        | entries                                                                                                                                                                                                                                                 |
        |---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|
        | '{values: [{name: has, means: Whether it is there., choice: {has: true, lacks: false}}], kinds: [{name: door, means: A way in., calls: add_door()}], checks: [{sentence: it <has> <new door>, means: It is there., calls: "find(has, door)"}]}'         |
        | '{values: [{name: has, means: Whether it is there., choice: {has: true, lacks: false}}], kinds: [{name: door, means: A way in., calls: add_door()}], checks: [{sentence: it <has> or <other:has> <new door>, means: It is there., calls: find(door)}]}' |
      Then $flaws equals:
        | at                                 | word | flaw                |
        |------------------------------------|------|---------------------|
        | it <has> <new door>                | has  | wrong arguments     |
        | it <has> or <other:has> <new door> | door | unreadable sentence |
