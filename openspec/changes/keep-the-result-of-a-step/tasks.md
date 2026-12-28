# Tasks

The test list, from the scenarios of the specs, in the order they will be taken.

## 1. A pattern says what it gives

- [ ] 1.1 Scenario "The vocabularies that the examples use"
- [ ] 1.2 Scenario "The vocabulary that these scenarios are written in", in both specs
- [ ] 1.3 Scenario "Vocabularies that name a result themselves"

## 2. The latest result is $result

- [ ] 2.1 Scenario "The latest result"
- [ ] 2.2 Scenario "No result to point at"

## 3. A step can give its result a name

- [ ] 3.1 Scenario "A name that lasts"
- [ ] 3.2 Scenario "The name stands before the colon"
- [ ] 3.3 Scenario "Nothing to name, or a name that can't be given"

## 4. Modules over HTTP

- [ ] 4.1 Scenario "The five questions"
- [ ] 4.2 Scenario "One scenario stops, and the next one begins"
- [ ] 4.3 Scenario "A testbed with other words"

## 5. What the specifications don't show

Ordinary tests, not written in dialekt.

- [ ] 5.1 A result that is a thing can be pointed at, and its properties can be read, by `$result` and by its own name
- [ ] 5.2 A step whose module gives no result, or one of another type, stops the scenario
- [ ] 5.3 An arrow in a check, an arrow with `<new …>` and an arrow without a type or a kind are refused
- [ ] 5.4 Behind a step with a mistake, `$result` isn't told as an unknown name
