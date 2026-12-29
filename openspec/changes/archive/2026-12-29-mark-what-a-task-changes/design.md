## Summary

A Task can now say exactly what it does to a specification. A plus stands in front of what is new, a tilde in front of
what replaces something, and an x in front of what goes away. dialekt puts that into the specification before anybody
starts on the code, and leaves everything else as it was. If the Task and the specification don't fit together, you hear
about every place at once, and nothing is changed.

## Script

**You:** Here is the Task about due days. Put it into the specification of lend.

**dialekt:** Done. There are two new rules at the end, with four scenarios. The nine scenarios that were there are the
same.

*Somebody writes a Task that replaces the scenario "nothing is lend", with a d.*

**dialekt:** Line four. The specification has no scenario with that name, so there is nothing to replace. I haven't
changed anything.

## Decisions

1. **What is new comes last.** A new scenario comes last in its rule, and a new rule last in the specification. A place
   of its own would need one more thing to write in every Task.
2. **What is new is indented like the specification.** The rule or scenario moves as a whole, so what stands under it
   keeps its shape.
3. **The name after `Feature:` says which specification is changed.** Another name is a mistake. Which file that is, the
   caller knows.
4. **A rule in which only scenarios change has no mark.** So `~` always means a new text. A rule without a mark that the
   specification doesn't have is a mistake, which finds a forgotten `+`.
5. **A new name is an `x` and a `+`.** A mark for renaming would have to show the old name beside the new one.
6. **It is a specification of its own.** The one for dialekt says how a specification is read and run, and there are no
   marks in that.

A text with marks isn't Gherkin any more. It stands only in a Task, and the specification itself stays Gherkin.

## What follows from it

It was tried in code on dialekt's main, with all scenarios of this change. The two Tasks of the sample `lend` were put
into its specification, one after the other. Only lines at the end were added, and none was changed.

Nobody can start it from the command line yet. That belongs with the command that is specified and not built,
`run-from-the-command-line`, which has to be looked at again anyway.
