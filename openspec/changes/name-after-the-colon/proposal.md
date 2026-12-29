# Name after the colon

## Why

Where a table or a text follows a step, the name of what the step gives stands inside the sentence, before its colon. But
the colon belongs to the sentence: it says that something stands under it. So the name splits what belongs together.

Task: [dialekt#36](https://github.com/tunnel49/dialekt/issues/36), part of
[loom#284](https://github.com/tunnel49/loom/issues/284).

## What Changes

```gherkin
When the labels are sorted: -> $sorted
  | label |
  | Shelf |
  | Desk  |
```

- The arrow and the name stand after the colon, so they are always the last thing on a step's line.
- **BREAKING**: the old order, `-> $sorted:`, is refused, so there is one form.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `dialekt`: the name of what a step gives has another place on a step with a block.

## Limits

- It is built after [dialekt#34](https://github.com/tunnel49/dialekt/issues/34), whose form of a page it uses.
- A step without a block stays as it is: `a lamp -> $A`.
- The language's pages don't change, and neither does anything over HTTP.
- The change holds only the requirement that has the rule. In the scenarios of other requirements, the names move when it
  is built, and nothing else in them changes.
