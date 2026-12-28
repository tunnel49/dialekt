## Summary

The page of a language can now say what is in a value. An answer has the fields refused and reason. A list of loans has
rows, and each row has a thing, a person and a day. dialekt uses that in two places. When it reads a specification, it
tells you about a misspelled field before anything runs. And when the code gives something with a field that isn't on the
page, the scenario stops and says which one. The value itself is plain data: you can compare it as a whole, and it doesn't
change after the step that gave it.

## Script

**You:** The drill is already lent to Anna. We try to lend it to Ben, and the answer's reasn is "drill is already lent to
Anna".

**dialekt:** Line forty-one. An answer has no reasn. Nothing has run.

**You:** Reason, of course. Run it.

**dialekt:** That passes.

*A week later somebody renames the field in the code, and not on the page.*

**dialekt:** "We try to lend drill to Ben" couldn't be done. The module gave an answer with a field that the page doesn't
have: why.

## Decisions

1. **It stands under `values`, and there is no section for results.** The same list of loans is given by one sentence and
   stands under another, so it isn't only a result. And one place for all values is less to learn.
2. **`fields` makes it a map and `items` makes it a list.** A `type` beside them would say the same thing twice, so it is
   refused.
3. **A field names a value further up on the page.** That makes it impossible for a value to be inside itself, without a
   rule of its own. The small parts then stand first.
4. **A field may be left out or null, and the two aren't the same.** A reason has no meaning unless something was refused,
   so it is left out. An empty cell in a table is a null, and a row of the list needs to be able to match it. A path to a
   field that was left out gives nothing, which is an error as for any other path.
5. **No thing can be a field.** The value is plain data, and a thing is not.

## What it doesn't notice

- A field that the code should have given and didn't, unless a scenario looks at it.
- A null where a value is always expected.

It was tried on the code of dialekt#24, with these scenarios, and all of them pass. On the sample `lend`, the answer and
the rows of the list were described this way. Its specification passes unchanged, and its code got ten lines shorter,
since nothing has to read an answer's fields any more.
