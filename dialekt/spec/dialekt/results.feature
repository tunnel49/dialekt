Feature: results
  Says how later steps get at what a step gave, and at what is inside a thing or a value. What all these features share
  is in [README.md](README.md).

  Uses:
    /dialekt/dsl/data.yaml
    /dialekt/dsl/dialekt.yaml

  Rule: The latest result is $result
    An action that gives a result, and a step that introduces a thing, SHALL leave it under the name `$result`, which
    stands wherever a name can. It is always the latest one of the scenario, and a step that gives none leaves it as it
    was. Before the first result, `$result` is an unknown name. A scenario can't give that name itself: there it is a
    taken name.

    # From OpenSpec: dialekt / The latest result
    @task_15
    Scenario: The latest result
      Given a specification: -> $S
        ```
        scenarios: |
          Scenario: a result without a name of its own
            Given a lamp with {label: Desk} -> $A
            When the label of $A is read
            Then $result equals "Desk"

          Scenario: another result takes its place
            Given a lamp with {label: Desk} -> $A
            And a lamp with {label: Shelf} -> $B
            When the label of $A is read
            And the label of $B is read
            Then $result equals "Shelf"

          Scenario: a step that gives none leaves it as it was
            Given a lamp with {label: Desk} -> $A
            When the label of $A is read
            And $A is switched on
            Then $result equals "Desk"

          Scenario: a new thing is a result too
            Given a room
            When $result gets a lamp with {watts: 60}
            And $result is switched on
            Then $result is lit
            And $result.watts equals 60
        ```
      When $S is run
      Then $S passes

    # From OpenSpec: dialekt / No result to point at
    @task_15
    Scenario: No result to point at
      Given a specification: -> $S
        ```
        scenarios: |
          Scenario: no step has given one yet
            Then $result equals "Desk"

          Scenario: a lamp isn't a text
            Given a lamp with {label: Desk}
            Then $result equals "Desk"

          Scenario: a text isn't lit
            Given a lamp with {label: Desk} -> $A
            When the label of $A is read
            Then $result isn't lit

          Scenario: behind a step that can't be read
            Given a lamp with {colour: red}
            Then $result is lit
        ```
      When $S is read
      Then $S.errors equals:
        | at                          | word    | cause        |
        |-----------------------------|---------|--------------|
        | $result equals "Desk"       | $result | unknown name |
        | $result equals "Desk"       | $result | wrong kind   |
        | $result isn't lit           | $result | wrong kind   |
        | "a lamp with {colour: red}" | colour  | unknown word |

  Rule: A step can give its result a name
    A step that gives a result SHALL be able to end in an arrow and a name, after the colon if a block follows. The
    result then has that name too, and keeps it when the next one comes. On a step that gives none, the arrow is an
    unknown word. On the page of its vocabulary, such an action has either `gives` or a `<new …>`. Only a thing can be
    new, and a check gives nothing.

    # From OpenSpec: dialekt / A name that lasts
    @task_15
    Scenario: A name that lasts
      Given a specification: -> $S
        ```
        scenarios: |
          Scenario: two results in one scenario
            Given a lamp with {label: Desk} -> $A
            And a lamp with {label: Shelf} -> $B
            When the label of $A is read -> $a
            And the label of $B is read -> $b
            Then $a equals "Desk"
            And $b equals "Shelf"
            And $result equals "Shelf"
        ```
      When $S is run
      Then $S passes

    # From OpenSpec: dialekt / The name stands after the colon
    @task_99
    Scenario: The name stands after the colon
      Given a vocabulary: -> $V
        ```
        text: |
          language: lists
          version: v0
          about: Putting things in order.
          values:
            - name: row
              means: One label.
              fields: {label: str}
          actions:
            - sentence: the labels are sorted
              takes: labels:seq(row)
              gives: seq(row)
              means: Gives them from A to Z.
              calls: sort_labels(labels)
        ```
      And a specification: -> $S
        ```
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
        ```
      When $S is read
      Then $S isn't refused

    # From OpenSpec: dialekt / The name stands before the colon
    @task_36
    Scenario: The name stands before the colon
      Given a specification: -> $S
        """
        scenarios: |
          Scenario: the colon isn't the end of the sentence
            Given a lamp -> $A:
              ```
              label: Desk
              ```
            Then $A isn't lit
        """
      When $S is read
      Then $S.errors equals:
        | at              | word | cause            |
        |-----------------|------|------------------|
        | "a lamp -> $A:" |      | unreadable block |

    # From OpenSpec: dialekt / Nothing to name, or a name that can't be given
    @task_15
    Scenario: Nothing to name, or a name that can't be given
      Given a specification: -> $S
        ```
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
        ```
      When $S is read
      Then $S.errors equals:
        | at                                 | word    | cause        |
        |------------------------------------|---------|--------------|
        | $A is switched on -> $x            | ->      | unknown word |
        | $B isn't lit -> $x                 | ->      | unknown word |
        | the label of $D is read -> $result | $result | taken name   |
        | a lamp -> $result                  | $result | taken name   |

    # From OpenSpec: dialekt / Vocabularies that give a result in another way
    @task_34
    Scenario: Vocabularies that give a result in another way
      Given a vocabulary: -> $V
        ```
        entries: |
          kinds:
            - name: lamp
              means: Something that shines when it is switched on.
              calls: add_lamp()
          actions:
            - sentence: the label of <lamp> is read as <new str>
              means: Gives the text on it.
              calls: read_label(lamp, str)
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
          actions:
            - sentence: <room> gets <new lamp>
              gives: str
              means: The lamp is in the room from then on.
              calls: put_lamp(room, lamp)
        ```
      And a vocabulary: -> $X
        ```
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
        ```
      Then $V isn't sound
      And $W isn't sound
      And $X isn't sound

  Rule: A path leads into a thing or a value
    `$A.label` SHALL stand wherever a value or a thing can, also in the braces of a new thing. It is the singular query
    of JSONPath (RFC 9535), with a name for its root: `.` and a name, or a position from 0 on, as in
    `$A.spot.lenses[0].size`. A name is a letter or `_`, then letters, digits and `_`, and no property has another. A
    part that can't be there is a wrong kind. What a map or a seq holds is known only in the run: a query that gives
    nothing, or a value that doesn't fit, stops the scenario.

    # From OpenSpec: dialekt / Into a thing, a map and a list
    @task_18
    Scenario: Into a thing, a map and a list
      Given a specification: -> $S
        """
        text: |
          Feature: a stage
            Uses:
              data v0
              stage v0

            Background:
              Given a lamp with {colour: red, spot: {width: 3, lenses: [{size: 40}, {size: 60}]}} -> $A

            Scenario: a property
              Then $A.colour equals "red"
              And $A.spot equals:
                ```
                {width: 3, lenses: [{size: 40}, {size: 60}]}
                ```

            Scenario: what a map and a list hold
              Then $A.spot.width equals 3
              And $A.spot.lenses[0].size equals 40
              And $A.spot.lenses[1].size equals 60
              And $A.spot.lenses[0] equals:
                ```
                {size: 40}
                ```

            Scenario: for a new thing
              Given a lamp with {colour: $A.colour, spot: $A.spot.lenses[1]} -> $B
              Then $B.colour equals "red"
              And $B.spot.size equals 60

            Scenario: a property that is a thing
              Given a rig with {front: $A}
              When $result.front is switched on
              Then $A is lit
              And $result.front.colour equals "red"
        """
      When $S is run
      Then $S passes

    # From OpenSpec: dialekt / Paths that are refused before anything runs
    @task_18
    Scenario: Paths that are refused before anything runs
      Given a specification: -> $S
        ```
        text: |
          Feature: a stage
            Uses:
              data v0
              stage v0

            Scenario: known from the vocabulary
              Given a lamp with {colour: red, spot: {width: 3}} -> $A
              Then $A.color equals "red"
              And $A.colour.length equals 3
              And $A.colour[0] equals "r"
              And $A.spot[0] equals 3
              And $A.spot is lit
              And $B.colour equals "red"
              And the colour of $A equals "red"
              When a lamp -> $C.front
        ```
      When $S is read
      Then $S.errors equals:
        | at                            | word             | cause        |
        |-------------------------------|------------------|--------------|
        | $A.color equals "red"         | $A.color         | wrong kind   |
        | $A.colour.length equals 3     | $A.colour.length | wrong kind   |
        | $A.colour[0] equals "r"       | $A.colour[0]     | wrong kind   |
        | $A.spot[0] equals 3           | $A.spot[0]       | wrong kind   |
        | $A.spot is lit                | $A.spot          | wrong kind   |
        | $B.colour equals "red"        | $B               | unknown name |
        | the colour of $A equals "red" | the              | unknown word |
        | a lamp -> $C.front            | $C.front         | unknown word |

    # From OpenSpec: dialekt / Paths that give nothing, or something else
    @task_18
    Scenario: Paths that give nothing, or something else
      Given a specification: -> $S
        ```
        text: |
          Feature: a stage
            Uses:
              data v0
              stage v0

            Background:
              Given a lamp with {spot: {width: 3, lenses: [{size: 40}]}} -> $A

            Scenario: no such key
              Then $A.spot.height equals 3

            Scenario: in the opposite wording
              Then $A.spot.height doesn't equal 3

            Scenario: no such position
              Then $A.spot.lenses[1] doesn't equal 3

            Scenario: a name in a list
              Then $A.spot.lenses.size equals 40

            Scenario: behind a number
              Then $A.spot.width.unit equals 3

            Scenario: nothing for a new thing
              Given a lamp with {colour: $A.spot.colour}
              Then $A isn't lit

            Scenario: a number for a text
              Given a lamp with {colour: $A.spot.width}
              Then $A isn't lit

            Scenario: a number beside a text
              Then $A.spot.width equals "3"
        ```
      When $S is run
      Then $S.results equals:
        | scenario                | result                                                              | at                                     |
        |-------------------------|---------------------------------------------------------------------|----------------------------------------|
        | no such key             | "couldn't be answered: $A.spot has no height"                       | $A.spot.height equals 3                |
        | in the opposite wording | "couldn't be answered: $A.spot has no height"                       | $A.spot.height doesn't equal 3         |
        | no such position        | "couldn't be answered: $A.spot.lenses has no [1]"                   | $A.spot.lenses[1] doesn't equal 3      |
        | a name in a list        | "couldn't be answered: $A.spot.lenses has no size"                  | $A.spot.lenses.size equals 40          |
        | behind a number         | "couldn't be answered: $A.spot.width has no unit"                   | $A.spot.width.unit equals 3            |
        | nothing for a new thing | "couldn't be done: $A.spot has no colour"                           | 'a lamp with {colour: $A.spot.colour}' |
        | a number for a text     | "couldn't be done: $A.spot.width is an int, and a str belongs here" | 'a lamp with {colour: $A.spot.width}'  |
        | a number beside a text  | "couldn't be answered: an int can't be compared with a str"         | $A.spot.width equals "3"               |

    # From OpenSpec: dialekt / The rest of JSONPath
    @task_18
    Scenario: The rest of JSONPath
      Given a specification: -> $S
        ```
        scenarios: |
          Scenario: several places, from the end, and a name in quotes
            Given a lamp with {timer: [{at: 18:00}]} -> $A
            Then $A.timer[*] equals 1
            And $A.timer[0:1] equals 1
            And $A.timer[-1] equals 1
            And $A.timer[01] equals 1
            And $A.timer[0]["at"] equals "18:00"
            And $A..at equals "18:00"
            When a lamp with {label: $A.timer[-1]}
        ```
      When $S is read
      Then $S.errors equals:
        | at                                  | word     | cause            |
        |-------------------------------------|----------|------------------|
        | "$A.timer[*] equals 1"              | "[*]"    | unknown word     |
        | "$A.timer[0:1] equals 1"            | "[0"     | unknown word     |
        | "$A.timer[-1] equals 1"             | "[-1]"   | unknown word     |
        | "$A.timer[01] equals 1"             | "[01]"   | unknown word     |
        | '$A.timer[0]["at"] equals "18:00"'  | "["      | unknown word     |
        | '$A..at equals "18:00"'             | ..at     | unknown word     |
        | "a lamp with {label: $A.timer[-1]}" | $A.timer | unreadable block |

    # From OpenSpec: dialekt / A property with another name
    @task_24
    Scenario: A property with another name
      Given a vocabulary: -> $V
        ```
        entries: |
          kinds:
            - name: lamp
              means: Something that shines when it is switched on.
              fields: {max watts: int}
              calls: add_lamp(max watts)
              reads: read_lamp(lamp, field)
        ```
      And a vocabulary: -> $W
        ```
        entries: |
          kinds:
            - name: lamp
              means: Something that shines when it is switched on.
              fields: {max-watts: int}
              calls: add_lamp(max-watts)
              reads: read_lamp(lamp, field)
        ```
      And a vocabulary: -> $X
        ```
        entries: |
          kinds:
            - name: lamp
              means: Something that shines when it is switched on.
              fields: {max_watts: int}
              calls: add_lamp(max_watts)
              reads: read_lamp(lamp, field)
        ```
      Then $V isn't sound
      And $W isn't sound
      And $X is sound
