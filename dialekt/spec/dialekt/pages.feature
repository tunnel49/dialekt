Feature: pages
  Says what a language's page holds, and when it has a flaw. What all these features share is in [README.md](README.md).

  Uses:
    /dialekt/dsl/data.yaml
    /dialekt/dsl/dialekt.yaml

  Rule: A domain brings a vocabulary
    A domain SHALL bring a vocabulary as a page in YAML: `language`, `version`, `about`, and lists of `values`, `kinds`,
    `actions` and `checks`. A value or a kind has a `name`, and a kind has `fields`. An action or a check has a
    `sentence`. In it, `<lamp>` points at a thing, `<new lamp>` introduces one, and `<is>` can stand for "is" and
    "isn't". `takes` says what stands under the step, and `gives` what an action gives. A kind that is brought twice, or
    used and not brought, is refused.

    # From OpenSpec: dialekt / The vocabularies that the examples use
    @task_99
    Scenario: The vocabularies that the examples use
      When the vocabulary "lamps v0" is read -> $l
      Then $l equals:
        ```
        |
          language: lamps
          version: v0
          about: Lamps that can be switched on.
          values:
            - name: is
              means: Whether it is so.
              choice: {is: true, isn't: false}
          kinds:
            - name: lamp
              means: Something that shines when it is switched on.
              fields: {watts: number, label: str, timer: seq(any)}
              calls: add_lamp(watts, label, timer)
              reads: read_lamp(lamp, field)
          actions:
            - sentence: <lamp> is switched on
              means: It is lit from then on.
              calls: switch_on(lamp)
            - sentence: <lamp> gets lost
              means: It can't be asked or switched on any more.
              calls: lose(lamp)
            - sentence: the label of <lamp> is read
              gives: str
              means: Gives the text on it.
              calls: read_label(lamp)
          checks:
            - sentence: <lamp> <is> lit
              means: It has been switched on.
              calls: check_lit(lamp, is)
        ```
      When the vocabulary "rooms v0" is read -> $r
      Then $r equals:
        ```
        |
          language: rooms
          version: v0
          about: Rooms and the lamps in them.
          values:
            - name: has
              means: Whether it is there.
              choice: {has: true, doesn't have: false}
          kinds:
            - name: room
              means: A place that has the lamps it got.
              fields: {label: str}
              calls: add_room(label)
              reads: read_room(room, field)
          actions:
            - sentence: <room> gets <new lamp>
              means: The lamp is in the room from then on.
              calls: put_lamp(room, lamp)
          checks:
            - sentence: <room> <has> <new lamp>
              means: The room got a lamp with these properties.
              calls: find_lamps(room, lamp)
        ```
      When the vocabulary "stage v0" is read -> $s
      Then $s equals:
        ```
        |
          language: stage
          version: v0
          about: Coloured lamps on a stage.
          values:
            - name: is
              means: Whether it is so.
              choice: {is: true, isn't: false}
          kinds:
            - name: lamp
              means: Something that shines when it is switched on.
              fields: {colour: str, spot: map(any)}
              calls: add_lamp(colour, spot)
              reads: read_lamp(lamp, field)
            - name: rig
              means: What a lamp hangs from.
              fields: {front: lamp}
              calls: add_rig(front)
              reads: read_rig(rig, field)
          actions:
            - sentence: <lamp> is switched on
              means: It is lit from then on.
              calls: switch_on(lamp)
          checks:
            - sentence: <lamp> <is> lit
              means: It has been switched on.
              calls: check_lit(lamp, is)
        ```
      When the vocabulary "data v0" is read -> $d
      Then $d equals:
        ```
        |
          language: data
          version: v0
          about: Values, and how they compare.
          values:
            - name: equals
              means: Whether they are the same.
              choice: {equals: true, doesn't equal: false}
            - name: is
              means: Whether it is so.
              choice: {is: true, isn't: false}
          checks:
            - sentence: <one:value> <equals> <other:value>
              means: Both are the same, piece by piece.
              calls: compare(one, other, equals)
            - sentence: <one:value> <equals>
              takes: other:value
              means: Both are the same, piece by piece.
              calls: compare(one, other, equals)
            - sentence: <list:seq(any)> <is> empty
              means: It has no element.
              calls: check_empty(list, is)
        ```

    # From OpenSpec: dialekt / The vocabulary that these scenarios are written in
    # From OpenSpec: changes-in-a-task / The vocabulary that these scenarios are written in
    # From OpenSpec: dialekt-http / The vocabulary that these scenarios are written in
    @task_109
    Scenario: The vocabulary that these scenarios are written in
      When the vocabulary "dialekt v0" is read -> $v
      Then $v equals:
        ```
        |
          language: dialekt
          version: v0
          about: What dialekt does with specifications, with changes to them, and with programs in other languages.
          values:
            - name: root
              means: The folder where paths begin, or the reason why there is none.
              fields: {path: str, reason: str}
            - name: error
              means: The step or the line that is wrong, by its text or its number, the word where it went wrong, and the cause.
              fields: {at: str, line: int, word: str, cause: str}
            - name: result
              means: What came of a scenario, and the step where it stopped if it didn't pass.
              fields: {scenario: str, result: str, at: str}
            - name: shown
              means: The values in a check that isn't so, each by its name in the step.
              type: map(any)
            - name: flaw
              means: The place on a page that is wrong, the word there, and what is wrong with it.
              fields: {at: str, word: str, flaw: str}
            - name: page
              means: A language file, of which only the entries are given.
              fields: {entries: str}
            - name: outcome
              means: What a change makes of a specification or of files, and its errors. With an error, both are as they were.
              fields: {text: str, files: map(str), errors: seq(error)}
            - name: scenario
              means: The line of its heading, the number of its rule if it stands in one, its name and its tags.
              fields: {line: int, rule: int, name: str, tags: seq(str)}
            - name: step
              means: Its line, the name of its scenario or "background", its keyword and its text.
              fields: {line: int, of: str, keyword: str, text: str}
            - name: row
              means: The cells of one row, from the left.
              type: seq(str)
            - name: table
              means: Its rows from the top.
              type: seq(row)
            - name: lines
              means: The numbers of lines.
              type: seq(int)
            - name: reading
              means: What the parser finds in a feature, line by line, or the lines that it can't read.
              fields:
                first: int
                scenarios: seq(scenario)
                steps: seq(step)
                blocks: seq(str)
                tables: seq(table)
                wrong_lines: lines
                errors: seq(error)
            - name: compared
              means: The files that are read as Cucumber reads them, those that are refused, and those that are read in another way.
              fields: {same: seq(str), refused: seq(str), different: seq(str)}
            - name: names
              means: The functions of a vocabulary, by their names.
              type: seq(str)
            - name: call
              means: What was asked, with which body, and what was answered. What is in the last two differs from call to call.
              fields: {asked: str, body: map(any), answer: map(any)}
            - name: difference
              means: A function that only one side has, the page or the testbed, and its vocabulary.
              fields: {vocabulary: str, function: str, only_in: str}
            - name: reply
              means: The step that gets it, its status and its text.
              fields: {to: str, status: int, text: str}
            - name: is
              means: Whether it is so.
              choice: {is: true, isn't: false}
            - name: passes
              means: Whether it passes.
              choice: {passes: true, doesn't pass: false}
          kinds:
            - name: vocabulary
              means: A page in YAML, with the code behind it.
              fields: {text: str, entries: str, functions: seq(str), flaws: seq(flaw)}
              calls: add_vocabulary(text, entries, functions, flaws)
              reads: read_vocabulary(vocabulary, field)
            - name: specification
              means: A text that dialekt reads and runs.
              fields:
                text: str
                scenarios: str
                openspec_text: str
                errors: seq(error)
                results: seq(result)
                shown_values: seq(shown)
                lines: seq(int)
              calls: add_specification(text, scenarios, openspec_text, errors, results, shown_values, lines)
              reads: read_specification(specification, field)
            - name: folder
              means: Files and links by their paths, in a folder of their own.
              fields: {files: map(str), links: map(str), root: str}
              calls: add_folder(files, links, root)
            - name: testbed
              means: A program that answers for the words of its vocabularies.
              fields: {words: map(names), calls: seq(call), results: seq(result), differences: seq(difference)}
              calls: add_testbed(words, calls, results, differences)
              reads: read_testbed(testbed, field)
          actions:
            - sentence: the vocabulary <str> is read
              gives: str
              means: Gives the text of its file, without the line break at the end.
              calls: read_page(str)
            - sentence: each page is read
              takes: pages:seq(page)
              gives: seq(flaw)
              means: Gives the first flaw of each.
              calls: read_pages(pages)
            - sentence: <specification> is read
              means: Its errors are found, and nothing runs.
              calls: check(specification)
            - sentence: <specification> is run
              means: Its scenarios run, if there is no error in it.
              calls: run(specification)
            - sentence: <specification> is read in <folder>
              means: It is read, and paths begin at the root of the folder, or at the folder itself if it has none.
              calls: check_in(specification, folder)
            - sentence: <specification> is run in <folder>
              means: It is run, and paths begin in the same place.
              calls: run_in(specification, folder)
            - sentence: the root is looked for from <str> in <folder>
              gives: root
              means: Nobody has given a root, and dialekt starts at this path.
              calls: find_root(str, folder)
            - sentence: the root <given:str> is given at <str> in <folder>
              gives: root
              means: Somebody has given that root, and dialekt starts at this path.
              calls: give_root(given, str, folder)
            - sentence: this specification
              takes: str
              gives: str
              means: Gives the text as it stands there.
              calls: same(str)
            - sentence: there is no specification yet
              gives: str
              means: Gives an empty text.
              calls: no_text()
            - sentence: <specification:str> is changed by
              takes: change:str
              gives: outcome
              means: The change is put into the specification, unless there is an error in it.
              calls: change(specification, change)
            - sentence: a repository with these files
              takes: files:map(str)
              gives: map(str)
              means: Gives the texts of the files by their paths.
              calls: same(files)
            - sentence: an empty repository
              gives: map(str)
              means: Gives no files.
              calls: no_files()
            - sentence: the change of Task <int> is put into <files:map(str)>
              takes: change:str
              gives: outcome
              means: The command runs in a folder with these files, and gets the Task's number and the text of its artifact `Change`.
              calls: put(int, files, change)
            - sentence: this text is read
              takes: str
              gives: reading
              means: The parser reads it as a feature.
              calls: read_text(str)
            - sentence: each of these texts is read
              takes: texts:map(str)
              gives: map(lines)
              means: Gives the lines that can't be read, for each text under its name.
              calls: read_each(texts)
            - sentence: every file in <str> is read
              gives: compared
              means: Each is compared with what Cucumber makes of it, which stands in the file beside it.
              calls: read_files(str)
            - sentence: <testbed> answers for
              takes: str
              means: The specification runs, and the testbed answers.
              calls: answer_for(testbed, str)
            - sentence: each reply is tried
              takes: replies:seq(reply)
              gives: seq(str)
              means: Gives what came of a step that got this reply.
              calls: try_replies(replies)
          checks:
            - sentence: <vocabulary> <is> sound
              means: dialekt can use it.
              calls: check_sound(vocabulary, is)
            - sentence: <specification> <is> refused
              means: It has an error.
              calls: check_refused(specification, is)
            - sentence: <specification> <passes>
              means: All its scenarios pass.
              calls: check_passing(specification, passes)
            - sentence: <specification> runs <int> steps
              means: So many steps were run in all.
              calls: runs_steps(specification, int)
            - sentence: line <int> of <reading> is refused because of <str>
              means: The error on that line has these words in it.
              calls: mentions(int, reading, str)
        ```

  Rule: A page explains everything on it
    Each value, kind, action and check SHALL have `means`, a text for people. A place in a sentence is `<name:type>`,
    and `<lamp>` is shorthand for `<lamp:lamp>`. No two places of a sentence have the same name. The type is one of
    YAML's, a kind, or one of the `values`, which are types of YAML's with a name and a meaning. What such a name means
    isn't checked. What is unknown, missing or there twice on a page is a flaw, and a vocabulary with flaws isn't sound.

    # From OpenSpec: dialekt / A value under another name, and two things of one kind
    @task_24
    Scenario: A value under another name, and two things of one kind
      Given a vocabulary: -> $V
        ```
        text: |
          language: dimmers
          version: v0
          about: Lamps that shine more or less.
          values:
            - name: share
              means: How much of the full light, from 0 to 1.
              type: number
          kinds:
            - name: dimmer
              means: A lamp that can be turned up and down.
              calls: add_dimmer()
          actions:
            - sentence: <dimmer> is turned to <share>
              means: It shines that much from then on.
              calls: turn(dimmer, share)
          checks:
            - sentence: <dimmer> is brighter than <other:dimmer>
              means: It is turned to a larger share.
              calls: is_brighter(dimmer, other)
        ```
      And a specification: -> $S
        ```
        text: |
          Feature: dimmers
            Uses:
              dimmers v0

            Scenario: up and down
              Given a dimmer -> $A
              And a dimmer -> $B
              When $A is turned to 0.5
              And $A is turned to 40
              And $A is turned to "half"
              Then $A is brighter than $B
              And $A is brighter than 0.2
        ```
      When $S is read
      Then $S.errors equals:
        | at                      | word  | cause        |
        |-------------------------|-------|--------------|
        | $A is turned to "half"  | half  | wrong kind   |
        | $A is brighter than 0.2 | "0.2" | unknown word |

    # From OpenSpec: dialekt / Pages with a flaw
    @task_34
    Scenario: Pages with a flaw
      When each page is read: -> $flaws
        | entries                                                                                                                          |
        |----------------------------------------------------------------------------------------------------------------------------------|
        | '{kinds: [{name: lamp, calls: add_lamp()}]}'                                                                                     |
        | '{kinds: [{name: lamp, means: "", calls: add_lamp()}]}'                                                                          |
        | '{kinds: [{name: lamp, means: It shines., colour: red}]}'                                                                        |
        | '{kinds: [{name: lamp, means: It shines., fields: {watts: inte}}]}'                                                              |
        | '{values: [{name: day, means: A day., type: date}]}'                                                                             |
        | '{values: [{name: lamp, means: A name., type: str}], kinds: [{name: lamp, means: It shines.}]}'                                  |
        | '{checks: [{sentence: <str> is above <str>, means: It comes first., calls: "is_above(str, str)"}]}'                              |
        | '{checks: [{sentence: <day> is over, means: It is past., calls: is_over(day)}]}'                                                 |
        | '{actions: [{sentence: it rains, means: Rain falls.}]}'                                                                          |
        | '{actions: [{sentence: it rains, means: Rain falls., calls: rain()}, {sentence: it rains, means: It pours., calls: pour()}]}'    |
        | '{actions: [{sentence: it rains on <day>, means: Rain falls., calls: rain()}], values: [{name: day, means: A day., type: str}]}' |
        | '{checks: [{sentence: <int> is large, means: It is large., calls: is_larger(10)}]}'                                              |
        | 'lamps shine'                                                                                                                    |
      Then $flaws equals:
        | at                   | word     | flaw            |
        |----------------------|----------|-----------------|
        | lamp                 | means    | missing         |
        | lamp                 | means    | missing         |
        | lamp                 | colour   | unknown key     |
        | lamp                 | inte     | unknown type    |
        | day                  | date     | unknown type    |
        | lamp                 | lamp     | taken name      |
        | <str> is above <str> | str      | taken name      |
        | <day> is over        | day      | unknown type    |
        | it rains             | calls    | missing         |
        | it rains             | it rains | taken name      |
        | it rains on <day>    | day      | wrong arguments |
        | <int> is large       | "10"     | wrong arguments |
        |                      |          | unreadable page |

  Rule: A page points at its code
    Each action and check SHALL say with `calls` which function answers for it, and in which order that gets what stands
    in the sentence. A kind says the same with `calls` for introducing a thing from its fields, where one that wasn't
    given is null, and with `reads` for reading a field of a thing. Without one of them, a kind can't be introduced or
    read. The code itself is named where the vocabulary is handed over. A function that is missing, unused or of another
    sort is a flaw.

    # From OpenSpec: dialekt / The page and the code don't agree
    @task_24
    Scenario: The page and the code don't agree
      Given a vocabulary: -> $V
        ```
        functions: [add_lamp, lose]
        entries: |
          kinds:
            - name: lamp
              means: Something that shines when it is switched on.
              calls: add_lamp()
          actions:
            - sentence: <lamp> is switched on
              means: It is lit from then on.
              calls: switch_on(lamp)
        ```
      Then $V isn't sound
      And $V.flaws equals:
        | at                    | word      | flaw             |
        |-----------------------|-----------|------------------|
        | <lamp> is switched on | switch_on | missing function |
        |                       | lose      | unused function  |

    # From OpenSpec: dialekt / A kind that can't be introduced, and one that can't be read
    @task_24
    Scenario: A kind that can't be introduced, and one that can't be read
      Given a vocabulary: -> $V
        ```
        text: |
          language: signals
          version: v0
          about: Lamps that say something.
          kinds:
            - name: lamp
              means: Something that shines when it is switched on.
              fields: {watts: int}
              calls: add_lamp(watts)
            - name: signal
              means: What a lamp says by blinking.
              fields: {colour: str}
              reads: read_signal(signal, field)
          actions:
            - sentence: <lamp> blinks
              gives: signal
              means: Gives what it says.
              calls: blink(lamp)
        ```
      And a specification: -> $S
        ```
        text: |
          Feature: signals
            Uses:
              data v0
              signals v0

            Scenario: one signal
              Given a lamp with {watts: 40} -> $A
              And a signal
              When $A blinks -> $s
              Then $s.colour equals "red"
              And $A.watts equals 40
        ```
      When $S is read
      Then $S.errors equals:
        | at                 | word     | cause        |
        |--------------------|----------|--------------|
        | a signal           | signal   | unknown word |
        | $A.watts equals 40 | $A.watts | wrong kind   |

  Rule: A value says what is in it
    One of the `values` on a page SHALL have a `type`, one of YAML's, or `fields`. With `fields` it is a map with those
    keys and no other. A field has a type of YAML's or a value that stands further up on the page, so it is never a
    thing. It can be left out or be null. A misspelled field in a path or a block is told before anything runs, and one
    in what a step gives when the step gives it.

    # From OpenSpec: dialekt / The vocabulary of bills
    @task_99
    Scenario: The vocabulary of bills
      When the vocabulary "bills v0" is read -> $v
      Then $v equals:
        ```
        |
          language: bills
          version: v0
          about: What lamps cost to burn.
          values:
            - name: line
              means: What one lamp costs.
              fields: {lamp: str, price: int, hours: float}
            - name: lines
              means: A line for each lamp.
              type: seq(line)
            - name: bill
              means: What all lamps cost together, and the day it was paid.
              fields: {total: int, lines: lines, paid: str}
          actions:
            - sentence: the lamps are billed for
              takes: lines
              gives: bill
              means: Gives a bill that isn't paid, with the prices added up.
              calls: make_bill(lines)
            - sentence: a bill is copied from
              takes: copied:map(any)
              gives: bill
              means: Gives the map as it is, also if it isn't a bill. It stands for code with an error in it.
              calls: copy_bill(copied)
        ```

    # From OpenSpec: dialekt / The value as a whole, and what is in it
    @task_20
    Scenario: The value as a whole, and what is in it
      Given a specification: -> $S
        """
        text: |
          Feature: bills
            Uses:
              data v0
              bills v0

            Background:
              When the lamps are billed for: -> $bill
                | lamp | price | hours |
                | Hall | 30    | 2.5   |
                | Desk | 10    |       |

            Scenario: a field, and a field of an item
              Then $bill.total equals 40
              And $bill.lines[1].lamp equals "Desk"

            Scenario: the whole
              Then $bill equals:
                ```
                total: 40
                lines: [{lamp: Hall, price: 30, hours: 2.5}, {lamp: Desk, price: 10, hours: null}]
                paid: null
                ```

            Scenario: a null
              Then $bill.paid equals null
              And $bill.lines[1].hours equals null

            Scenario: it stays as it was given
              When the lamps are billed for:
                | lamp | price |
                | Sofa | 5     |
              Then $result.total equals 5
              And $bill.total equals 40

            Scenario: a field that is left out
              When a bill is copied from: -> $copy
                ```
                {total: 40}
                ```
              Then $copy equals:
                ```
                {total: 40}
                ```
        """
      When $S is run
      Then $S passes

    # From OpenSpec: dialekt / What is told before anything runs
    @task_20
    Scenario: What is told before anything runs
      Given a specification: -> $S
        ```
        text: |
          Feature: bills
            Uses:
              data v0
              bills v0

            Scenario: misspelled, and of another type
              When the lamps are billed for: -> $bill
                | lamp | price |
                | Hall | 30    |
              And the lamps are billed for: -> $other
                | lamp | prise |
                | Hall | 30    |
              And the lamps are billed for: -> $third
                | lamp | price |
                | Hall | "30"  |
              Then $bill.totl equals 30
              And $bill.lines[0].prise equals 30
              And $bill.lines.price equals 30
              And $bill.total equals "30"
              And $bill.lines[0].lamp.length equals 4
        ```
      When $S is read
      Then $S.errors equals:
        | at                                    | word                         | cause        |
        |---------------------------------------|------------------------------|--------------|
        | "the lamps are billed for: -> $other" | prise                        | unknown word |
        | "the lamps are billed for: -> $third" | "30"                         | wrong kind   |
        | $bill.totl equals 30                  | $bill.totl                   | wrong kind   |
        | $bill.lines[0].prise equals 30        | "$bill.lines[0].prise"       | wrong kind   |
        | $bill.lines.price equals 30           | $bill.lines.price            | wrong kind   |
        | $bill.total equals "30"               | "30"                         | wrong kind   |
        | $bill.lines[0].lamp.length equals 4   | "$bill.lines[0].lamp.length" | wrong kind   |

    # From OpenSpec: dialekt / What is told in the run
    @task_20
    Scenario: What is told in the run
      Given a specification: -> $S
        """
        text: |
          Feature: bills
            Uses:
              data v0
              bills v0

            Scenario: a field that the page doesn't have
              When a bill is copied from:
                ```
                {totl: 40}
                ```
              Then 1 equals 1

            Scenario: a field of another type, in an item
              When a bill is copied from:
                ```
                {lines: [{price: 30}, {price: "10"}]}
                ```
              Then 1 equals 1

            Scenario: a path to a field that was left out
              When a bill is copied from:
                ```
                {total: 40}
                ```
              Then $result.paid equals null

            Scenario: a position behind the end
              When a bill is copied from:
                ```
                {lines: []}
                ```
              Then $result.lines[0].price equals 30
        """
      When $S is run
      Then $S.results equals:
        | scenario                            | result                                                                                                                  | at                                 |
        |-------------------------------------|-------------------------------------------------------------------------------------------------------------------------|------------------------------------|
        | a field that the page doesn't have  | "couldn't be done: the module gave something else than the page says: a bill has no totl"                               | "a bill is copied from:"           |
        | a field of another type, in an item | "couldn't be done: the module gave something else than the page says: lines[1].price is a str, and an int belongs here" | "a bill is copied from:"           |
        | a path to a field that was left out | "couldn't be answered: $result has no paid"                                                                             | $result.paid equals null           |
        | a position behind the end           | "couldn't be answered: $result.lines has no [0]"                                                                        | "$result.lines[0].price equals 30" |

    # From OpenSpec: dialekt / Fields and items with a flaw
    @task_38
    Scenario: Fields and items with a flaw
      When each page is read: -> $flaws
        | entries                                                                                           |
        |---------------------------------------------------------------------------------------------------|
        | '{kinds: [{name: lamp, means: x}], values: [{name: bill, means: x, fields: {lamp: lamp}}]}'       |
        | '{values: [{name: bill, means: x, fields: {lines: lines}}, {name: lines, means: x, type: seq(str)}]}' |
        | '{values: [{name: bill, means: x, type: seq(bill)}]}'                                                 |
        | '{values: [{name: bill, means: x, fields: {due day: str}}]}'                                      |
        | '{values: [{name: bill, means: x, type: map, fields: {total: int}}]}'                             |
        | '{values: [{name: bill, means: x, fields: {total: int}, items: str}]}'                            |
        | '{values: [{name: bill, means: x}]}'                                                              |
      Then $flaws equals:
        | at   | word    | flaw            |
        |------|---------|-----------------|
        | bill | lamp    | unknown type    |
        | bill | lines   | unknown type    |
        | bill | bill    | unknown type    |
        | bill | due day | unreadable name |
        | bill | type    | unknown key     |
        | bill | items   | unknown key     |
        | bill | type    | missing         |

  Rule: A type says what is in a list
    Wherever a type stands on a page, a list or a map SHALL say what is in it: `seq(int)` or `map(int)` for one of
    YAML's types, `seq(line)` or `map(line)` for a value that stands further up, or `seq(any)` or `map(any)`. A map whose
    names are known in advance is a value with `fields` instead. A list or a map in another one gets a name of its own
    under `values`. A place for a `seq(any)` takes every list, and one for a `map(any)` every map. An item or a value of
    another type is told like a misspelled field: before anything runs where it is written, and in the run where a step
    gives it.

    # From OpenSpec: dialekt / Lists of texts, of a value and of anything
    @task_38
    Scenario: Lists of texts, of a value and of anything
      Given a vocabulary: -> $V
        ```
        text: |
          language: labels
          version: v0
          about: Labels for lamps.
          values:
            - name: label
              means: A text and its colour.
              fields: {text: str, colour: str}
          actions:
            - sentence: labels are made for
              takes: names:seq(str)
              gives: seq(label)
              means: Gives a white label for each name.
              calls: make_labels(names)
        ```
      And a specification: -> $S
        """
        text: |
          Feature: labels
            Uses:
              data v0
              labels v0

            Scenario: a place for any list takes a list of labels
              When labels are made for: -> $labels
                ```
                [Hall, Desk]
                ```
              Then $labels isn't empty

            Scenario: an item of another type
              When labels are made for:
                ```
                [Hall, 40]
                ```
              Then $result isn't empty

            Scenario: a misspelled field of an item
              When labels are made for:
                ```
                [Hall]
                ```
              Then $result[0].color equals "white"
        """
      When $S is read
      Then $S.errors equals:
        | at                                | word               | cause      |
        |-----------------------------------|--------------------|------------|
        | "labels are made for:"            | "40"               | wrong kind |
        | '$result[0].color equals "white"' | "$result[0].color" | wrong kind |

    # From OpenSpec: dialekt / Types with a flaw
    @task_97
    Scenario: Types with a flaw
      When each page is read: -> $flaws
        | entries                                                                                 |
        |-----------------------------------------------------------------------------------------|
        | '{values: [{name: names, means: x, type: seq}]}'                                        |
        | '{values: [{name: spot, means: x, type: map}]}'                                         |
        | '{values: [{name: spots, means: x, type: map(spot)}]}'                                  |
        | '{values: [{name: rows, means: x, type: seq(seq(int))}]}'                               |
        | '{values: [{name: rooms, means: x, type: map(seq(str))}]}'                              |
        | '{kinds: [{name: lamp, means: x}], values: [{name: lamps, means: x, type: seq(lamp)}]}' |
        | '{checks: [{sentence: <seq(any)> is long, means: x, calls: is_long(list)}]}'            |
      Then $flaws equals:
        | at                 | word     | flaw            |
        |--------------------|----------|-----------------|
        | names              | seq      | unknown type    |
        | spot               | map      | unknown type    |
        | spots              | spot     | unknown type    |
        | rows               | seq(int) | unknown type    |
        | rooms              | seq(str) | unknown type    |
        | lamps              | lamp     | unknown type    |
        | <seq(any)> is long | seq(any) | unreadable name |

    @task_97
    Scenario: A map of texts
      Given a vocabulary: -> $V
        ```
        text: |
          language: labels
          version: v0
          about: The labels on the doors of rooms.
          actions:
            - sentence: these labels
              takes: labels:map(str)
              gives: map(str)
              means: Gives the text on the label of each room, by the name of the room.
              calls: same(labels)
        ```
      And a specification: -> $S
        """
        text: |
          Feature: labels
            Uses:
              data v0
              labels v0

            Scenario: every label is a text
              Given these labels:
                ```
                hall: Hall
                attic: Under the roof
                ```
              Then $result.attic equals "Under the roof"

            Scenario: a label that is a number
              Given these labels:
                ```
                hall: Hall
                attic: 40
                ```
              Then $result.hall equals "Hall"

            Scenario: a text has no colour
              Given these labels:
                ```
                hall: Hall
                ```
              Then $result.hall.colour equals "white"
        """
      When $S is read
      Then $S.errors equals:
        | at                                   | word                  | cause      |
        |--------------------------------------|-----------------------|------------|
        | "these labels:"                      | "40"                  | wrong kind |
        | '$result.hall.colour equals "white"' | "$result.hall.colour" | wrong kind |
