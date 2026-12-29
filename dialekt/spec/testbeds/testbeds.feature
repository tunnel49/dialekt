Feature: testbeds
  Says what dialekt asks a testbed over HTTP, and what counts as an answer. Whoever writes a testbed, in any language,
  can write it from this. The scenarios are written in dialekt.

  A testbed is a program that knows the words of one or more domains and answers for them. The one in these scenarios
  knows lamps and rooms. It gives its scenarios the numbers 1, 2 and so on, and the things in each of them the numbers
  from 0. Another testbed can choose other texts.

  A testbed in these scenarios has calls, one for each time that it was asked, in order. Each says what was asked, with
  which body, and what was answered. A body or an answer is JSON, and is written here as YAML. What a testbed answered
  for has results, as in dialekt's own specification.

  Uses:
    /dialekt/dsl/data.yaml
    /dialekt/dsl/testbeds.yaml

  Rule: The vocabulary of testbeds
    The scenarios of this specification SHALL use one vocabulary beside the one for data. "Answers for" runs a
    specification with the testbed. "Is tried" runs a small one for each reply in a list, in which the testbed gives
    that reply to one step, or to the end of the scenario, and answers everything else as it should. After an action
    comes a check that its lamp is lit. A reply has a status and a text, and without them the testbed closes the
    connection and says nothing.

    # From OpenSpec: dialekt-http / The vocabulary that these scenarios are written in
    @task_99
    Scenario: The vocabulary that these scenarios are written in
      When the vocabulary "testbeds v0" is read -> $v
      Then $v equals:
        ```
        |
          language: testbeds
          version: v0
          about: Programs that answer for a domain over HTTP.
          values:
            - name: names
              means: The functions of a vocabulary, by their names.
              type: seq(str)
            - name: call
              means: What was asked, with which body, and what was answered. What is in the last two differs from call to call.
              fields: {asked: str, body: map(any), answer: map(any)}
            - name: result
              means: What came of a scenario, and the step where it stopped if it didn't pass.
              fields: {scenario: str, result: str, at: str}
            - name: difference
              means: A function that only one side has, the page or the testbed, and its vocabulary.
              fields: {vocabulary: str, function: str, only_in: str}
            - name: reply
              means: The step that gets it, its status and its text.
              fields: {to: str, status: int, text: str}
          kinds:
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
            - sentence: <testbed> answers for
              takes: str
              means: The specification runs, and the testbed answers.
              calls: answer_for(testbed, str)
            - sentence: each reply is tried
              takes: replies:seq(reply)
              gives: seq(str)
              means: Gives what came of a step that got this reply.
              calls: try_replies(replies)
        ```

  Rule: A step is one question
    dialekt SHALL ask the testbed once for each step that needs an answer. The question names the vocabulary and the
    function that its page calls, never the sentence. Its arguments stand in the order that the page gives: a value, a
    thing that the testbed has given, or a new thing with its properties. A word of another module, such as `equals`, is
    never asked for there. A check is answered with whether it holds as it is written.

    # From OpenSpec: dialekt-http / The five questions
    @task_42
    Scenario: The five questions
      Given a testbed -> $T
      When $T answers for:
        ```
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
        ```
      Then $T.calls equals:
        ```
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
        ```
      And $T.results equals:
        | scenario  | result | at   |
        |-----------|--------|------|
        | two lamps | passes | null |

    # From OpenSpec: dialekt-http / A value arrives as the specification has it
    @task_6
    Scenario: A value arrives as the specification has it
      Given a testbed -> $T
      When $T answers for:
        """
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
        """
      Then $T.results equals:
        | scenario | result | at   |
        |----------|--------|------|
        | a timer  | passes | null |

  Rule: Every scenario begins and ends
    dialekt SHALL begin each scenario at the testbed, which then holds nothing from another one, and tell it when the
    scenario has ended, also when a step stopped it. An end that the testbed can't manage fails the scenario, unless a
    step had failed it already: what it left behind could change the next one.

    # From OpenSpec: dialekt-http / One scenario stops, and the next one begins
    @task_42
    Scenario: One scenario stops, and the next one begins
      Given a testbed -> $T
      When $T answers for:
        ```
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
        ```
      Then $T.calls equals:
        ```
        - asked: GET /
          answer:
            lamps v0: [add_lamp, read_lamp, switch_on, lose, read_label, check_lit]
            rooms v0: [add_room, read_room, put_lamp, find_lamps]
        - asked: POST /scenario
          answer: {scenario: "1"}
        - asked: POST /scenario/1
          body: {vocabulary: lamps v0, call: add_lamp, args: [{value: null}, {value: null}, {value: null}]}
          answer: {thing: "0"}
        - asked: POST /scenario/1
          body: {vocabulary: lamps v0, call: check_lit, args: [{thing: "0"}, {value: true}]}
          answer: {so: false}
        - asked: DELETE /scenario/1
          answer: {done: true}
        - asked: POST /scenario
          answer: {scenario: "2"}
        - asked: POST /scenario/2
          body: {vocabulary: lamps v0, call: add_lamp, args: [{value: null}, {value: null}, {value: null}]}
          answer: {thing: "0"}
        - asked: POST /scenario/2
          body: {vocabulary: lamps v0, call: lose, args: [{thing: "0"}]}
          answer: {done: true}
        - asked: POST /scenario/2
          body: {vocabulary: lamps v0, call: check_lit, args: [{thing: "0"}, {value: false}]}
          answer: {error: the lamp is lost}
        - asked: DELETE /scenario/2
          answer: {done: true}
        ```
      And $T.results equals:
        | scenario | result                                   | at           |
        |----------|------------------------------------------|--------------|
        | dark     | "isn't so"                               | $A is lit    |
        | lost     | "couldn't be answered: the lamp is lost" | $B isn't lit |

  Rule: Only what was asked for is an answer
    An answer SHALL be a JSON object that holds what the question asks for and nothing beside it, with status 200.
    Anything else is an error, never a yes, a no or an empty list. An `error` is one whatever the status, and its text
    is shown.

    # From OpenSpec: dialekt-http / Replies that are answers
    @task_42
    Scenario: Replies that are answers
      When each reply is tried: -> $outcomes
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
      Then $outcomes equals:
        ```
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
        ```

    # From OpenSpec: dialekt-http / Replies that aren't
    @task_18
    Scenario: Replies that aren't
      When each reply is tried: -> $outcomes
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
      Then $outcomes equals:
        ```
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
        ```

    # From OpenSpec: dialekt-http / Nothing is taken for done
    @task_6
    Scenario: Nothing is taken for done
      When each reply is tried: -> $outcomes
        | to                | status | text              |
        |-------------------|--------|-------------------|
        | $A is switched on | 200    | ""                |
        | $A is switched on | 200    | '{}'              |
        | $A is switched on | 200    | '{"done": false}' |
        | $A is switched on | 200    | '{"value": null}' |
        | $A is switched on | 200    | '{"thing": "1"}'  |
        | the end           | 200    | ""                |
        | the end           | 204    | ""                |
      Then $outcomes equals:
        ```
        - couldn't be done
        - couldn't be done
        - couldn't be done
        - couldn't be done
        - couldn't be done
        - couldn't be done
        - couldn't be done
        ```

    # From OpenSpec: dialekt-http / Another result than the vocabulary says
    @task_15
    Scenario: Another result than the vocabulary says
      When each reply is tried: -> $outcomes
        | to                      | status | text              |
        |-------------------------|--------|-------------------|
        | the label of $A is read | 200    | '{"done": true}'  |
        | the label of $A is read | 200    | '{"value": 40}'   |
        | the label of $A is read | 200    | '{"value": null}' |
        | the label of $A is read | 200    | '{"thing": "1"}'  |
      Then $outcomes equals:
        ```
        - couldn't be done
        - couldn't be done
        - couldn't be done
        - couldn't be done
        ```

  Rule: The testbed has the words that were approved
    A vocabulary SHALL come from a page that dialekt is given, never from the testbed, so that a person can approve it.
    Before anything runs, dialekt asks the testbed which functions it has for each vocabulary. If a page that was given
    calls one that isn't there, or one there isn't called, nothing runs and every difference is told. A vocabulary that
    only the testbed has is left alone.

    # From OpenSpec: dialekt-http / A testbed with other words
    @task_99
    Scenario: A testbed with other words
      Given a testbed: -> $T
        ```
        words:
          lamps v0: [add_lamp, read_lamp, switch_on, lose, read_label, is_bright]
          stage v0: [add_lamp]
        ```
      When $T answers for:
        ```
        |
          Feature: lamps
            Uses:
              lamps v0

            Scenario: dark
              Given a lamp -> $A
              Then $A isn't lit
        ```
      Then $T.differences equals:
        | vocabulary | function   | only_in     |
        |------------|------------|-------------|
        | lamps v0   | check_lit  | the page    |
        | lamps v0   | is_bright  | the testbed |
        | rooms v0   | add_room   | the page    |
        | rooms v0   | read_room  | the page    |
        | rooms v0   | put_lamp   | the page    |
        | rooms v0   | find_lamps | the page    |
      And $T.calls equals:
        ```
        - asked: GET /
          answer:
            lamps v0: [add_lamp, read_lamp, switch_on, lose, read_label, is_bright]
            stage v0: [add_lamp]
        ```
