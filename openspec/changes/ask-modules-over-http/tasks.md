# Tasks

The test list, from the scenarios of the spec, in the order they will be taken.

## 1. A step is one question

- [ ] 1.1 Scenario "The vocabulary that these scenarios are written in"
- [ ] 1.2 Scenario "The five questions"
- [ ] 1.3 Scenario "A value arrives as the specification has it"

## 2. Every scenario begins and ends

- [ ] 2.1 Scenario "One scenario stops, and the next one begins"

## 3. Only what was asked for is an answer

- [ ] 3.1 Scenario "Replies that are answers"
- [ ] 3.2 Scenario "Replies that aren't"
- [ ] 3.3 Scenario "Nothing is taken for done"

## 4. The testbed has the words that were approved

- [ ] 4.1 Scenario "A testbed with other words"

## 5. What the specification doesn't show

Ordinary tests, not written in dialekt.

- [ ] 5.1 The specification of `dialekt-http` gives a result for each of its 8 scenarios, and one with a false sentence fails
- [ ] 5.2 An answer that is shorter or longer than its `Content-Length`, one that isn't UTF-8, and one that breaks off before its body are errors
- [ ] 5.3 The error's own text is shown, also with another status than 200, and another status without an error shows the status and the text
- [ ] 5.4 Nobody listening at the address, or an answer to `GET /` that can't be read, gives the reason and no module
- [ ] 5.5 A whole request arrives when the testbed reads from the connection once, and one without a body says that its length is 0

## 6. Documentation

- [ ] 6.1 `README.md` says how a module in another language is asked, with a link to `openspec/specs/dialekt-http/spec.md`
