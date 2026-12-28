# Tasks

The test list, from the scenarios of the specs, in the order they will be taken.

## 1. New rules

- [ ] 1.1 Scenario "On the line, in a block and held by a name"
- [ ] 1.2 Scenario "Maps that don't fit"
- [ ] 1.3 Scenario "The latest result"
- [ ] 1.4 Scenario "No result to point at"
- [ ] 1.5 Scenario "A name that lasts"
- [ ] 1.6 Scenario "The name stands before the colon"
- [ ] 1.7 Scenario "Nothing to name, or a name that can't be given"
- [ ] 1.8 Scenario "Vocabularies that give a result in another way"

## 2. The scenarios that are there already, in the new form

- [ ] 2.1 The vocabularies of `lamps v0`, `rooms v0`, `dialekt v0` and `testbeds v0`, as the specs have them
- [ ] 2.2 Every other scenario of `dialekt`
- [ ] 2.3 Every scenario of `dialekt-http`

## 3. What the specifications don't show

Ordinary tests, not written in dialekt.

- [ ] 3.1 A step whose module gives no result, or one of another type, stops the scenario
- [ ] 3.2 A pattern with an arrow that has no type or kind behind it, or with braces in it, is refused
- [ ] 3.3 Behind a step with a mistake, `$result` isn't told as an unknown name
- [ ] 3.4 A property whose kind is another thing takes its name: `{lamp: $A}`
- [ ] 3.5 Quotes, apostrophes and brackets inside a map: `{label: "a } b", timer: [{at: 18:00}]}` and `{label: the lamp's}`
- [ ] 3.6 The test that tries every pair of small patterns still finds each clash, and no other

## 4. Documentation

- [ ] 4.1 `README.md` shows the new form
