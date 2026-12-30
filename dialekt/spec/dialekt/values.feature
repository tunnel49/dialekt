Feature: values
  Says how a value is written, on the line of a step, in a block or in a table, and where it fits. What all these
  features share is in [README.md](README.md).

  Uses:
    /dialekt/dsl/data.yaml
    /dialekt/dsl/dialekt.yaml

  Rule: A value is written out, or held by a name or a thing
    Where a pattern has a type, such as `<str>`, a step SHALL be able to give a value of it in three ways: written out,
    as a name that holds one, as in "$t", or as a property of a thing, as in "$A.label". It is the same clause with the
    same function, which gets the value and can't tell which way it was written.

    # From OpenSpec: dialekt / The three ways to give a value
    @task_18
    Scenario: The three ways to give a value
      Given a specification: -> $S
        ```
        scenarios: |
          Background:
            Given a lamp with {label: "Desk: left"} -> $A
            And a room with {label: Study} -> $R
            When the label of $A is read -> $t

          Scenario: written out
            Then $A.label equals "Desk: left"
            And $R.label equals "Study"

          Scenario: held by a name
            Given a lamp with {label: $t} -> $B
            Then $A.label equals $t
            And $B.label equals "Desk: left"

          Scenario: held by a thing
            Given a lamp with {label: Study} -> $B
            Then $B.label equals $R.label

          Scenario: another value
            Then $R.label equals $t
        ```
      When $S is run
      Then $S.results equals:
        | scenario        | result   | at                 |
        |-----------------|----------|--------------------|
        | written out     | passes   |                    |
        | held by a name  | passes   |                    |
        | held by a thing | passes   |                    |
        | another value   | isn't so | $R.label equals $t |

  Rule: A pattern says which types it takes
    A pattern SHALL take only values of the types that it names, and nothing is converted to fit. `<value>` takes any
    type, but every `<value>` of one pattern takes the same one. `<number>` takes an int or a float, and those two are
    one type to `<value>`. A type that doesn't fit is refused before anything runs. dialekt itself compares nothing:
    "equals" comes from the data vocabulary, which gives an error when two types meet inside a seq or a map.

    # From OpenSpec: dialekt / Types that don't fit
    @task_18
    Scenario: Types that don't fit
      Given a specification: -> $S
        """
        scenarios: |
          Background:
            Given a lamp with {watts: 40, label: "40"} -> $A
            When the label of $A is read -> $t

          Scenario: a text for a number
            Given a lamp with {watts: "40"} -> $B
            And a lamp with {watts: $t} -> $C
            Then $A isn't lit

          Scenario: a number, a bool and a list for a text
            Given a lamp with {label: 40} -> $B
            And a lamp with {label: true} -> $C
            And a lamp: -> $D
              ```
              label:
                - Desk
              ```
            Then $A isn't lit

          Scenario: a text for a lamp
            Then $t isn't lit

          Scenario: two types in one check
            Then $A.watts equals "40"
            And $A.watts doesn't equal "40"
            And $A.watts equals $A.label
            And $A.label equals:
              ```
              - Desk
              ```
        """
      When $S is read
      Then $S.errors equals:
        | at                                | word   | cause      |
        |-----------------------------------|--------|------------|
        | 'a lamp with {watts: "40"} -> $B' | "40"   | wrong kind |
        | 'a lamp with {watts: $t} -> $C'   | $t     | wrong kind |
        | 'a lamp with {label: 40} -> $B'   | "40"   | wrong kind |
        | 'a lamp with {label: true} -> $C' | "true" | wrong kind |
        | "a lamp: -> $D"                   |        | wrong kind |
        | $t isn't lit                      | $t     | wrong kind |
        | $A.watts equals "40"              | "40"   | wrong kind |
        | $A.watts doesn't equal "40"       | "40"   | wrong kind |
        | $A.watts equals $A.label          | $A.label | wrong kind |
        | "$A.label equals:"                |        | wrong kind |

    # From OpenSpec: dialekt / Whole numbers and decimals
    @task_3
    Scenario: Whole numbers and decimals
      Given a specification: -> $S
        ```
        scenarios: |
          Scenario: two lamps
            Given a lamp with {watts: 40} -> $A
            And a lamp with {watts: 40.5} -> $B
            Then $A.watts equals 40.0
            And $A.watts doesn't equal $B.watts
        ```
      When $S is run
      Then $S passes

  Rule: A value is YAML, wherever it stands
    A value has one of YAML's types: str, int, float, bool, seq or map. It SHALL mean the same on the step's line, in a
    table cell and in a block. On the line a str stands in quotes, and a seq or a map stands only in a new thing's
    properties. A block is one YAML document and the last value of its step, whose sentence then ends in `:`. What JSON
    can't hold, such as `.nan`, is refused.

    # From OpenSpec: dialekt / The same value in other forms
    @task_15
    Scenario: The same value in other forms
      Given a specification: -> $S
        """
        scenarios: |
          Scenario: a number in a block
            Given a lamp: -> $A
              ```
              watts:
                40
              ```
            Then $A.watts equals 40

          Scenario: a text in a block
            Given a lamp with {label: by the window} -> $A
            Then $A.label equals:
              ```
              by the window
              ```

          Scenario: a list on one line, with its keys in another order
            Given a lamp: -> $A
              ```
              timer:
                - start: "18:00"
                  end: "23:00"
              ```
            Then $A.timer equals:
              ```
              [{end: "23:00", start: "18:00"}]
              ```
        """
      When $S is run
      Then $S passes

    # From OpenSpec: dialekt / Another value
    @task_18
    Scenario: Another value
      Given a specification: -> $S
        """
        scenarios: |
          Background:
            Given a lamp: -> $A
              ```
              label: |
                Desk
                  "by the window"
              ```
            And a lamp: -> $B
              ```
              timer:
                - start: "18:00"
                  watts: 40
              ```

          Scenario: the same text
            Then $A.label equals:
              ```
              |
                Desk
                  "by the window"
              ```

          Scenario: other spaces
            Then $A.label equals:
              ```
              |
                Desk
                "by the window"
              ```

          Scenario: another number
            Then $B.timer equals:
              ```
              - {start: "18:00", watts: 60}
              ```

          Scenario: another key
            Then $B.timer equals:
              ```
              - {begin: "18:00", watts: 40}
              ```

          Scenario: one more
            Then $B.timer equals:
              ```
              - {start: "18:00", watts: 40}
              - {start: "23:00", watts: 0}
              ```

          Scenario: a text where the number was
            Then $B.timer equals:
              ```
              - {start: "18:00", watts: "40"}
              ```
        """
      When $S is run
      Then $S.results equals:
        | scenario                    | result                                                      | at                 |
        |-----------------------------|-------------------------------------------------------------|--------------------|
        | the same text               | passes                                                      |                    |
        | other spaces                | isn't so                                                    | "$A.label equals:" |
        | another number              | isn't so                                                    | "$B.timer equals:" |
        | another key                 | isn't so                                                    | "$B.timer equals:" |
        | one more                    | isn't so                                                    | "$B.timer equals:" |
        | a text where the number was | "couldn't be answered: an int can't be compared with a str" | "$B.timer equals:" |

    # From OpenSpec: dialekt / Blocks that can't be read
    @task_18
    Scenario: Blocks that can't be read
      Given a specification: -> $S
        """
        scenarios: |
          Scenario: a YAML error, and two documents
            Given a lamp -> $A
            Then $A.label equals:
              ```
              Desk: by: the window
              ```
            And $A.timer equals:
              ```
              start: "18:00"
              ---
              end: "23:00"
              ```

          Scenario: a number that is none, and a key that isn't a text
            Given a lamp: -> $A
              ```
              timer:
                - .nan
              ```
            And a lamp: -> $B
              ```
              timer:
                - 18: 40
              ```
            Then $A isn't lit

          Scenario: a block or a table without a colon, and a colon without either
            Given a lamp -> $A
              ```
              label: Desk
              ```
            And a lamp -> $B
              | start |
              |-------|
            Then $C.label equals:
        """
      When $S is read
      Then $S.errors equals:
        | at                 | word | cause            |
        |--------------------|------|------------------|
        | "$A.label equals:" |      | unreadable block |
        | "$A.timer equals:" |      | unreadable block |
        | "a lamp: -> $A"    |      | unreadable block |
        | "a lamp: -> $B"    |      | unreadable block |
        | a lamp -> $A       |      | unreadable block |
        | a lamp -> $B       |      | unreadable block |
        | "$C.label equals:" |      | unreadable block |

    # From OpenSpec: dialekt / A sentence with a block is another sentence
    @task_24
    Scenario: A sentence with a block is another sentence
      Given a vocabulary: -> $V
        ```
        text: |
          language: signs
          version: v0
          about: Texts on a wall.
          kinds:
            - name: sign
              means: Something with a text on it.
              calls: add_sign()
          checks:
            - sentence: <sign> says <str>
              means: The text on it is this one.
              calls: says(sign, str)
            - sentence: <sign> shows
              takes: str
              means: The text on it is this one.
              calls: shows(sign, str)
        ```
      And a specification: -> $S
        """
        text: |
          Feature: signs
            Uses:
              signs v0

            Scenario: as the vocabulary has them
              Given a sign -> $A
              Then $A says "Open"
              And $A shows:
                ```
                Open
                ```

            Scenario: the other way round
              Given a sign -> $A
              Then $A shows "Open"
              And $A says:
                ```
                Open
                ```
        """
      When $S is read
      Then $S.errors equals:
        | at              | word | cause        |
        |-----------------|------|--------------|
        | $A shows "Open" | Open | unknown word |
        | "$A says:"      | ":"  | unknown word |

  Rule: A table under a step is a list
    Rows between `|` directly under a step SHALL be read as the YAML list that they stand for, and that list is the last
    value of the step. The first row has the names, and every other row is a mapping. An empty cell is YAML's null. A
    comment in a cell is refused, since YAML would drop it. A line of dashes under the names is allowed and adds
    nothing.

    # From OpenSpec: dialekt / The list that a table stands for
    @task_15
    Scenario: The list that a table stands for
      Given a specification: -> $S
        """
        scenarios: |
          Scenario: with a line of dashes
            Given a lamp: -> $A
              ```
              timer:
                - {start: "18:00", end: null, watts: 40}
                - {start: "23:00", end: "", watts: 0}
              ```
            Then $A.timer equals:
              | start | end | watts |
              |-------|-----|-------|
              | 18:00 |     | 40    |
              | 23:00 | ""  | 0     |

          Scenario: without it
            Given a lamp with {timer: [{start: 18:00}]} -> $A
            Then $A.timer equals:
              | start |
              | 18:00 |

          Scenario: names without rows
            Given a lamp with {timer: []} -> $A
            Then $A.timer equals:
              | start |
              |-------|
        """
      When $S is run
      Then $S passes

    # From OpenSpec: dialekt / Tables that can't be read
    @task_15
    Scenario: Tables that can't be read
      Given a specification: -> $S
        ```
        scenarios: |
          Background:
            Given a lamp -> $A

          Scenario: a YAML error
            Then $A.timer equals:
              | start |
              |-------|
              | a: b  |

          Scenario: one name twice
            Then $A.timer equals:
              | start | start |
              |-------|-------|
              | 18:00 | 23:00 |

          Scenario: a comment
            Then $A.timer equals:
              | start      |
              |------------|
              | at dusk #2 |
        ```
      When $S is read
      Then $S.errors equals:
        | at                 | word | cause            |
        |--------------------|------|------------------|
        | "$A.timer equals:" |      | unreadable block |
        | "$A.timer equals:" |      | unreadable block |
        | "$A.timer equals:" |      | unreadable block |

  Rule: A new thing's properties are a map
    A step SHALL give the properties of a thing that it introduces or looks for as a YAML map: on its line, as in `a
    lamp with {watts: 40}`, or as a block under it. Inside the braces a text needs no quotes, and a name without quotes
    can stand for a whole value. Any other `$` before a letter or a digit has to be in quotes there. In a block it is
    always text. A map that can't be read is an unreadable block, and a property that the kind doesn't have is an
    unknown word.

    # From OpenSpec: dialekt / On the line, in a block and held by a name
    @task_18
    Scenario: On the line, in a block and held by a name
      Given a specification: -> $S
        """
        scenarios: |
          Background:
            Given a lamp with {watts: 40, label: by the window} -> $A

          Scenario: a block
            Given a lamp: -> $B
              ```
              watts: 40
              label: by the window
              ```
            Then $B.watts equals $A.watts
            And $B.label equals $A.label

          Scenario: a name for a value
            When the label of $A is read -> $t
            And a lamp with {label: $t} -> $B
            Then $B.label equals "by the window"

          Scenario: a text that looks like a name
            Given a lamp with {label: "$t"} -> $B
            And a lamp: -> $C
              ```
              label: $t
              ```
            Then $B.label equals "$t"
            And $C.label equals "$t"

          Scenario: brackets and quotes in a text
            Given a lamp with {label: "a } b"} -> $B
            And a lamp with {label: the lamp's} -> $C
            Then $B.label equals "a } b"
            And $C.label equals "the lamp's"

          Scenario: days and times are texts
            Given a lamp with {label: 2026-11-08, timer: [09:30]} -> $B
            Then $B.label equals "2026-11-08"
            And $B.timer equals:
              ```
              - "09:30"
              ```

          Scenario: the thing that has them
            Given a room -> $R
            When $R gets a lamp with {watts: 60} -> $B
            Then $R has a lamp with {watts: 60} -> $C
            And $C.watts equals $B.watts
        """
      When $S is run
      Then $S passes

    # From OpenSpec: dialekt / Maps that don't fit
    @task_15
    Scenario: Maps that don't fit
      Given a specification: -> $S
        ```
        scenarios: |
          Scenario: one after the other
            Given a lamp with {colour: red}
            And a lamp with {label: Desk, left}
            And a lamp with {label: 40}
            And a lamp with {label: a: b}
            And a lamp with {watts: 40, watts: 60}
            And a lamp with {label: the label of $A}
            And a lamp with {timer: [$t]}
            And a lamp with watts 40
            And a lamp $A
            And a lamp with {label: $t}
            And a lamp:
              | label |
              | Desk  |
            Then 1 equals 1
        ```
      When $S is read
      Then $S.errors equals:
        | at                                     | word   | cause            |
        |----------------------------------------|--------|------------------|
        | "a lamp with {colour: red}"            | colour | unknown word     |
        | "a lamp with {label: Desk, left}"      | left   | unknown word     |
        | "a lamp with {label: 40}"              | "40"   | wrong kind       |
        | "a lamp with {label: a: b}"            |        | unreadable block |
        | "a lamp with {watts: 40, watts: 60}"   |        | unreadable block |
        | "a lamp with {label: the label of $A}" | $A     | unreadable block |
        | "a lamp with {timer: [$t]}"            | $t     | unreadable block |
        | a lamp with watts 40                   | watts  | unknown word     |
        | a lamp $A                              | $A     | unknown word     |
        | "a lamp with {label: $t}"              | $t     | unknown name     |
        | "a lamp:"                              |        | wrong kind       |

  Rule: A list can be empty
    `data v0` SHALL bring the check `<list:seq(any)> <is> empty`. A list is empty when it has no element. A null, a text
    and a map have no such answer.

    # From OpenSpec: dialekt / Lists with and without elements
    @task_19
    Scenario: Lists with and without elements
      Given a specification: -> $S
        ```
        scenarios: |
          Background:
            Given a lamp with {timer: []} -> $A
            And a lamp with {timer: [{at: 18:00, days: [], note: null}]} -> $B

          Scenario: no element
            Then $A.timer is empty

          Scenario: no element, in the opposite wording
            Then $A.timer isn't empty

          Scenario: an element
            Then $B.timer isn't empty
            And $B.timer[0].days is empty

          Scenario: an element that is null
            Given a lamp with {timer: [null]} -> $C
            Then $C.timer is empty

          Scenario: a null
            Then $B.timer[0].note is empty

          Scenario: a text
            Then $B.timer[0].at isn't empty
        ```
      When $S is run
      Then $S.results equals:
        | scenario                            | result                                                                     | at                           |
        |-------------------------------------|----------------------------------------------------------------------------|------------------------------|
        | no element                          | passes                                                                     |                              |
        | no element, in the opposite wording | isn't so                                                                   | $A.timer isn't empty         |
        | an element                          | passes                                                                     |                              |
        | an element that is null             | isn't so                                                                   | $C.timer is empty            |
        | a null                              | "couldn't be answered: $B.timer[0].note is a null, and a seq belongs here" | "$B.timer[0].note is empty"  |
        | a text                              | "couldn't be answered: $B.timer[0].at is a str, and a seq belongs here"    | "$B.timer[0].at isn't empty" |

    # From OpenSpec: dialekt / What can't be empty
    @task_19
    Scenario: What can't be empty
      Given a specification: -> $S
        ```
        scenarios: |
          Scenario: a thing and a text
            Given a lamp -> $A
            Then $A is empty
            And $A.label is empty
        ```
      When $S is read
      Then $S.errors equals:
        | at                | word     | cause      |
        |-------------------|----------|------------|
        | $A is empty       | $A       | wrong kind |
        | $A.label is empty | $A.label | wrong kind |

    # From OpenSpec: dialekt / A vocabulary with the same words
    @task_42
    Scenario: A vocabulary with the same words
      Given a vocabulary: -> $V
        ```
        text: |
          language: boxes
          version: v0
          about: Things to put things in.
          values:
            - name: is
              means: Whether it is so.
              choice: {is: true, isn't: false}
          kinds:
            - name: box
              means: Something to put things in.
              calls: add_box()
          checks:
            - sentence: <box> <is> empty
              means: Nothing is in it.
              calls: check_empty(box, is)
        ```
      And a specification: -> $S
        ```
        text: |
          Feature: boxes
            Uses:
              data v0
              boxes v0

            Scenario: a box
              Given a box -> $B
              Then $B is empty
        ```
      When $S is read
      Then $S.errors equals:
        | at      | word | cause |
        |---------|------|-------|
        | "Uses:" |      | clash |

  Rule: A text can come from a file
    `<-` with a path behind the colon of a step SHALL bring in the text of that file, in the place of a block. It is
    always a text, whatever the file is called, without the line break at its very end. The path stands in quotes and
    begins at the root of the repository, and a name for the result stands behind it. A file that can't be read is told
    before anything runs.

    @task_100
    Scenario: The same text in a file and in a block
      Given a folder: -> $F
        ```
        files:
          snippets/labels.txt: |
            Hall
              Desk
          snippets/lamp.yaml: |
            watts: 40
        ```
      And a specification: -> $S
        """
        scenarios: |
          Scenario: two lines
            Given a lamp: -> $A
              ```
              label: |
                Hall
                  Desk
              ```
            Then $A.label equals: <- "/snippets/labels.txt"

          Scenario: YAML is a text too
            Given a lamp with {label: "watts: 40"} -> $A
            When the label of $A is read
            Then $result equals: <- "/snippets/lamp.yaml"
        """
      When $S is run in $F
      Then $S.errors is empty
      And $S passes

    @task_100
    Scenario: Files that can't be brought in
      Given a folder: -> $F
        ```
        files:
          snippets/hall.txt: Hall
        ```
      And a specification: -> $S
        """
        scenarios: |
          Scenario: a file for each step
            Given a lamp with {label: Hall} -> $A
            Then $A.label equals: <- "/snippets/none.txt"
            And $A.label equals: <- "/../hall.txt"
            And $A.label equals <- "/snippets/hall.txt"
            And $A.label equals: <- "/snippets/hall.txt"
              ```
              Hall
              ```
            When a lamp: <- "/snippets/hall.txt"
            And a lamp: -> $B <- "/snippets/hall.txt"
        """
      When $S is read in $F
      Then $S.errors equals:
        | at                                            | word               | cause            |
        |-----------------------------------------------|--------------------|------------------|
        | '$A.label equals: <- "/snippets/none.txt"'    | /snippets/none.txt | unreadable block |
        | '$A.label equals: <- "/../hall.txt"'          | <-                 | unreadable block |
        | '$A.label equals <- "/snippets/hall.txt"'     | <-                 | unreadable block |
        | '$A.label equals: <- "/snippets/hall.txt"'    |                    | unreadable block |
        | 'a lamp: <- "/snippets/hall.txt"'             |                    | wrong kind       |
        | 'a lamp: -> $B <- "/snippets/hall.txt"'       | <-                 | unreadable block |
