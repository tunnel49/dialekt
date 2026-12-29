Feature: gherkin
  Says which part of Gherkin this parser reads, what it makes of it, and what it tells about a line that it can't read.
  Gherkin is the format of Cucumber's feature files. What such a file means, and running it, is up to the caller.

  Uses:
    /dialekt/dsl/data.yaml
    /dialekt/dsl/gherkin.yaml

  Rule: A feature is read into its scenarios and steps
    The parser SHALL read a text with one feature: its scenarios, and rules with scenarios of their own. The feature and
    each rule can have one background, above the scenarios. Free text can stand under a feature or a rule, and is left
    to the caller. Every scenario and step has its line and its text. Empty lines and comments mean nothing.

    # From OpenSpec: gherkin / A feature with a background and a rule
    @task_2
    Scenario: A feature with a background and a rule
      When this text is read: -> $f
        ```
        |
          Feature: lamps
            Lamps give light.

            Background:
              Given a room

            Scenario: a dark room
              # nobody is home
              Then the room is dark

            Rule: a lamp gives light

              Background:
                Given a lamp

              Scenario: a lit room
                When the lamp is switched on
                Then the room is lit
        ```
      Then $f.scenarios equals:
        | line | rule | name        | tags |
        |------|------|-------------|------|
        | 7    |      | a dark room | []   |
        | 16   | 1    | a lit room  | []   |
      And $f.steps equals:
        | line | of          | keyword | text                    |
        |------|-------------|---------|-------------------------|
        | 5    | background  | Given   | a room                  |
        | 9    | a dark room | Then    | the room is dark        |
        | 14   | background  | Given   | a lamp                  |
        | 17   | a lit room  | When    | the lamp is switched on |
        | 18   | a lit room  | Then    | the room is lit         |
      And $f.first equals 4

  Rule: And goes on with the keyword above it
    A step SHALL begin with Given, When, Then, And or But. "And" and "But" stand for the keyword of the step above in
    the same scenario or background. The first step there counts as Given if it begins with one of those two.

    # From OpenSpec: gherkin / What And and But stand for
    @task_2
    Scenario: What And and But stand for
      When this text is read: -> $f
        ```
        |
          Feature: lamps
            Scenario: a lamp
              Given a
              And b
              When c
              Then d
              But e
              And f
            Scenario: another lamp
              And g
        ```
      Then $f.steps equals:
        | line | of           | keyword | text |
        |------|--------------|---------|------|
        | 3    | a lamp       | Given   | a    |
        | 4    | a lamp       | Given   | b    |
        | 5    | a lamp       | When    | c    |
        | 6    | a lamp       | Then    | d    |
        | 7    | a lamp       | Then    | e    |
        | 8    | a lamp       | Then    | f    |
        | 10   | another lamp | Given   | g    |

  Rule: A step can have a block or a table under it
    A step SHALL be able to have a block of text between lines of `"""` or of three backticks, or a table with rows
    between `|`. A block loses as many spaces at the start of each line as stand before its first mark. The spaces
    around a cell go, and in it `\|` is a bar, `\n` a new line and `\\` a backslash. All rows of a table have as many
    cells as its first.

    # From OpenSpec: gherkin / A block keeps its own spaces
    @task_2
    Scenario: A block keeps its own spaces
      When this text is read: -> $f
        ```
        |
          Feature: signs
            Scenario: a sign
              Given a sign that says:
                """
                Open
                  from nine

                # to five
                """
        ```
      Then $f.blocks[0] equals "Open\n  from nine\n\n# to five"

    # From OpenSpec: gherkin / What a cell can hold
    @task_2
    Scenario: What a cell can hold
      When this text is read: -> $f
        ```
        |
          Feature: signs
            Scenario: a sign
              Given a sign that says:
                | a \| b | \\ | two\nlines |  |
        ```
      Then $f.tables[0] equals:
        ```
        - ["a | b", "\\", "two\nlines", ""]
        ```

  Rule: Every line that can't be read is told
    The parser SHALL give either a feature or a list of mistakes, never both. It goes on after a mistake, and tells
    every line that isn't what belongs in its place, with the line's number and the reason. It stops only at a block
    that doesn't end, and where something else stands before the feature, since nothing after that can be told apart.

    # From OpenSpec: gherkin / Two misspelled keywords and a short row
    @task_2
    Scenario: Two misspelled keywords and a short row
      When this text is read: -> $f
        ```
        |
          Feature: lamps
            Scenario: a lamp
              Givn a lamp
              When the lamp gets these times:
                | from  | to    |
                | 18:00 |
              Thn the lamp is lit
        ```
      Then $f.wrong_lines equals:
        ```
        [3, 6, 7]
        ```
      And line 6 of $f is refused because of "too few cells"

    # From OpenSpec: gherkin / Lines in the wrong place
    @task_2
    Scenario: Lines in the wrong place
      When each of these texts is read: -> $lines
        ```
        free text under a scenario: |
          Feature: x
            Scenario: y
              text
        a second feature: |
          Feature: x
            Scenario: y
              Given a
          Feature: z
        a background below a scenario: |
          Feature: x
            Scenario: y
              Given a
            Background:
              Given b
        a table without a step above it: |
          Feature: x
            Scenario: y
              | a |
        a second block under one step: |
          Feature: x
            Scenario: y
              Given a:
                """
                b
                """
                """
                c
                """
        a table under a step that has a block: |
          Feature: x
            Scenario: y
              Given a:
                """
                b
                """
                | c |
        a block under a step that has a table: |
          Feature: x
            Scenario: y
              Given a:
                | b |
                """
                c
                """
        a row that doesn't end with a bar: |
          Feature: x
            Scenario: y
              Given a:
                | b |
                | c
        a block that doesn't end: |
          Feature: x
            Scenario: y
              Given a:
                """
                b
        a scenario without a feature above it: |
          Scenario: y
            Given a
        ```
      Then $lines equals:
        ```
        free text under a scenario: [3]
        a second feature: [4]
        a background below a scenario: [4]
        a table without a step above it: [3]
        a second block under one step: [7]
        a table under a step that has a block: [7]
        a block under a step that has a table: [5]
        a row that doesn't end with a bar: [5]
        a block that doesn't end: [4]
        a scenario without a feature above it: [1]
        ```

    # From OpenSpec: gherkin / A text without a feature
    @task_2
    Scenario: A text without a feature
      When each of these texts is read: -> $lines
        ```
        an empty text: ""
        only a comment: "# nothing here"
        ```
      Then $lines equals:
        ```
        an empty text: [1]
        only a comment: [1]
        ```

  @task_55
  Rule: What isn't covered is refused by name
    The parser SHALL refuse the parts of Gherkin that it doesn't cover, wherever they stand, also in free text. The
    mistake says which part it is. Those parts are scenario outlines and their examples, steps that begin with `*`,
    other words for Feature and Scenario, a media type on a block, and every language but English.

    # From OpenSpec: gherkin / English is named
    @task_2
    Scenario: English is named
      When this text is read: -> $f
        ```
        |
          # language: en
          Feature: lamps
            Scenario: a lamp
              Given a lamp
        ```
      Then $f.steps equals:
        | line | of     | keyword | text   |
        |------|--------|---------|--------|
        | 4    | a lamp | Given   | a lamp |

    @task_55
    Scenario: An outline and another language
      When this text is read: -> $f
        ```
        |
          # language: no
          Feature: lamps
            @slow
            Scenario Outline: some lamps
              * a lamp of <watts> watts
              Examples:
                | watts |
        ```
      Then $f.wrong_lines equals:
        ```
        [1, 4, 5, 6]
        ```
      And line 1 of $f is refused because of "language"
      And line 4 of $f is refused because of "outline"
      And line 5 of $f is refused because of "*"
      And line 6 of $f is refused because of "examples"

  Rule: Nothing is read in another way than Cucumber reads it
    For every one of Cucumber's own test files, the parser SHALL either find the same backgrounds, rules, scenarios,
    steps, blocks and tables as Cucumber does, on the same lines, or refuse the file. It refuses all those that Cucumber
    refuses.

    # From OpenSpec: gherkin / Cucumber's good files
    @task_2
    Scenario: Cucumber's good files
      When every file in "crates/gherkin/tests/cucumber/good" is read -> $files
      Then $files.different is empty
      And $files.same equals:
        ```
        - background
        - datatables
        - datatables_with_new_lines
        - escaped_pipes
        - incomplete_feature_1
        - incomplete_feature_2
        - language
        - minimal
        - minimal.crlf
        - rule_without_name_and_description
        - trim_space
        - trim_tab
        - very_long
        ```

    # From OpenSpec: gherkin / Cucumber's bad files
    @task_2
    Scenario: Cucumber's bad files
      When every file in "crates/gherkin/tests/cucumber/bad" is read -> $files
      Then $files.same is empty
      And $files.different is empty
      And $files.refused isn't empty

  @task_55
  Rule: A tag counts for everything under it
    The parser SHALL read tags above a feature, a rule or a scenario, on one line or several. A tag is `@` and a word. A
    scenario has the tags of its feature and its rule, and its own. What a tag means is up to the caller. A tag with a
    space in it is a mistake, and so is one above anything else.

    @task_55
    Scenario: Tags on a feature, a rule and a scenario
      When this text is read: -> $f
        ```
        |
          @home
          Feature: lamps
            @task_7 @slow
            # the first one
            @indoors
            Scenario: a dark lamp
              Then the lamp is dark

            @new
            Rule: a lamp gives light

              Scenario: a lit lamp
                Then the lamp is lit

              @slow
              Scenario: a lamp that is lit for a year
                Then the lamp is lit
        ```
      Then $f.scenarios equals:
        | line | rule | name                          | tags                          |
        |------|------|-------------------------------|-------------------------------|
        | 6    |      | a dark lamp                   | [home, task_7, slow, indoors] |
        | 12   | 1    | a lit lamp                    | [home, new]                   |
        | 16   | 1    | a lamp that is lit for a year | [home, new, slow]             |

    @task_55
    Scenario: Tags that can't be read
      When each of these texts is read: -> $lines
        ```
        a tag with a space in it: |
          Feature: x
            @a tag
            Scenario: y
        a sign without a word: |
          Feature: x
            @
            Scenario: y
        a tag above a background: |
          Feature: x
            @a
            Background:
              Given b
            Scenario: y
        a tag above a step: |
          Feature: x
            Scenario: y
              @a
              Given b
        a tag above free text: |
          Feature: x
            @a
            text
            Scenario: y
        a tag with nothing below it: |
          Feature: x
            Scenario: y
              @a
        ```
      Then $lines equals:
        ```
        a tag with a space in it: [2]
        a sign without a word: [2]
        a tag above a background: [2]
        a tag above a step: [3]
        a tag above free text: [2]
        a tag with nothing below it: [3]
        ```
