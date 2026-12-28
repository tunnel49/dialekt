# Say what a sentence takes

## Why

Two things on a page are hard to read. `block: loans` says that a list of loans stands under the sentence, but YAML has
blocks of its own, which are something else, and `block` isn't Gherkin's word for it either. And a sentence is a key in
YAML, so a colon stands after it. In a specification, a colon after a sentence means that something stands under it, so
`the loans are read:` looks as if something did.

Task: [dialekt#34](https://github.com/tunnel49/dialekt/issues/34), part of
[loom#284](https://github.com/tunnel49/loom/issues/284).

## What Changes

```yaml
actions:
  - sentence: the stored loans are
    takes: loans
    means: The loans are there already, as an earlier version of lend has stored them.
    calls: store(loans)
  - sentence: the loans are read
    gives: loans
    means: Gives the loans that haven't ended, in the order they were made.
    calls: read_loans()
```

- `actions` and `checks` are lists. The sentence is a value, under `sentence`, and no colon stands after it.
- The key `block` is called `takes`, and stands beside `gives`.
- A sentence that is there twice is told by name. Until now YAML refused such a page as a whole.
- **BREAKING**: the old forms are flaws, so there is one form.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `dialekt`: the sentences on a page are a list, and a key has another name.

## Limits

- It is built after [dialekt#20](https://github.com/tunnel49/dialekt/issues/20) and before
  [dialekt#26](https://github.com/tunnel49/dialekt/issues/26).
- `values`, `kinds` and `fields` stay as they are: what stands before their colon is a name, not a sentence.
- Specifications don't change. There, `the stored loans are:` still has its colon before a table.
- Nothing changes over HTTP.
- The change holds only the two requirements that have the rules. In the scenarios of other requirements, the pages get
  the new form when it is built, and nothing else in them changes.
