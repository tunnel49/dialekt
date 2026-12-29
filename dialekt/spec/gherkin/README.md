# Gherkin

A specification is written in Gherkin, the format of Cucumber's feature files. dialekt has a small parser of its own for
it, which knows nothing about dialekt. [gherkin.feature](gherkin.feature) says which part of Gherkin it reads, and what
it tells about the rest.

The parser reads this specification too, and could hide its own faults that way. So an ordinary test also compares it
with Cucumber, on Cucumber's own files.
