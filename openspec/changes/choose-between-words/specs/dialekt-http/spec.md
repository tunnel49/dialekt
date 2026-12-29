## MODIFIED Requirements

### Requirement: A step is one question
dialekt SHALL ask the testbed once for each step that needs an answer. The question names the vocabulary and the
function that its page calls, never the sentence. Its arguments stand in the order that the page gives: a value, a thing
that the testbed has given, or a new thing with its properties. A word of another module, such as `equals`, is never
asked for there. A check is answered with whether it holds as it is written.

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
        And $B.watts equals 60
        And $label equals "Desk"
  ````
- **THEN** $T.calls equals:
  ````
  - asked: GET /
    answer:
      lamps v0: [add_lamp, read_lamp, switch_on, lose, read_label, check_lit]
      rooms v0: [add_room, read_room, put_lamp, find_lamps]
  - asked: POST /scenario
    answer: {scenario: "1"}
  - asked: POST /scenario/1
    body: {vocabulary: rooms v0, call: add_room, args: [{value: null}]}
    answer: {thing: "0"}
  - asked: POST /scenario/1
    body: {vocabulary: lamps v0, call: add_lamp, args: [{value: 40}, {value: Desk}, {value: null}]}
    answer: {thing: "1"}
  - asked: POST /scenario/1
    body: {vocabulary: lamps v0, call: switch_on, args: [{thing: "1"}]}
    answer: {done: true}
  - asked: POST /scenario/1
    body: {vocabulary: rooms v0, call: put_lamp, args: [{thing: "0"}, {new: {watts: {value: 60}}}]}
    answer: {thing: "2"}
  - asked: POST /scenario/1
    body: {vocabulary: lamps v0, call: read_label, args: [{thing: "1"}]}
    answer: {value: Desk}
  - asked: POST /scenario/1
    body: {vocabulary: lamps v0, call: check_lit, args: [{thing: "1"}, {value: true}]}
    answer: {so: true}
  - asked: POST /scenario/1
    body: {vocabulary: rooms v0, call: find_lamps, args: [{thing: "0"}, {new: {watts: {value: 60}}}]}
    answer: {things: ["2"]}
  - asked: POST /scenario/1
    body: {vocabulary: lamps v0, call: read_lamp, args: [{thing: "2"}, {value: watts}]}
    answer: {value: 60}
  - asked: DELETE /scenario/1
    answer: {done: true}
  ````
- **AND** $T.results equals:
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
        Given a lamp: -> $A
          ```
          label: "40"
          timer:
            - 09:30
            - 2026-12-26
            - [40, 40.5, true, null]
            - {on: "yes", off: 9007199254740993}
          ```
        Then $A.timer equals:
          ```
          - 09:30
          - 2026-12-26
          - [40, 40.5, true, null]
          - {on: "yes", off: 9007199254740993}
          ```
  ````
- **THEN** $T.results equals:
  | scenario | result | at   |
  |----------|--------|------|
  | a timer  | passes | null |

### Requirement: Only what was asked for is an answer
An answer SHALL be a JSON object that holds what the question asks for and nothing beside it, with status 200. Anything
else is an error, never a yes, a no or an empty list. An `error` is one whatever the status, and its text is shown.

#### Scenario: Replies that are answers
- **WHEN** each reply is tried: -> $outcomes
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
  - passes
  - isn't so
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
- **WHEN** each reply is tried: -> $outcomes
  | to                     | status | text                                 |
  |------------------------|--------|--------------------------------------|
  | $A isn't lit           | null   | null                                 |
  | $A isn't lit           | 200    | ""                                   |
  | $A isn't lit           | 200    | '<html>'                             |
  | $A isn't lit           | 200    | '{}'                                 |
  | $A isn't lit           | 200    | 'false'                              |
  | $A isn't lit           | 200    | '{"so": null}'                       |
  | $A isn't lit           | 200    | '{"so": "false"}'                    |
  | $A isn't lit           | 200    | '{"value": false}'                   |
  | $A isn't lit           | 200    | '{"so": false, "warning": "is dim"}' |
  | $A isn't lit           | 200    | '{"so": false, "error": ""}'         |
  | $A isn't lit           | 500    | '{"so": false}'                      |
  | $A isn't lit           | 404    | '{"so": false}'                      |
  | $R doesn't have a lamp | 200    | '{}'                                 |
  | $R doesn't have a lamp | 200    | '{"things": null}'                   |
  | $R doesn't have a lamp | 200    | '{"so": false}'                      |
  | $A.watts equals 1      | 200    | '{"value": "1"}'                     |
  | $A.watts equals 1      | 200    | '{"thing": "1"}'                     |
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
- **WHEN** each reply is tried: -> $outcomes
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
- **WHEN** each reply is tried: -> $outcomes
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
