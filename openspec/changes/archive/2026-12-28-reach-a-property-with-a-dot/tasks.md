# Tasks

The test list, from the scenarios of the specs, in the order they will be taken.

## 1. A path leads into a thing or a value

- [x] 1.1 Scenario "Into a thing, a map and a list"
- [x] 1.2 Scenario "Paths that are refused before anything runs"
- [x] 1.3 Scenario "Paths that give nothing, or something else"
- [x] 1.4 Scenario "The rest of JSONPath"
- [x] 1.5 Scenario "A property with another name"

## 2. The scenarios that are there already, in the new form

- [x] 2.1 The vocabularies of `dialekt v0` and `stage v0`, as the spec has them
- [x] 2.2 Every other scenario of `dialekt`
- [x] 2.3 Every scenario of `dialekt-http`

## 3. What the specifications don't show

Ordinary tests, not written in dialekt.

- [x] 3.1 A testbed is asked once for each property of a thing on the way, and not for what a map or a list holds
- [x] 3.2 A failed check shows the value of each path in its step
- [x] 3.3 A null on the way stops the scenario, and a null at the end is a value
- [x] 3.4 A dot at the end of a path, a digit behind a dot, and a position too large for a number are refused or give nothing

## 4. Documentation

- [x] 4.1 `README.md` shows the new form
