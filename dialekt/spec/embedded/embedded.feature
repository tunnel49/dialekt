Feature: embedded
  Says how a program in another language runs a specification with dialekt inside it.

  Rule: The caller learns which scenarios a feature has
    dialekt SHALL give the scenarios of a feature in their order, each with its name, its line and its tags. A feature
    that can't be read gives its errors, each with its line.

    @task_59
    Scenario: A feature with a rule and tags
      Given a feature with the scenario "a dark lamp", and under a rule with the tag `@task_7` the scenario "a lit lamp"
      When its scenarios are asked for
      Then they are "a dark lamp" without a tag and "a lit lamp" with the tag task_7, each with its line

    @task_59
    Scenario: A feature that can't be read
      Given a feature with an error on its line 4
      When its scenarios are asked for
      Then the answer is that error with its line, and no scenario

  Rule: dialekt hands its questions to the caller
    While it runs a scenario, dialekt SHALL stop at each question and continue from there with the answer. A question is
    either for the text of a file that the specification names, by its path from the root, or one that a testbed gets, as
    in the area testbeds. No question comes twice.

    @task_59
    Scenario: A scenario from its first question to its end
      Given a scenario that switches a lamp on and checks that it is lit, in a language that is named by its path
      When it is run, and each question gets its answer
      Then the questions are for the language file, the functions, a new scenario, the lamp, the switch, the check and the end, in this order
      And the scenario passes

    @task_59
    Scenario: An answer that isn't so
      Given the same scenario
      When the check is answered with no
      Then the result is that the scenario stopped, with the line of the check

    @task_59
    Scenario: The code fails
      Given the same scenario
      When the switch is answered with the error "no power"
      Then the result is that the scenario stopped at the line of the switch, with "no power" in its text

    @task_59
    Scenario: A file that isn't there
      Given the same scenario
      When the question for the language file is answered with an error
      Then the result is an error in the specification, on the line that names the file, with the text of the answer in it
