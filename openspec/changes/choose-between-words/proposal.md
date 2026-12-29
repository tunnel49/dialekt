# Choose between words

## Why

A sentence can hold `[is | isn't]`, and no other choice. The call on the page doesn't show it, since dialekt turns the
answer round itself: `<lamp> [is | isn't] lit` calls `is_lit(lamp)`. So a reader wonders where the word went, and a
sentence that ends in "red" or "green" has to be written twice.

Task: [dialekt#42](https://github.com/tunnel49/dialekt/issues/42), part of
[loom#284](https://github.com/tunnel49/loom/issues/284).

## What Changes

```yaml
values:
  - name: is
    means: Whether it is so.
    choice: {is: true, isn't: false}
  - name: lit
    means: Whether it shines.
    choice: {on: true, off: false, lit: true, unlit: false}
  - name: colour
    means: What it shows to a ship.
    choice: [red, green]
checks:
  - sentence: <beacon> <is> <lit>
    means: It shines, or doesn't.
    calls: check_lit(beacon, is, lit)
```

- A choice is one of the page's `values`. It stands in a sentence like every other place, and is passed in the call.
- The function gets the value of the word. A word without one stands for itself, so `[red, green]` and
  `{red: , green: }` mean the same.
- In a specification it is the word as it is: `$A isn't unlit`.
- dialekt asks a check once, and takes the answer as it is. What true or false means is up to the function.
- **BREAKING**: `[is | isn't]` goes away, and so does turning an answer round.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `dialekt`: a place in a sentence can stand for one of some words.
- `dialekt-http`: a check is answered with whether it holds as it is written, and gets its choices as values.

## Limits

- It is built after [dialekt#38](https://github.com/tunnel49/dialekt/issues/38) and before
  [dialekt#26](https://github.com/tunnel49/dialekt/issues/26).
- Every specification that can be written today stays as it is. Only the pages and the functions behind them change.
- Each page defines its own `is`. Nothing is shared between pages.
- The change holds only the requirements that have the rules. In the scenarios of other requirements, the pages and the
  calls get the new form when it is built, and nothing else in them changes.
