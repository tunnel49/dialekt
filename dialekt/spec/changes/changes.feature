Feature: changes
  Says how a Task shows what it changes in a specification, and how dialekt puts that change into the specification
  before the work on the Task begins. The scenarios are written in dialekt.

  The change is written like the specification, with a mark in front of a rule or a scenario: `+` for a new one, `~` for
  one that replaces the one with the same name, and `x` for one that goes away. A feature can have a mark too: `+` for
  a whole new specification, and `~` for another top, which is all that stands above the first rule and the first
  scenario. The marks stand only in a change, and never in a specification.

  A change always gives the text of the specification afterwards and the errors in the change. With an error, the text
  is the original one. Each error says at which line of the change it is, and one of these causes:

  - already there: something with a `+` is in the specification already.
  - not there: the specification doesn't have what is replaced, taken away or only named.
  - no mark: a scenario in the change has none.
  - taken name: the change or the specification has the same name twice in one place.
  - stray line: a line that isn't what belongs in its place.

  Uses:
    /dialekt/dsl/data.yaml
    /dialekt/dsl/changes.yaml

  Rule: The vocabulary of changes
    The scenarios of this specification SHALL use one vocabulary beside the one for data. A specification in them is
    only a text, and nothing in it runs. A change always gives two things: the text of the specification afterwards, and
    the errors in the change, each with its line.

    # From OpenSpec: changes-in-a-task / The vocabulary that these scenarios are written in
    @task_99
    Scenario: The vocabulary that these scenarios are written in
      When the vocabulary "changes v0" is read
      Then $result equals:
        ```
        |
          language: changes
          version: v0
          about: What a Task changes in a specification. A specification and a change are texts here, and nobody runs them.
          values:
            - name: error
              means: The line of the change that is wrong, and the cause.
              fields: {at: str, cause: str}
            - name: outcome
              means: The specification afterwards, and the errors in the change. With an error, the text is the original one.
              fields: {text: str, errors: seq(error)}
          actions:
            - sentence: this specification
              takes: str
              gives: str
              means: Gives the text as it stands there.
              calls: same(str)
            - sentence: there is no specification yet
              gives: str
              means: Gives an empty text.
              calls: nothing()
            - sentence: <specification:str> is changed by
              takes: change:str
              gives: outcome
              means: The change is put into the specification, unless there is an error in it.
              calls: change(specification, change)
            - sentence: the vocabulary <str> is read
              gives: str
              means: Gives the text of its file, without the line break at the end.
              calls: read_page(str)
        ```

  Rule: A mark says what happens to a rule or a scenario
    A change SHALL be a feature with the name of the one it changes. In it, `+` adds a rule or a scenario, `~` replaces
    the one with the same name, and `x`, with only the name, takes it away. Every scenario has a mark. A rule without
    one only says where its scenarios belong. A rule with `~` gets a new text of its own, and its scenarios follow their
    own marks. A rule that goes away takes its scenarios with it.

    # From OpenSpec: changes-in-a-task / One of each
    @task_29
    Scenario: One of each
      Given this specification:
        ```
        |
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
        ```
      When $result is changed by:
        ```
        |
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
        ```
      Then $result.text equals:
        ```
        |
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
        ```
      And $result.errors is empty

    # From OpenSpec: changes-in-a-task / One rule goes away, and another gets a new text
    @task_29
    Scenario: One rule goes away, and another gets a new text
      Given this specification:
        ```
        |
          Feature: lamps

            Rule: A lamp has a label
              The label is a text.

              Scenario: the label it was given
                Given a lamp with {label: hall} -> $A
                Then $A.label equals "hall"

            Rule: A lamp has a price

              Scenario: the price it was given
                Given a lamp with {price: 9} -> $A
                Then $A.price equals 9
        ```
      When $result is changed by:
        ```
        |
          Feature: lamps

            ~ Rule: A lamp has a label
              The label is a text, and never empty.

            x Rule: A lamp has a price
        ```
      Then $result.text equals:
        ```
        |
          Feature: lamps

            Rule: A lamp has a label
              The label is a text, and never empty.

              Scenario: the label it was given
                Given a lamp with {label: hall} -> $A
                Then $A.label equals "hall"
        ```
      And $result.errors is empty

  @task_55
  Rule: What a change doesn't mention stays as it was
    A change SHALL leave everything that it doesn't mention as it was, down to the spaces and the comments. Comments and
    tags right above a rule or a scenario belong to it. A new scenario comes last in its rule, and a new rule last in the
    specification, with one empty line above it. What is new or replaced is indented like the specification, however the
    change is indented.

    # From OpenSpec: changes-in-a-task / Comments, spaces and another indentation
    @task_29
    Scenario: Comments, spaces and another indentation
      Given this specification:
        ```
        |
          # Kept by the lighting team.
          Feature: lamps

              Rule:   A lamp has a label

                  # The usual case.
                  Scenario: the label it was given
                      Given a lamp with {label:   hall} -> $A
                      Then $A.label equals "hall"


              Rule: A lamp has a price

                  Scenario: the price it was given
                      Given a lamp with {price: 9} -> $A
                      Then $A.price equals 9
        ```
      When $result is changed by:
        ```
        |
          Feature: lamps
            Rule: A lamp has a label
              # Nobody has to give one.
              + Scenario: no label
                Given a lamp with:
                  """
                  watts: 40
                  """
                Then $result.label equals ""
        ```
      Then $result.text equals:
        ```
        |
          # Kept by the lighting team.
          Feature: lamps

              Rule:   A lamp has a label

                  # The usual case.
                  Scenario: the label it was given
                      Given a lamp with {label:   hall} -> $A
                      Then $A.label equals "hall"

                  # Nobody has to give one.
                  Scenario: no label
                    Given a lamp with:
                      """
                      watts: 40
                      """
                    Then $result.label equals ""


              Rule: A lamp has a price

                  Scenario: the price it was given
                      Given a lamp with {price: 9} -> $A
                      Then $A.price equals 9
        ```
      And $result.errors is empty

    @task_55
    Scenario: A tag goes with its scenario
      Given this specification:
        ```
        |
          Feature: lamps

            Scenario: a new lamp
              Given a lamp -> $A
              Then $A isn't lit

            @slow
            Scenario: two lamps
              Given a lamp -> $A
              And a lamp -> $B
              Then $B isn't lit
        ```
      When $result is changed by:
        ```
        |
          Feature: lamps

            @task_7
            ~ Scenario: a new lamp
              Given a lamp with {watts: 40} -> $A
              Then $A isn't lit

            x Scenario: two lamps
        ```
      Then $result.text equals:
        ```
        |
          Feature: lamps

            @task_7
            Scenario: a new lamp
              Given a lamp with {watts: 40} -> $A
              Then $A isn't lit
        ```
      And $result.errors is empty

  Rule: A change that doesn't fit changes nothing
    A change with an error in it SHALL leave the specification as it was, and nothing of the change is put in. Every
    error is told: each mark that doesn't fit the specification, and each line that a change can't hold. A feature, a
    rule or a scenario can have a mark, and nothing else can. What stands above the scenarios, such as the list of
    vocabularies, can be repeated from the specification, but it changes only under a feature with a mark.

    # From OpenSpec: changes-in-a-task / Marks that don't fit
    @task_29
    Scenario: Marks that don't fit
      Given this specification: -> $original
        ```
        |
          Feature: lamps

            Rule: A lamp has a label

              Scenario: the label it was given
                Given a lamp with {label: hall} -> $A
                Then $A.label equals "hall"

              Scenario: no label
                Given a lamp -> $A
                Then $A.label equals ""

            Rule: A lamp has a price

              Scenario: the price it was given
                Given a lamp with {price: 9} -> $A
                Then $A.price equals 9
        ```
      When $original is changed by:
        ```
        |
          Feature: lamps

            Rule: A lamp has a label

              Scenario: the label it was given

              + Scenario: no label

              ~ Scenario: a long label

              x Scenario: a short label

              + Scenario: two labels

              + Scenario: two labels

            + Rule: A lamp has a price

            x Rule: A lamp has a colour

            Rule: A lamp has a room
        ```
      Then $result.text equals $original
      And $result.errors equals:
        ```
        - {at: "Scenario: the label it was given", cause: no mark}
        - {at: "+ Scenario: no label", cause: already there}
        - {at: "~ Scenario: a long label", cause: not there}
        - {at: "x Scenario: a short label", cause: not there}
        - {at: "+ Scenario: two labels", cause: taken name}
        - {at: "+ Rule: A lamp has a price", cause: already there}
        - {at: "x Rule: A lamp has a colour", cause: not there}
        - {at: "Rule: A lamp has a room", cause: not there}
        ```

    # From OpenSpec: changes-in-a-task / Lines that a change can't hold
    @task_29
    Scenario: Lines that a change can't hold
      Given this specification: -> $original
        ```
        |
          Feature: lamps
            Uses:
              lamps v0

            Rule: A lamp has a label

              Scenario: the label it was given
                Given a lamp with {label: hall} -> $A
                Then $A.label equals "hall"
        ```
      When $original is changed by:
        ```
        |
          Feature: lamps
            Uses:
              lamps v0
              rooms v0

            Rule: A lamp has a label
              The label is a text.

              x Scenario: the label it was given
                Given a lamp with {label: hall} -> $A
        ```
      Then $result.text equals $original
      And $result.errors equals:
        | at                                        | cause      |
        | "rooms v0"                                | not there  |
        | "The label is a text."                    | not there  |
        | "Given a lamp with {label: hall} -> $A"   | stray line |

    # From OpenSpec: changes-in-a-task / Another specification
    @task_29
    Scenario: Another specification
      Given this specification: -> $original
        ```
        |
          Feature: lamps

            Scenario: a new lamp
              Given a lamp -> $A
              Then $A isn't lit
        ```
      When $original is changed by:
        ```
        |
          Feature: rooms

            x Scenario: a new lamp
        ```
      Then $result.text equals $original
      And $result.errors equals:
        | at               | cause     |
        | "Feature: rooms" | not there |

  Rule: A change can bring a new specification
    A feature with a `+` SHALL be a new specification, where there is none yet. All that stands under it is new, so no
    rule and no scenario in it has a mark. The new text is what the change says, without the `+`.

    @task_69
    Scenario: A new specification
      Given there is no specification yet
      When $result is changed by:
        ```
        |
          # Asked for by the caretakers.
          + Feature: rooms
            Uses:
              rooms v0

            Rule: A room is dark until it has a lamp

              Scenario: an empty room
                Given a room
                Then $result isn't lit
        ```
      Then $result.text equals:
        ```
        |
          # Asked for by the caretakers.
          Feature: rooms
            Uses:
              rooms v0

            Rule: A room is dark until it has a lamp

              Scenario: an empty room
                Given a room
                Then $result isn't lit
        ```
      And $result.errors is empty

    @task_69
    Scenario: A new specification that is there already
      Given this specification: -> $original
        ```
        |
          Feature: rooms

            Scenario: an empty room
              Given a room
              Then $result isn't lit
        ```
      When $original is changed by:
        ```
        |
          + Feature: rooms

            Scenario: another room
              Given a room
              Then $result isn't lit
        ```
      Then $result.text equals $original
      And $result.errors equals:
        | at                 | cause         |
        | "+ Feature: rooms" | already there |

    @task_69
    Scenario: A mark in a new specification
      Given there is no specification yet
      When $result is changed by:
        ```
        |
          + Feature: rooms

            + Scenario: an empty room
              Given a room
              Then $result isn't lit
        ```
      Then $result.text equals ""
      And $result.errors equals:
        | at                          | cause      |
        | "+ Scenario: an empty room" | stray line |

  Rule: The top of a specification is replaced as a whole
    A feature with a `~` SHALL replace all that stands above the first rule and the first scenario: what the
    specification is about, its vocabularies and its background. Its rules and scenarios follow their own marks.

    @task_91
    Scenario: Another vocabulary
      Given this specification:
        ```
        |
          Feature: lamps
            Uses:
              lamps v0

            Scenario: a new lamp
              Given a lamp
              Then $result isn't lit
        ```
      When $result is changed by:
        ```
        |
          ~ Feature: lamps
            Uses:
              lamps v0
              rooms v0
        ```
      Then $result.text equals:
        ```
        |
          Feature: lamps
            Uses:
              lamps v0
              rooms v0

            Scenario: a new lamp
              Given a lamp
              Then $result isn't lit
        ```
      And $result.errors is empty
