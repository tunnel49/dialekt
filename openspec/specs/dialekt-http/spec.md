# dialekt-http Specification

## Purpose

Says what dialekt asks a testbed over HTTP, and what counts as an answer. Whoever writes a testbed, in any language, can
write it from this. The scenarios are written in dialekt.

A testbed is a program that knows the words of one or more domains and answers for them. The one in these scenarios
knows lamps and rooms. It gives its scenarios the numbers 1, 2 and so on, and the things in each of them the numbers
from 0. Another testbed can choose other texts.

A testbed in these scenarios has calls, one for each time that it was asked, in order. Each says what was asked, with
which body, and what was answered. A body or an answer is JSON, and is written here as YAML. What a testbed answered for
has results, as in dialekt's own specification.

Uses:
  data v0
  testbeds v0

## Requirements

### Requirement: The vocabulary of testbeds
The scenarios of this specification SHALL use one vocabulary beside the one for data. "Answers for" runs a specification
with the testbed. "Is tried" runs a small one for each reply in a list, in which the testbed gives that reply to one
step, or to the end of the scenario, and answers everything else as it should. After an action comes a check that its lamp is lit. A reply has a status and a text, and
without them the testbed closes the connection and says nothing.

#### Scenario: The vocabulary that these scenarios are written in
- **WHEN** the vocabulary "testbeds v0" is read -> $v
- **THEN** $v equals:
  ````
  |
    Kinds
      testbed: words <map>, calls <seq>, results <seq>, differences <seq>
    Actions
      the vocabulary <str> is read -> <str>
      <testbed> answers for: <str>
      each reply is tried: <seq> -> <seq>
  ````

### Requirement: A step is one question
dialekt SHALL ask the testbed once for each step that needs an answer, with the vocabulary and with the pattern as the
vocabulary writes it. What stands in the pattern's places comes in their order: a value, a thing that the testbed has
given, or a new thing with its properties. A word of another module, such as `equals`, is never asked for
there.

#### Scenario: The five questions
- **GIVEN** a testbed -> $T
- **WHEN** $T answers for:
  ````
  |
    Feature: lamps
      Uses:
        data v0
        lamps v0
        rooms v0

      Scenario: two lamps
        Given a room -> $R
        And a lamp with {watts: 40, label: Desk} -> $A
        When $A is switched on
        And $R gets a lamp with {watts: 60} -> $B
        And the label of $A is read -> $label
        Then $A is lit
        And $R has a lamp with {watts: 60}
        And the watts of $B equals 60
        And $label equals "Desk"
  ````
- **THEN** the calls of $T equals:
  ````
  - asked: GET /
    answer:
      lamps v0:
        - lamp
        - lamp watts
        - lamp label
        - lamp timer
        - <lamp> is switched on
        - <lamp> gets lost
        - the label of <lamp> is read -> <str>
        - "<lamp> [is | isn't] lit"
      rooms v0:
        - room
        - room label
        - <room> gets <new lamp>
        - "<room> [has | doesn't have] <new lamp>"
  - asked: POST /scenario
    answer: {scenario: "1"}
  - asked: POST /scenario/1
    body: {vocabulary: rooms v0, new: room, with: {}}
    answer: {thing: "0"}
  - asked: POST /scenario/1
    body: {vocabulary: lamps v0, new: lamp, with: {watts: {value: 40}, label: {value: Desk}}}
    answer: {thing: "1"}
  - asked: POST /scenario/1
    body: {vocabulary: lamps v0, do: <lamp> is switched on, args: [{thing: "1"}]}
    answer: {done: true}
  - asked: POST /scenario/1
    body: {vocabulary: rooms v0, do: <room> gets <new lamp>, args: [{thing: "0"}, {new: {watts: {value: 60}}}]}
    answer: {thing: "2"}
  - asked: POST /scenario/1
    body: {vocabulary: lamps v0, do: the label of <lamp> is read -> <str>, args: [{thing: "1"}]}
    answer: {value: Desk}
  - asked: POST /scenario/1
    body: {vocabulary: lamps v0, check: "<lamp> [is | isn't] lit", args: [{thing: "1"}]}
    answer: {so: true}
  - asked: POST /scenario/1
    body:
      vocabulary: rooms v0
      find: "<room> [has | doesn't have] <new lamp>"
      args: [{thing: "0"}]
      with: {watts: {value: 60}}
    answer: {things: ["2"]}
  - asked: POST /scenario/1
    body: {vocabulary: lamps v0, read: lamp watts, of: "2"}
    answer: {value: 60}
  - asked: DELETE /scenario/1
    answer: {done: true}
  ````
- **AND** the results of $T equals:
  | scenario  | result | at   |
  |-----------|--------|------|
  | two lamps | passes | null |

