# Tasks

The test list, from the scenarios of the spec, in the order they will be taken.

## 1. A domain brings a vocabulary

- [ ] 1.1 Scenario "The vocabularies that the examples use"
- [ ] 1.2 Scenario "The vocabulary that these scenarios are written in"

## 2. A specification names its vocabularies

- [ ] 2.1 Scenario "Two vocabularies in one specification"
- [ ] 2.2 Scenario "A sentence from a vocabulary that isn't listed"
- [ ] 2.3 Scenario "Lines that don't belong on the list"
- [ ] 2.4 Scenario "Two vocabularies with the same sentence"
- [ ] 2.5 Scenario "A kind from a vocabulary that isn't listed"

## 3. A vocabulary can be listed under a name

- [ ] 3.1 Scenario "Two kinds of lamp in one specification"
- [ ] 3.2 Scenario "Sentences in the wrong vocabulary"
- [ ] 3.3 Scenario "A kind that only a named vocabulary brings"

## 4. A step points at a thing by its name

- [ ] 4.1 Scenario "Two things of one kind"
- [ ] 4.2 Scenario "Names that are refused"
- [ ] 4.3 Scenario "The ways to introduce a thing"

## 5. A check that isn't so fails its scenario

- [ ] 5.1 Scenario "Both wordings, so and not so"
- [ ] 5.2 Scenario "A failure shows the values in its step"

## 6. An error is never an answer

- [ ] 6.1 Scenario "What can't be answered or done"

## 7. A value is written out, or held by a name or a thing

- [ ] 7.1 Scenario "The three ways to give a value"

## 8. A pattern says which types it takes

- [ ] 8.1 Scenario "Types that don't fit"
- [ ] 8.2 Scenario "Whole numbers and decimals"

## 9. A value is YAML, wherever it stands

- [ ] 9.1 Scenario "The same value in other forms"
- [ ] 9.2 Scenario "Another value"
- [ ] 9.3 Scenario "Blocks that can't be read"
- [ ] 9.4 Scenario "A sentence with a block is another sentence"

## 10. A table under a step is a list

- [ ] 10.1 Scenario "The list that a table stands for"
- [ ] 10.2 Scenario "Tables that can't be read"

## 11. A step can find a thing

- [ ] 11.1 Scenario "None, one and several"

## 12. A step has exactly one meaning

- [ ] 12.1 Scenario "One clause, two patterns"
- [ ] 12.2 Scenario "Words that don't fit"
- [ ] 12.3 Scenario "The keyword doesn't change what a step does"
- [ ] 12.4 Scenario "Something is done under Then"

## 13. Nothing is passed over

- [ ] 13.1 Scenario "One mistake stops everything"
- [ ] 13.2 Scenario "A line that isn't a step comes before every other mistake"
- [ ] 13.3 Scenario "What Gherkin would let pass"
- [ ] 13.4 Scenario "A scenario that checks nothing"

## 14. Every scenario runs on its own

- [ ] 14.1 Scenario "A scenario begins with the background, and nothing else"
- [ ] 14.2 Scenario "It stops at the first failure"

## 15. An OpenSpec specification runs as it stands

- [ ] 15.1 Scenario "The scenarios of every requirement are run"
- [ ] 15.2 Scenario "A heading or a step in the wrong form"

## 16. What dialekt can't notice about itself

Ordinary tests, not written in dialekt: a dialekt that ignores a failing check would pass its own specification.

- [ ] 16.1 A check that isn't so stops its scenario, and the test that runs the specification fails
- [ ] 16.2 A check in its opposite wording that is so does the same
- [ ] 16.3 No step runs after the first failure
- [ ] 16.4 Vocabularies that clash and ones that don't, a case for each way in which two clauses can meet: a longer pattern, a number, a property, a check and an action, two kinds or two types in the same words. Also refused: a kind or a property that is there twice, a kind that nobody brings, a pattern that begins like `on stage:`, a clash inside a vocabulary that is listed under a name, and a colon anywhere but before a last `<type>`
- [ ] 16.5 A function gets the type that its pattern names: one type for `<number>`, also when an int is written, and the written type for `<value>`. A function or a property that gives a value of another type than the vocabulary promises stops the scenario, and so does an action that gives something no `<new …>` asked for. An int where `<float>` is promised is taken as that float
- [ ] 16.6 A check that gives an error does the same, in both wordings, and so do finding and reading a property
- [ ] 16.7 Every pair of patterns up to two words long is refused exactly when a sentence fits both
- [ ] 16.8 Two different ints above 2^53 aren't equal
- [ ] 16.9 Running a specification gives a result for every scenario in it, so one that gives none is noticed
- [ ] 16.10 A module is told when each scenario ends, also after a step that stopped it. An error there fails a scenario that otherwise passes, and never replaces the reason why a step stopped one. A module that the specification doesn't list isn't told that a scenario begins

## 17. Documentation

- [ ] 17.1 `README.md` says what dialekt can do now, with a small example and a link to `openspec/specs/dialekt/spec.md`
