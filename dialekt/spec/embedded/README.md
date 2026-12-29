# Embedded

A program in another language can have dialekt inside it, as one WebAssembly file, so that a repository runs its
specifications with its own test command. dialekt then asks for nothing by itself: it hands back a question, and the
program goes on with the answer when it has one. [embedded.feature](embedded.feature) says what the program gets. The
scenarios are prose that nothing runs yet, so there is an ordinary test for each.

The form of the questions is described in [the code](../../../crates/dialekt-embedded/src/lib.rs), and those to the code
behind a sentence are the ones in [testbeds](../testbeds/README.md).
