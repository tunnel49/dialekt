# Tasks

A Task holds what it changes in the specifications in one artifact on its issue, named `Change`, and a person or an agent
approves the Task together with it. The command `dialekt put` writes that change into the repository, so that nobody copies
it by hand, and so that ci can do the same again and compare. [tasks.feature](tasks.feature) says what a change has to look
like for that.
