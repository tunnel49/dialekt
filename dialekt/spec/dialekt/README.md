# dialekt

Says how dialekt, the language for specifications that run, reads a specification, what a step in it means, and when a
scenario passes. The scenarios are written in dialekt, and dialekt runs them.

| Feature | What it says |
|---|---|
| [uses](uses.feature) | how a specification lists its languages, and where they are found |
| [steps](steps.feature) | what a step means, and what is refused before anything runs |
| [values](values.feature) | how a value is written, and where it fits |
| [results](results.feature) | how later steps get at what a step gave |
| [runs](runs.feature) | what happens when a specification runs |
| [pages](pages.feature) | what a language's page holds |
| [choices](choices.feature) | words such as "is" and "isn't" in a sentence |

What follows holds for all of them.

The specifications inside the scenarios are about lamps, only because something has to be specified there. A lamp is
lit once it has been switched on, and a room has the lamps that it got. A lamp that got lost can't be read or switched
on. Where only the scenarios of such a specification are written out, it uses `data v0`, `lamps v0` and `rooms v0`.

A vocabulary in them has the text of a page. Where only the entries are written out, the page also has a language, a
version and what it is about. Where the functions aren't listed, the code has each one that the page calls.

A specification that is read has errors. Each says at which step or line it is, the word where it went wrong if there
is one, and one of ten causes:

- unknown word: no pattern fits. The word is the first one after which none could fit any more.
- unknown name: nobody gave that name, or it is given to what a step says isn't there. If a step with an error may have
  given it, only that step is told.
- wrong kind: the clause exists, but not for a thing of this kind or a value of this type. The word is the name or the
  value.
- taken name: the scenario has given the name already, or the vocabulary is already on the list.
- missing check: the scenario checks nothing.
- stray line: a line or a step that isn't what belongs in its place, or a form that dialekt doesn't have yet.
- unreadable block: a block, a table or a file behind `<-` that can't be read, or that doesn't go with the end of its
  step. The step is told.
- unknown vocabulary: there is none with that name, or not in that version, or no page that can be used at that path, or
  a step begins with a name that the list doesn't give. The word is the name, the version or the path.
- unknown kind: a vocabulary on the list uses a kind that none of those it can use brings. The word is the kind.
- clash: the vocabularies on the list can't be used together.

A specification that is run has results, one for each scenario: "passes", "isn't so" for a check that failed, or what
kept a step from being answered or done, and at which step.
