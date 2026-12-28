# Say what a sentence takes

## Why

On a page, `block: loans` says that a list of loans stands under the sentence. That is hard to read: YAML has blocks of
its own, which are something else, and `block` isn't Gherkin's word for it either.

Task: [dialekt#34](https://github.com/tunnel49/dialekt/issues/34), part of
[loom#284](https://github.com/tunnel49/loom/issues/284).

## What Changes

```yaml
the stored loans are:
  means: The loans are there already, as an earlier version of lend has stored them.
  takes: loans
  calls: store(loans)
```

- The key `block` on a page is called `takes`, and stands beside `gives`.
- **BREAKING**: the old key is an unknown key, so there is one form.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `dialekt`: a key on the page has another name.

## Limits

- It is built after [dialekt#20](https://github.com/tunnel49/dialekt/issues/20) and before
  [dialekt#26](https://github.com/tunnel49/dialekt/issues/26).
- Nothing else changes. A name works as before, as in `takes: other:value`.
- Specifications don't change, and neither does anything over HTTP.
- The change holds only the requirement that has the rule. In the scenarios of other requirements, the pages get the new
  key by hand, and nothing else in them changes.