#### Scenario: A value arrives as the specification has it
- **GIVEN** a testbed -> $T
- **WHEN** $T answers for:
  ````
  |
    Feature: lamps
      Uses:
        data v0
        lamps v0

      Scenario: a timer
        Given a lamp -> $A:
          ```
          label: "40"
          timer:
            - 09:30
            - 2026-12-26
            - [40, 40.5, true, null]
            - {on: "yes", off: 9007199254740993}
          ```
        Then the timer of $A equals:
          ```
          - 09:30
          - 2026-12-26
          - [40, 40.5, true, null]
          - {on: "yes", off: 9007199254740993}
          ```
  ````
- **THEN** the results of $T equals:
  | scenario | result | at   |
  |----------|--------|------|
  | a timer  | passes | null |

### Requirement: Every scenario begins and ends
dialekt SHALL begin each scenario at the testbed, which then holds nothing from another one, and tell it when the
scenario has ended, also when a step stopped it. An end that the testbed can't manage fails the scenario, unless a step
had failed it already: what it left behind could change the next one.

#### Scenario: One scenario stops, and the next one begins
- **GIVEN** a testbed -> $T
- **WHEN** $T answers for:
  ````
  |
    Feature: lamps
      Uses:
        lamps v0

      Scenario: dark
        Given a lamp -> $A
        Then $A is lit
        And $A isn't lit

      Scenario: lost
        Given a lamp -> $B
        When $B gets lost
        Then $B isn't lit
  ````
- **THEN** the calls of $T equals:
  ````
  - asked: GET /
    answer:
      lamps v0:
        - lamp
        - lamp watts
        - lamp label
        - lamp timer
        - <lamp> is switched on
        - <lamp> gets lost
        - the label of <lamp> is read -> <str>
        - "<lamp> [is | isn't] lit"
      rooms v0:
        - room
        - room label
        - <room> gets <new lamp>
        - "<room> [has | doesn't have] <new lamp>"
  - asked: POST /scenario
    answer: {scenario: "1"}
  - asked: POST /scenario/1
    body: {vocabulary: lamps v0, new: lamp, with: {}}
    answer: {thing: "0"}
  - asked: POST /scenario/1
    body: {vocabulary: lamps v0, check: "<lamp> [is | isn't] lit", args: [{thing: "0"}]}
    answer: {so: false}
  - asked: DELETE /scenario/1
    answer: {done: true}
  - asked: POST /scenario
    answer: {scenario: "2"}
  - asked: POST /scenario/2
    body: {vocabulary: lamps v0, new: lamp, with: {}}
    answer: {thing: "0"}
  - asked: POST /scenario/2
    body: {vocabulary: lamps v0, do: <lamp> gets lost, args: [{thing: "0"}]}
    answer: {done: true}
  - asked: POST /scenario/2
    body: {vocabulary: lamps v0, check: "<lamp> [is | isn't] lit", args: [{thing: "0"}]}
    answer: {error: the lamp is lost}
  - asked: DELETE /scenario/2
    answer: {done: true}
  ````
- **AND** the results of $T equals:
  | scenario | result                                   | at           |
  |----------|------------------------------------------|--------------|
  | dark     | "isn't so"                               | $A is lit    |
  | lost     | "couldn't be answered: the lamp is lost" | $B isn't lit |

### Requirement: Only what was asked for is an answer
An answer SHALL be a JSON object that holds what the question asks for and nothing beside it, with status 200. Anything
else is an error, never a yes, a no or an empty list. An `error` is one whatever the status, and its text is shown.

#### Scenario: Replies that are answers
- **WHEN** each reply is tried -> $outcomes:
  | to                     | status | text                           |
  |------------------------|--------|--------------------------------|
  | $A is lit              | 200    | '{"so": true}'                 |
  | $A isn't lit           | 200    | '{"so": true}'                 |
  | $A isn't lit           | 200    | '{"so": false}'                |
  | $R has a lamp          | 200    | '{"things": ["1"]}'            |
  | $R has a lamp          | 200    | '{"things": []}'               |
  | $R doesn't have a lamp | 200    | '{"things": []}'               |
  | $A is switched on      | 200    | '{"done": true}'               |
  | $A isn't lit           | 200    | '{"error": "the wire is cut"}' |
  | $A isn't lit           | 500    | '{"error": "the wire is cut"}' |
  | $A is switched on      | 200    | '{"error": "the wire is cut"}' |
  | the end                | 200    | '{"error": "the wire is cut"}' |
- **THEN** $outcomes equals:
  ````
  - passes
  - isn't so
  - passes
  - passes
  - isn't so
  - passes
  - passes
  - couldn't be answered
  - couldn't be answered
  - couldn't be done
  - couldn't be done
  ````

