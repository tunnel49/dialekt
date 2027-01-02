# Changes

A Task holds what it changes in the specifications in one artifact on its issue, named `Change`, and a person or an agent
approves the Task together with it. The command `dialekt put` writes that change into the repository, so that nobody copies
it by hand, and so that ci can do the same again and compare.

Within one specification, a change shows what it changes with a mark in front of each rule and scenario, or of a whole
new feature. [changes.feature](changes.feature) says how. [files.feature](files.feature) says what a change has to look
like as files, and what `dialekt put` does with them.
