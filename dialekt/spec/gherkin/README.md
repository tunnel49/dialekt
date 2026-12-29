# Gherkin

A specification is written in Gherkin, the format of Cucumber's feature files. dialekt has a small parser of its own for
it, which knows nothing about dialekt. [gherkin.feature](gherkin.feature) says which part of Gherkin it reads, and what
it tells about the rest. The scenarios are prose that nothing runs yet, so there is an ordinary test for each.
