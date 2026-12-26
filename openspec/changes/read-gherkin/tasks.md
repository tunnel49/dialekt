# Tasks

The test list, from the scenarios of the spec, in the order they will be taken. All of it is in `crates/gherkin/`.

## 1. A feature is read into its scenarios and steps

- [ ] 1.1 Scenario "A feature with a background and a rule"

## 2. And goes on with the keyword above it

- [ ] 2.1 Scenario "What And and But stand for"

## 3. A step can have a block or a table under it

- [ ] 3.1 Scenario "A block keeps its own spaces"
- [ ] 3.2 Scenario "What a cell can hold"

## 4. Every line that can't be read is told

- [ ] 4.1 Scenario "Two misspelled keywords and a short row"
- [ ] 4.2 Scenario "Lines in the wrong place", a case for each row
- [ ] 4.3 Scenario "A text without a feature"

## 5. What isn't covered is refused by name

- [ ] 5.1 Scenario "A tag, an outline and another language", and a case for each other word: `Scenario Template`, `Scenarios`, `Example`, `Ability` and `Business Need`
- [ ] 5.2 Scenario "English is named"

## 6. Nothing is read in another way than Cucumber reads it

- [ ] 6.1 Scenario "Cucumber's good files", from `tests/cucumber/good`: each `.feature` against its `.feature.ast.ndjson`
- [ ] 6.2 Scenario "Cucumber's bad files", from `tests/cucumber/bad`

## 7. Documentation

- [ ] 7.1 The comment at the top of `crates/gherkin/src/lib.rs` says what the package reads, what it refuses, and shows a small example
