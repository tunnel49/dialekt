# dialekt

dialekt is a language for executable specifications: a specification is written in it, and that text is what runs
as the test. It knows no domain. What a domain can say comes from vocabularies, and a specification names the
ones it uses.

Its first goal is to run its own specification. So far there is `crates/gherkin`, which reads Gherkin files. [Its
specification](openspec/specs/gherkin/spec.md) says which part of Gherkin, and it knows nothing about dialekt.