#### Scenario: Replies that aren't
- **WHEN** each reply is tried -> $outcomes:
  | to                       | status | text                                 |
  |--------------------------|--------|--------------------------------------|
  | $A isn't lit             | null   | null                                 |
  | $A isn't lit             | 200    | ""                                   |
  | $A isn't lit             | 200    | '<html>'                             |
  | $A isn't lit             | 200    | '{}'                                 |
  | $A isn't lit             | 200    | 'false'                              |
  | $A isn't lit             | 200    | '{"so": null}'                       |
  | $A isn't lit             | 200    | '{"so": "false"}'                    |
  | $A isn't lit             | 200    | '{"value": false}'                   |
  | $A isn't lit             | 200    | '{"so": false, "warning": "is dim"}' |
  | $A isn't lit             | 200    | '{"so": false, "error": ""}'         |
  | $A isn't lit             | 500    | '{"so": false}'                      |
  | $A isn't lit             | 404    | '{"so": false}'                      |
  | $R doesn't have a lamp   | 200    | '{}'                                 |
  | $R doesn't have a lamp   | 200    | '{"things": null}'                   |
  | $R doesn't have a lamp   | 200    | '{"so": false}'                      |
  | the watts of $A equals 1 | 200    | '{"value": "1"}'                     |
  | the watts of $A equals 1 | 200    | '{"thing": "1"}'                     |
- **THEN** $outcomes equals:
  ````
  - couldn't be answered
  - couldn't be answered
  - couldn't be answered
  - couldn't be answered
  - couldn't be answered
  - couldn't be answered
  - couldn't be answered
  - couldn't be answered
  - couldn't be answered
  - couldn't be answered
  - couldn't be answered
  - couldn't be answered
  - couldn't be answered
  - couldn't be answered
  - couldn't be answered
  - couldn't be answered
  - couldn't be answered
  ````

#### Scenario: Nothing is taken for done
- **WHEN** each reply is tried -> $outcomes:
  | to                | status | text              |
  |-------------------|--------|-------------------|
  | $A is switched on | 200    | ""                |
  | $A is switched on | 200    | '{}'              |
  | $A is switched on | 200    | '{"done": false}' |
  | $A is switched on | 200    | '{"value": null}' |
  | $A is switched on | 200    | '{"thing": "1"}'  |
  | the end           | 200    | ""                |
  | the end           | 204    | ""                |
- **THEN** $outcomes equals:
  ````
  - couldn't be done
  - couldn't be done
  - couldn't be done
  - couldn't be done
  - couldn't be done
  - couldn't be done
  - couldn't be done
  ````

#### Scenario: Another result than the vocabulary says
- **WHEN** each reply is tried -> $outcomes:
  | to                      | status | text              |
  |-------------------------|--------|-------------------|
  | the label of $A is read | 200    | '{"done": true}'  |
  | the label of $A is read | 200    | '{"value": 40}'   |
  | the label of $A is read | 200    | '{"value": null}' |
  | the label of $A is read | 200    | '{"thing": "1"}'  |
- **THEN** $outcomes equals:
  ````
  - couldn't be done
  - couldn't be done
  - couldn't be done
  - couldn't be done
  ````

### Requirement: The testbed has the words that were approved
A vocabulary SHALL come from a text that dialekt is given, never from the testbed, so that a person can approve it.
Before anything runs, dialekt asks the testbed which words it has: each kind, each property after its kind, and each
pattern. If a vocabulary that was given has other words there, nothing runs and every difference is told. A vocabulary
that only the testbed has is left alone.

#### Scenario: A testbed with other words
- **GIVEN** a testbed -> $T:
  ````
  words:
    lamps v0:
      - lamp
      - lamp watts
      - lamp colour
      - lamp timer
      - <lamp> is switched on
      - <lamp> gets lost
      - the label of <lamp> is read -> <str>
      - <lamp> is lit
    stage v0:
      - lamp
  ````
- **WHEN** $T answers for:
  ````
  |
    Feature: lamps
      Uses:
        lamps v0

      Scenario: dark
        Given a lamp -> $A
        Then $A isn't lit
  ````
- **THEN** the differences of $T equals:
  | vocabulary | word                                     | only in        |
  |------------|------------------------------------------|----------------|
  | lamps v0   | lamp label                               | the vocabulary |
  | lamps v0   | "<lamp> [is \| isn't] lit"               | the vocabulary |
  | lamps v0   | lamp colour                              | the testbed    |
  | lamps v0   | <lamp> is lit                            | the testbed    |
  | rooms v0   | room                                     | the vocabulary |
  | rooms v0   | room label                               | the vocabulary |
  | rooms v0   | <room> gets <new lamp>                   | the vocabulary |
  | rooms v0   | "<room> [has \| doesn't have] <new lamp>" | the vocabulary |
- **AND** the calls of $T equals:
  ````
  - asked: GET /
    answer:
      lamps v0:
        - lamp
        - lamp watts
        - lamp colour
        - lamp timer
        - <lamp> is switched on
        - <lamp> gets lost
        - the label of <lamp> is read -> <str>
        - <lamp> is lit
      stage v0:
        - lamp
  ````
