# Tasks

The test list, from the scenarios of the specs, in the order they will be taken.

## 1. New rules

- [ ] 1.1 Scenario "The vocabularies that the examples use", as pages
- [ ] 1.2 Scenario "A value under another name, and two things of one kind"
- [ ] 1.3 Scenario "Pages with a flaw"
- [ ] 1.4 Scenario "The page and the code don't agree"
- [ ] 1.5 Scenario "A kind that can't be introduced, and one that can't be read"

## 2. Over HTTP

- [ ] 2.1 Scenario "The five questions"
- [ ] 2.2 Scenario "One scenario stops, and the next one begins"
- [ ] 2.3 Scenario "A testbed with other words"

## 3. The scenarios that have a vocabulary in them

- [ ] 3.1 Every other scenario of `dialekt` and `dialekt-http`. Where a scenario writes out only the `entries` of a page,
      the test adds the language, the version and what it is about. Unless a scenario lists the `functions`, the code has
      each one that the page calls

## 4. What the specifications don't show

Ordinary tests, not written in dialekt.

- [ ] 4.1 A page without `language`, `version` or `about` has a flaw
- [ ] 4.2 A function of another sort than its sentence needs is a flaw, such as one that only acts behind a check
- [ ] 4.3 Arguments arrive in the order of the call, also when the sentence has another
- [ ] 4.4 Two places with the same name are told together with how to name them: `<first:thing>`
- [ ] 4.5 The test that tries every pair of small patterns still finds each clash, and no other

## 5. Documentation

- [ ] 5.1 `README.md` shows a page and the code behind it
- [ ] 5.2 The Purpose of `dialekt` says what 3.1 says about `entries` and `functions`, since OpenSpec takes no Purpose from
      a change
- [ ] 5.3 The change `run-from-the-command-line` has its vocabularies as pages, in `lamps.yaml` and `rooms.yaml`
