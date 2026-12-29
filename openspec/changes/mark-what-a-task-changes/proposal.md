# Mark what a Task changes

## Why

A Task shows the rules and scenarios that it wants, and nothing says what happens to those that are in the specification
already. A reader can't tell a new scenario from a changed one, and one that should go away can only be mentioned in
prose. Nobody notices when a Task and the specification don't fit together.

The specification should also hold what the Task wants before the work on the code begins. Then the new scenarios fail
first, and whoever writes the code has no reason to touch the specification.

Task: [dialekt#29](https://github.com/tunnel49/dialekt/issues/29), part of
[loom#284](https://github.com/tunnel49/loom/issues/284).

## What Changes

```
Feature: lending
  Rule: A loan says who has what, and since when

    ~ Scenario: nothing is lent
      When the loans are read
      Then $result is empty

    x Scenario: a loan without a thing

  + Rule: A loan says when it is due, if a day was agreed

    + Scenario: a loan with a due day
      Given a loan with {thing: drill, due_day: 2026-11-08}
      ...
```

- In a Task, `+` stands in front of a new rule or scenario, `~` in front of one that replaces the one with the same
  name, and `x` in front of one that goes away.
- dialekt puts such a change into the specification and gives the new text, without marks.
- What the change doesn't mention stays as it was.
- If anything in the change doesn't fit the specification, dialekt tells all of it and gives no text.

## Capabilities

### New Capabilities

- `changes-in-a-task`: how a Task marks what it changes, and how the specification gets it.

### Modified Capabilities

None.

## Limits

- It is a function of the crate `dialekt`, `change`, which takes the two texts. It opens and writes no file. The caller
  finds the change in the Task, and writes the new text.
- A specification never has a mark. When dialekt reads or runs one, nothing changes.
- The new text isn't checked for unknown words. It is a specification like any other, and dialekt tells those when it is
  read.
- `Uses:`, a background and the text under the feature can't be changed by a Task. That comes when a real Task needs it.
- A specification in OpenSpec's form can't be changed this way, since OpenSpec has a form of its own for that.
- The causes "already there", "not there" and "no mark" are only for changes. A mistake has its line in the change. If
  the specification itself can't be read, the reason says so.
- The crate `gherkin` doesn't learn the marks. It reads both texts without them.
- The new page is `languages/changes.yaml`, and its functions stand beside the test that runs the specification.
- Plain Rust, small, and no package is added.
