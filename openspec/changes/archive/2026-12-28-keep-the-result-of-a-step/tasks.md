# Tasks

The test list, from the scenarios of the specs, in the order they will be taken.

## 1. New rules

- [x] 1.1 Scenario "On the line, in a block and held by a name"
- [x] 1.2 Scenario "Maps that don't fit"
- [x] 1.3 Scenario "The latest result"
- [x] 1.4 Scenario "No result to point at"
- [x] 1.5 Scenario "A name that lasts"
- [x] 1.6 Scenario "The name stands before the colon"
- [x] 1.7 Scenario "Nothing to name, or a name that can't be given"
- [x] 1.8 Scenario "Vocabularies that give a result in another way"

## 2. The scenarios that are there already, in the new form

- [x] 2.1 The vocabularies of `lamps v0`, `rooms v0`, `dialekt v0` and `testbeds v0`, as the specs have them
- [x] 2.2 Every other scenario of `dialekt`
- [x] 2.3 Every scenario of `dialekt-http`

## 3. What the specifications don't show

Ordinary tests, not written in dialekt.

- [x] 3.1 A step whose module gives no result, or one of another type, stops the scenario
- [x] 3.2 A pattern with an arrow that has no type or kind behind it, or with braces in it, is refused
- [x] 3.3 Behind a step with a mistake, `$result` isn't told as an unknown name
- [x] 3.4 A property whose kind is another thing takes its name: `{lamp: $A}`
- [x] 3.5 Quotes, apostrophes and brackets inside a map: `{label: "a } b", timer: [{at: 18:00}]}` and `{label: the lamp's}`
- [x] 3.6 The test that tries every pair of small patterns still finds each clash, and no other

## 4. Documentation

- [x] 4.1 `README.md` shows the new form
