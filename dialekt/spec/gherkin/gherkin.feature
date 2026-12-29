Feature: gherkin
  Says which part of Gherkin this parser reads, what it makes of it, and what it tells about a line that it can't read.
  Gherkin is the format of Cucumber's feature files. What such a file means, and running it, is up to the caller.

  Rule: A feature is read into its scenarios and steps
    The parser SHALL read a text with one feature: its scenarios, and rules with scenarios of their own. The feature and
    each rule can have one background, above the scenarios. Free text can stand under a feature or a rule, and is left
    to the caller. Every scenario and step has its line and its text. Empty lines and comments mean nothing.

    # From OpenSpec: gherkin / A feature with a background and a rule
    @task_2
    Scenario: A feature with a background and a rule
      When this text is read:
        ```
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
      Then outside the rules there is the background step "a room" on line 5, and the scenario "a dark room" on line 7 with the step "the room is dark" on line 9
      And the rule has the background step "a lamp" on line 14, and the scenario "a lit room" on line 16 with the steps "the lamp is switched on" and "the room is lit"
      And the first line that isn't the feature or its free text is line 4

  Rule: And goes on with the keyword above it
    A step SHALL begin with Given, When, Then, And or But. "And" and "But" stand for the keyword of the step above in
    the same scenario or background. The first step there counts as Given if it begins with one of those two.

    # From OpenSpec: gherkin / What And and But stand for
    @task_2
    Scenario: What And and But stand for
      When a scenario has steps that begin with Given, And, When, Then, But and And
      Then their keywords are Given, Given, When, Then, Then and Then

  Rule: A step can have a block or a table under it
    A step SHALL be able to have a block of text between lines of `"""` or of three backticks, or a table with rows
    between `|`. A block loses as many spaces at the start of each line as stand before its first mark. The spaces
    around a cell go, and in it `\|` is a bar, `\n` a new line and `\\` a backslash. All rows of a table have as many
    cells as its first.

    # From OpenSpec: gherkin / A block keeps its own spaces
    @task_2
    Scenario: A block keeps its own spaces
      When this text is read:
        ```
        Feature: signs
          Scenario: a sign
            Given a sign that says:
              """
              Open
                from nine

              # to five
              """
        ```
      Then the step has a block with the four lines `Open`, `  from nine`, an empty one and `# to five`

    # From OpenSpec: gherkin / What a cell can hold
    @task_2
    Scenario: What a cell can hold
      When a step has a table with the row `| a \| b | \\ | two\nlines |  |`
      Then the row has four cells: `a | b`, one backslash, two lines, and an empty text

  Rule: Every line that can't be read is told
    The parser SHALL give either a feature or a list of mistakes, never both. It goes on after a mistake, and tells
    every line that isn't what belongs in its place, with the line's number and the reason. It stops only at a block
    that doesn't end, and where something else stands before the feature, since nothing after that can be told apart.

    # From OpenSpec: gherkin / Two misspelled keywords and a short row
    @task_2
    Scenario: Two misspelled keywords and a short row
      When this text is read:
        ```
        Feature: lamps
          Scenario: a lamp
            Givn a lamp
            When the lamp gets these times:
              | from  | to    |
              | 18:00 |
            Thn the lamp is lit
        ```
      Then the mistakes are on the lines 3, 6 and 7, and the one on line 6 says that the row has too few cells

    # From OpenSpec: gherkin / Lines in the wrong place
    @task_2
    Scenario: Lines in the wrong place
      When features are read that each have one of these mistakes
      Then each is told on the line in the table:
        | The mistake                                            | The line that is told    |
        |--------------------------------------------------------|--------------------------|
        | free text under a scenario                             | the text                 |
        | a second feature                                       | its heading              |
        | a background below a scenario                          | its heading              |
        | a table without a step above it                        | its first row            |
        | a second block under one step                          | its first mark           |
        | a table under a step that has a block, or the reverse  | what stands lower        |
        | a row that doesn't end with a bar                      | the row                  |
        | a block that doesn't end                               | its first mark           |
        | a scenario, but no feature above it                    | the scenario's heading   |

    # From OpenSpec: gherkin / A text without a feature
    @task_2
    Scenario: A text without a feature
      When an empty text is read, and one with only a comment
      Then each has one mistake, on line 1

  @task_55
  Rule: What isn't covered is refused by name
    The parser SHALL refuse the parts of Gherkin that it doesn't cover, wherever they stand, also in free text. The
    mistake says which part it is. Those parts are scenario outlines and their examples, steps that begin with `*`,
    other words for Feature and Scenario, a media type on a block, and every language but English.

    # From OpenSpec: gherkin / English is named
    @task_2
    Scenario: English is named
      When a feature begins with the line `# language: en`
      Then it is read as it is without that line

    @task_55
    Scenario: An outline and another language
      When this text is read:
        ```
        # language: no
        Feature: lamps
          @slow
          Scenario Outline: some lamps
            * a lamp of <watts> watts
            Examples:
              | watts |
        ```
      Then there are mistakes on the lines 1, 4, 5 and 6 that name the language, the outline, the `*` and the examples

  Rule: Nothing is read in another way than Cucumber reads it
    For every one of Cucumber's own test files, the parser SHALL either find the same backgrounds, rules, scenarios,
    steps, blocks and tables as Cucumber does, on the same lines, or refuse the file. It refuses all those that Cucumber
    refuses.

    # From OpenSpec: gherkin / Cucumber's good files
    @task_2
    Scenario: Cucumber's good files
      When each file in Cucumber's folder `good` is read
      Then what comes out is what the file beside it says, or the file is refused
      And these 13 are read: `background`, `datatables`, `datatables_with_new_lines`, `escaped_pipes`, `incomplete_feature_1`, `incomplete_feature_2`, `language`, `minimal`, `minimal.crlf`, `rule_without_name_and_description`, `trim_space`, `trim_tab` and `very_long`

    # From OpenSpec: gherkin / Cucumber's bad files
    @task_2
    Scenario: Cucumber's bad files
      When each file in Cucumber's folder `bad` is read
      Then every one is refused

  @task_55
  Rule: A tag counts for everything under it
    The parser SHALL read tags above a feature, a rule or a scenario, on one line or several. A tag is `@` and a word. A
    scenario has the tags of its feature and its rule, and its own. What a tag means is up to the caller. A tag with a
    space in it is a mistake, and so is one above anything else.

    @task_55
    Scenario: Tags on a feature, a rule and a scenario
      When this text is read:
        ```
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
      Then the scenario "a dark lamp" has the tags home, task_7, slow and indoors
      And the scenario "a lit lamp" has the tags home and new
      And the scenario "a lamp that is lit for a year" has the tags home, new and slow

    @task_55
    Scenario: Tags that can't be read
      When features are read that each have one of these mistakes
      Then each has one mistake, on the line of the tag:
        | The mistake                              |
        |------------------------------------------|
        | a tag with a space in it                 |
        | an `@` without a word                    |
        | a tag above a background                 |
        | a tag above a step                       |
        | a tag above free text                    |
        | a tag with nothing below it              |
