## Summary

You can now say that a list is empty, in just those words. The result is empty, or the result isn't empty. It is a
sentence of the vocabulary for data, so every specification that compares values has it. It is only for lists. If
something else stands there, such as a text, you are told that the question has no answer. That matters when a step was
meant to give a list and gave nothing at all: the scenario then fails, and doesn't pass by accident.

## Decisions

1. **A null isn't an empty list.** Somebody who expects no overdue loans, and gets no answer, should hear about it.
2. **A text can't be empty in this sense.** `$t equals ""` says it, and one sentence keeps one meaning.
3. **No other vocabulary beside this one can say `<box> is empty`.** A name in a sentence doesn't show whether it stands
   for a list or a box, so the two clash, as any two such sentences do. The way out is there already: one vocabulary is
   listed under a name. The alternative is a longer sentence here, such as `$result has no elements`, which nobody says.

This was tried before it was written: dialekt runs its own specification with it, and both Tasks of the sample `lend`.
