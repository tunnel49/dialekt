## ADDED Requirements

### Requirement: A value says what is in it
One of the `values` on a page SHALL have a `type`, `fields` or `items`. With `fields` it is a map with those keys and no
other. With `items` it is a list, and each item is of that type. A field or an item has a type of YAML's or a value that
stands further up on the page, so it is never a thing. A field can be left out or be null. A misspelled field in a path
or a block is told before anything runs, and one in what a step gives when the step gives it.

#### Scenario: The vocabulary of bills
- **WHEN** the vocabulary "bills v0" is read -> $v
- **THEN** $v equals:
  ````
  language: bills
  version: v0
  about: What lamps cost to burn.
  values:
    line:
      means: What one lamp costs.
      fields: {lamp: str, price: int, hours: float}
    lines:
      means: A line for each lamp.
      items: line
    bill:
      means: What all lamps cost together, and the day it was paid.
      fields: {total: int, lines: lines, paid: str}
  actions:
    the lamps are billed for:
      means: Gives a bill that isn't paid, with the prices added up.
      block: lines
      gives: bill
      calls: make_bill(lines)
    a bill is copied from:
      means: Gives the map as it is, also if it isn't a bill. It stands for code with a mistake in it.
      block: map
      gives: bill
      calls: copy_bill(map)
  ````

#### Scenario: The value as a whole, and what is in it
- **GIVEN** a specification -> $S:
  ````
  text: |
    Feature: bills
      Uses:
        data v0
        bills v0

      Background:
        When the lamps are billed for -> $bill:
          | lamp | price | hours |
          | Hall | 30    | 2.5   |
          | Desk | 10    |       |

      Scenario: a field, and a field of an item
        Then $bill.total equals 40
        And $bill.lines[1].lamp equals "Desk"

      Scenario: the whole
        Then $bill equals:
          ```
          total: 40
          lines: [{lamp: Hall, price: 30, hours: 2.5}, {lamp: Desk, price: 10, hours: null}]
          paid: null
          ```

      Scenario: a null
        Then $bill.paid equals null
        And $bill.lines[1].hours equals null

      Scenario: it stays as it was given
        When the lamps are billed for:
          | lamp | price |
          | Sofa | 5     |
        Then $result.total equals 5
        And $bill.total equals 40

      Scenario: a field that is left out
        When a bill is copied from -> $copy:
          ```
          {total: 40}
          ```
        Then $copy equals:
          ```
          {total: 40}
          ```
  ````
- **WHEN** $S is run
- **THEN** $S passes

#### Scenario: What is told before anything runs
- **GIVEN** a specification -> $S:
  ````
  text: |
    Feature: bills
      Uses:
        data v0
        bills v0

      Scenario: misspelled, and of another type
        When the lamps are billed for -> $bill:
          | lamp | price |
          | Hall | 30    |
        And the lamps are billed for -> $other:
          | lamp | prise |
          | Hall | 30    |
        And the lamps are billed for -> $third:
          | lamp | price |
          | Hall | "30"  |
        Then $bill.totl equals 30
        And $bill.lines[0].prise equals 30
        And $bill.lines.price equals 30
        And $bill.total equals "30"
        And $bill.lines[0].lamp.length equals 4
  ````
- **WHEN** $S is read
- **THEN** $S.mistakes equals:
  | at                                    | word                         | cause        |
  |---------------------------------------|------------------------------|--------------|
  | "the lamps are billed for -> $other:" | prise                        | unknown word |
  | "the lamps are billed for -> $third:" | "30"                         | wrong kind   |
  | $bill.totl equals 30                  | $bill.totl                   | wrong kind   |
  | $bill.lines[0].prise equals 30        | "$bill.lines[0].prise"       | wrong kind   |
  | $bill.lines.price equals 30           | $bill.lines.price            | wrong kind   |
  | $bill.total equals "30"               | "30"                         | wrong kind   |
  | $bill.lines[0].lamp.length equals 4   | "$bill.lines[0].lamp.length" | wrong kind   |

#### Scenario: What is told in the run
- **GIVEN** a specification -> $S:
  ````
  text: |
    Feature: bills
      Uses:
        data v0
        bills v0

      Scenario: a field that the page doesn't have
        When a bill is copied from:
          ```
          {totl: 40}
          ```
        Then 1 equals 1

      Scenario: a field of another type, in an item
        When a bill is copied from:
          ```
          {lines: [{price: 30}, {price: "10"}]}
          ```
        Then 1 equals 1

      Scenario: a path to a field that was left out
        When a bill is copied from:
          ```
          {total: 40}
          ```
        Then $result.paid equals null

      Scenario: a position behind the end
        When a bill is copied from:
          ```
          {lines: []}
          ```
        Then $result.lines[0].price equals 30
  ````
- **WHEN** $S is run
- **THEN** $S.results equals:
  | scenario                            | result                                                                                                                  | at                                 |
  |-------------------------------------|-------------------------------------------------------------------------------------------------------------------------|------------------------------------|
  | a field that the page doesn't have  | "couldn't be done: the module gave something else than the page says: a bill has no totl"                               | "a bill is copied from:"           |
  | a field of another type, in an item | "couldn't be done: the module gave something else than the page says: lines[1].price is a str, and an int belongs here" | "a bill is copied from:"           |
  | a path to a field that was left out | "couldn't be answered: $result has no paid"                                                                             | $result.paid equals null           |
  | a position behind the end           | "couldn't be answered: $result.lines has no [0]"                                                                        | "$result.lines[0].price equals 30" |

#### Scenario: Fields and items with a flaw
- **WHEN** each page is read -> $flaws:
  | entries                                                                               |
  |---------------------------------------------------------------------------------------|
  | '{kinds: {lamp: {means: x}}, values: {bill: {means: x, fields: {lamp: lamp}}}}'       |
  | '{values: {bill: {means: x, fields: {lines: lines}}, lines: {means: x, items: str}}}' |
  | '{values: {bill: {means: x, items: bill}}}'                                           |
  | '{values: {bill: {means: x, fields: {due day: str}}}}'                                |
  | '{values: {bill: {means: x, type: map, fields: {total: int}}}}'                       |
  | '{values: {bill: {means: x, fields: {total: int}, items: str}}}'                      |
  | '{values: {bill: {means: x}}}'                                                        |
- **THEN** $flaws equals:
  | at   | word    | flaw            |
  |------|---------|-----------------|
  | bill | lamp    | unknown type    |
  | bill | lines   | unknown type    |
  | bill | bill    | unknown type    |
  | bill | due day | unreadable name |
  | bill | type    | unknown key     |
  | bill | items   | unknown key     |
  | bill | type    | missing         |
