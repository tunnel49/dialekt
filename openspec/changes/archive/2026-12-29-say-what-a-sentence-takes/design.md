## Summary

On the page of a language, every section becomes a list. A value or a kind has a name, and an action or a check has a
sentence. So no colon stands after a sentence any more. The word block becomes takes. The old forms are refused.
Specifications stay as they are.

## Script

**Reader:** It says that the stored loans are takes loans. So a list of loans stands under that line?

**dialekt:** Yes. And where it says nothing of the kind, nothing stands under the line.

*Somebody has written a sentence twice.*

**dialekt:** It rains: the name is taken. The sentence is there twice.

*Somebody has an old page.*

**dialekt:** Actions: a list belongs here, in which each entry has a sentence. Nothing has run.

## Decisions

**All sections are lists, not only those with sentences.** A list keeps its order for every reader of YAML, and a value
may only use those further up. It is also how Kubernetes and Helm write lists of things with a name, so many know it.
`fields` stays a map, since a field is only a name and a type.

**The page writes the sentence without the colon that a specification has.** `takes` says already that something stands
under it. A colon at the end of a sentence stays a flaw.

**The old forms get no messages of their own.** The only page outside this repository is the one of the sample `lend`,
and it is changed together with the version of dialekt that it uses.

It was tried on the code of dialekt#20. The specifications of `dialekt`, `dialekt-http` and the sample `lend` pass with
their pages in the new form.
