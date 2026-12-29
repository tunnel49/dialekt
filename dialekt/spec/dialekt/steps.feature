Feature: steps
  Says what a step means, how it points at a thing or finds one, and what is refused before anything runs. What all
  these features share is in [README.md](README.md).

  Uses:
    /dialekt/dsl/data.yaml
    /dialekt/dsl/dialekt.yaml

  Rule: A step points at a thing by its name
    A step that introduces or finds a thing SHALL be able to end in an arrow and a name for it, as in `a lamp -> $A`. A
    name is `$` and letters or digits. The article is "an" before a vowel. Later steps point at the thing by its name
    alone, and in no other way. A name is given once in a scenario, whatever the kind. A name that nobody gave, or a
    thing of a kind that doesn't fit there, is refused before anything runs.

    # From OpenSpec: dialekt / Two things of one kind
    @task_3
    Scenario: Two things of one kind
      Given a specification: -> $S
        ```
        scenarios: |
          Scenario: two lamps
            Given a lamp -> $A
            And a lamp -> $B
            When $A is switched on
            Then $A is lit
            And $B isn't lit

          Scenario: a name like a word of the vocabulary
            Given a lamp -> $lit
            Then $lit isn't lit
        ```
      When $S is run
      Then $S passes

    # From OpenSpec: dialekt / Names that are refused
    @task_15
    Scenario: Names that are refused
      Given a specification: -> $S
        ```
        scenarios: |
          Scenario: nobody gave it
            Given a lamp -> $A
            Then $B isn't lit

          Scenario: only another scenario gave it
            Given a lamp -> $C
            Then $A isn't lit

          Scenario: a room isn't lit
            Given a room -> $R
            Then $R isn't lit

          Scenario: given twice
            Given a lamp -> $A
            And a room -> $A
            Then $A isn't lit

          Scenario: given to what isn't there
            Given a room -> $R
            Then $R doesn't have a lamp -> $C

          Scenario: no name at all
            Given a lamp -> $A
            Then the lamp isn't lit
            And it isn't lit
            And the lamp $A isn't lit
        ```
      When $S is read
      Then $S.mistakes equals:
        | at                           | word | cause        |
        |------------------------------|------|--------------|
        | $B isn't lit                 | $B   | unknown name |
        | $A isn't lit                 | $A   | unknown name |
        | $R isn't lit                 | $R   | wrong kind   |
        | a room -> $A                 | $A   | taken name   |
        | $R doesn't have a lamp -> $C | $C   | unknown name |
        | the lamp isn't lit           | lamp | unknown word |
        | it isn't lit                 | it   | unknown word |
        | the lamp $A isn't lit        | lamp | unknown word |

    # From OpenSpec: dialekt / The ways to introduce a thing
    @task_42
    Scenario: The ways to introduce a thing
      Given a vocabulary: -> $V
        ```
        text: |
          language: offices
          version: v0
          about: Places to work in.
          values:
            - name: is
              means: Whether it is so.
              choice: {is: true, isn't: false}
          kinds:
            - name: office
              means: A place to work in.
              fields: {floor: int, label: str}
              calls: add_office(floor, label)
              reads: read_office(office, field)
          checks:
            - sentence: <office> <is> open
              means: Somebody can go in.
              calls: check_open(office, is)
        ```
      And a specification: -> $S
        ```
        text: |
          Feature: offices
            Uses:
              offices v0

            Scenario: with and without a name and properties
              Given an office
              And an office -> $A
              And an office with {floor: 3}
              And an office with {floor: 3, label: North} -> $North2
              Then $North2 is open

            Scenario: the wrong article
              Given a office -> $C
              Then $C is open
        ```
      When $S is read
      Then $S.mistakes equals:
        | at             | word | cause        |
        |----------------|------|--------------|
        | a office -> $C | a    | unknown word |

  Rule: A step can find a thing
    A check whose pattern ends in `<new …>` SHALL look for the things that have the properties in the step, and fail
    when there is none. A step can give a name to what it finds, and leaves `$result` as it was. If several things fit
    the name, the scenario stops, since the step doesn't say which one is meant. In the opposite wording the check fails
    when there is one, and a name is refused.

    # From OpenSpec: dialekt / None, one and several
    @task_15
    Scenario: None, one and several
      Given a specification: -> $S
        ```
        scenarios: |
          Background:
            Given a room -> $R
            And a room -> $Empty
            When $R gets a lamp with {watts: 40, label: Desk}
            And $R gets a lamp with {watts: 40, label: Shelf}

          Scenario: there is none
            Then $Empty doesn't have a lamp
            And $R doesn't have a lamp with {watts: 60}
            And $Empty has a lamp

          Scenario: only another one
            Then $R has a lamp with {watts: 60}

          Scenario: there is one
            Then $R has a lamp with {label: Shelf} -> $C
            And $C.watts equals 40
            And $R doesn't have a lamp with {label: Shelf}

          Scenario: several, without a name
            Then $R has a lamp with {watts: 40}

          Scenario: several, with a name
            Then $R has a lamp with {watts: 40} -> $C
        ```
      When $S is run
      Then $S.results equals:
        | scenario                | result                                  | at                                           |
        |-------------------------|-----------------------------------------|----------------------------------------------|
        | there is none           | isn't so                                | $Empty has a lamp                            |
        | only another one        | isn't so                                | '$R has a lamp with {watts: 60}'             |
        | there is one            | isn't so                                | "$R doesn't have a lamp with {label: Shelf}" |
        | several, without a name | passes                                  |                                              |
        | several, with a name    | "couldn't be answered: 2 things fit $C" | '$R has a lamp with {watts: 40} -> $C'       |

  Rule: A step has exactly one meaning
    A vocabulary in which one clause can be read in two ways SHALL be refused before anything runs, wherever the two
    readings come from: an action, a check, or the introduction of a thing. A name in a clause can stand for a thing of
    any kind. A step that fits no pattern is a mistake that names the word where it went wrong. Neither the keyword nor
    the steps around it change what a step means, but a step under Then that isn't a check is refused.

    # From OpenSpec: dialekt / One clause, two patterns
    @task_34
    Scenario: One clause, two patterns
      Given a vocabulary: -> $V
        ```
        entries: |
          kinds:
            - name: lamp
              means: Something that shines when it is switched on.
              fields: {watts: int}
              calls: add_lamp(watts)
              reads: read_lamp(lamp, field)
            - name: room
              means: A place that has the lamps it got.
              calls: add_room()
          actions:
            - sentence: <room> gets <new lamp>
              means: The lamp is in the room from then on.
              calls: put_lamp(room, lamp)
            - sentence: <room> gets a lamp
              means: It gets any lamp.
              calls: put_any_lamp(room)
        ```
      And a vocabulary: -> $W
        ```
        entries: |
          kinds:
            - name: lamp
              means: Something that shines when it is switched on.
              calls: add_lamp()
            - name: room
              means: A place that has the lamps it got.
              calls: add_room()
          checks:
            - sentence: <lamp> is ready
              means: It can be switched on.
              calls: is_ready(lamp)
            - sentence: <room> is ready
              means: It has a lamp.
              calls: has_lamp(room)
        ```
      And a vocabulary: -> $X
        ```
        entries: |
          checks:
            - sentence: <str> is long
              means: It has many letters.
              calls: is_long(str)
            - sentence: <int> is long
              means: It has many digits.
              calls: is_large(int)
        ```
      And a vocabulary: -> $Y
        ```
        entries: |
          checks:
            - sentence: <value> is long
              means: It has many parts.
              calls: is_long(value)
        ```
      Then $V isn't sound
      And $W isn't sound
      And $X isn't sound
      And $Y is sound

    # From OpenSpec: dialekt / Words that don't fit
    @task_19
    Scenario: Words that don't fit
      Given a specification: -> $S
        ```
        scenarios: |
          Scenario: a misspelled word
            Given a lamp -> $A
            Then $A isn't litt

          Scenario: a string or a word for a name, and a name for a string
            Given a lamp with {label: A} -> $A
            Then "A" is lit
            And A is lit
            And $A.label equals $A
        ```
      When $S is read
      Then $S.mistakes equals:
        | at                 | word | cause        |
        |--------------------|------|--------------|
        | $A isn't litt      | litt | unknown word |
        | '"A" is lit'       | lit  | unknown word |
        | A is lit           | A    | unknown word |
        | $A.label equals $A | $A   | wrong kind   |

    # From OpenSpec: dialekt / The keyword doesn't change what a step does
    @task_3
    Scenario: The keyword doesn't change what a step does
      Given a specification: -> $S
        ```
        scenarios: |
          Scenario: an action after Given
            Given a lamp -> $A
            And $A is switched on
            Then $A is lit

          Scenario: a check after Given
            Given a lamp -> $A
            And $A is lit
            Then $A isn't lit
        ```
      When $S is run
      Then $S.results equals:
        | scenario              | result   | at        |
        |-----------------------|----------|-----------|
        | an action after Given | passes   |           |
        | a check after Given   | isn't so | $A is lit |

    # From OpenSpec: dialekt / Something is done under Then
    @task_3
    Scenario: Something is done under Then
      Given a specification: -> $S
        ```
        scenarios: |
          Scenario: an action
            Given a lamp -> $A
            Then $A is switched on
            And $A is lit

          Scenario: an introduction after a check
            Given a lamp -> $A
            Then $A isn't lit
            And a lamp -> $B

          Scenario: an action after the next When
            Given a lamp -> $A
            Then $A isn't lit
            When $A is switched on
            Then $A is lit
        ```
      When $S is read
      Then $S.mistakes equals:
        | at                | word | cause      |
        |-------------------|------|------------|
        | $A is switched on |      | stray line |
        | a lamp -> $B      |      | stray line |

  Rule: Nothing is passed over
    A specification with a mistake SHALL be refused as a whole, and none of its steps run. A mistake is a step without a
    meaning, a line that isn't a step where steps are, a scenario without a check, or a form that dialekt doesn't have
    yet. Every mistake is named with its line, but lines that aren't steps come first: the steps are read once those are
    right.

    # From OpenSpec: dialekt / One mistake stops everything
    @task_3
    Scenario: One mistake stops everything
      Given a specification: -> $S
        ```
        scenarios: |
          Scenario: right
            Given a lamp -> $A
            Then $A isn't lit

          Scenario: wrong
            Given a lamp -> $A
            Then the moon is full
        ```
      When $S is run
      Then $S is refused
      And $S runs 0 steps

    # From OpenSpec: dialekt / A line that isn't a step comes before every other mistake
    @task_3
    Scenario: A line that isn't a step comes before every other mistake
      Given a specification: -> $S
        ```
        scenarios: |
          Scenario: a misspelled keyword
            Given a lamp -> $A
            Adn $A is switched on
            Then the moon is full
        ```
      When $S is read
      Then $S.mistakes equals:
        | at                    | word | cause      |
        |-----------------------|------|------------|
        | Adn $A is switched on |      | stray line |

    # From OpenSpec: dialekt / What Gherkin would let pass
    @task_15
    Scenario: What Gherkin would let pass
      Given a specification: -> $S
        ```
        scenarios: |
          Scenario: a misspelled keyword on the first line
            Givn a lamp -> $A
            And a room -> $R
            Then $R doesn't have a lamp

          Scenario Outline: examples, which dialekt doesn't have yet
            Given a lamp -> $A
            Then $A isn't lit

            Examples:
              | watts |
              | 40    |
        ```
      When $S is read
      Then $S.mistakes equals:
        | at                                                           | word | cause      |
        |--------------------------------------------------------------|------|------------|
        | Givn a lamp -> $A                                            |      | stray line |
        | "Scenario Outline: examples, which dialekt doesn't have yet" |      | stray line |
        | "Examples:"                                                  |      | stray line |

    # From OpenSpec: dialekt / A scenario that checks nothing
    @task_3
    Scenario: A scenario that checks nothing
      Given a specification: -> $S
        ```
        scenarios: |
          Scenario: no check
            Given a lamp -> $A
            When $A is switched on
        ```
      When $S is read
      Then $S.mistakes equals:
        | at                   | word | cause         |
        |----------------------|------|---------------|
        | "Scenario: no check" |      | missing check |
