# Define a language on a page

## Why

What a domain's language can say stands in a terse text, often in the middle of the code:
`we try to lend <str> to <str> on <str> -> <answer>`. It doesn't say what goes in the places, nor what the sentence means.
Which code answers for it is found by comparing the whole sentence, in one long function. A sentence that no code answers
for shows only when a scenario reaches it.

The people who own a domain should be able to read its language, in the repository that defines the domain, and to go from
each sentence to its code.

Task: [dialekt#24](https://github.com/tunnel49/dialekt/issues/24), part of
[loom#284](https://github.com/tunnel49/loom/issues/284).

## What Changes

```yaml
we try to lend <thing> to <person> on <day>:
  means: Makes a loan from that day, unless lend refuses it.
  gives: answer
  calls: try_to_lend(thing, person, day)
```

- A vocabulary is a page in YAML. Every kind, action, check and named value on it says what it means.
- `calls` names the function that answers for a sentence, and the order of its arguments.
- A place in a sentence is `<name:type>`, and `<thing>` is shorthand for `<thing:thing>`. So two things of one kind can
  stand in one sentence: `join <first:thing> with <second:thing>`.
- `block` and `gives` say what stands under a step and what it gives. No colon or arrow stands in a sentence.
- What doesn't agree on the page, or between the page and the code, is told before anything runs.
- **BREAKING**: the text of today is gone, so there is one form.
- **BREAKING**: a testbed is asked for a function and its arguments, and no longer for a sentence. It says which functions
  it has, and no longer which words.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `dialekt`: a vocabulary is a page that explains itself and points at its code. Many scenarios change only because they
  have a small vocabulary in them.
- `dialekt-http`: a question names a function, with its arguments in order.

## Limits

- Specifications themselves don't change.
- In a call stand only the names of the places, each exactly once: no fixed values and no expressions.
- No path to a file and nothing of one programming language stands on a page.
- A named value isn't checked beyond its YAML type: `day` is a text.
- The fields of a result are a change of their own, [dialekt#20](https://github.com/tunnel49/dialekt/issues/20). Until
  then, something like `answer` is a kind.
- Plain Rust, small, no macro, and no package is added.
