## Summary

Before dialekt can understand a specification, somebody has to read it off the page. Which line is a heading? Which one
is a step? Where does the table end? That is all this part does. It is small, and it knows nothing about what the words
mean. Why write it ourselves? Because the parser that exists for our programming language gives up at the first mistake,
and sometimes points at the wrong line. Ours goes on to the end, and tells you every line that it couldn't read. And how
do we know that it still reads Gherkin, and not something that only looks like it? The people behind Gherkin have a pile
of test files. For each one, ours has to give the same answer as theirs, or say no. It may never quietly read something
else. If you say yes, dialekt gets a parser that does less than the others, and tells you more.

## Script

Setting: a reading room. Actors: Narrator; Writer, with a specification; Reader, who reads it off the page.

### Scene 1: Everything at once

**Writer:** Here is my specification. I was in a hurry.

**Reader:** Line eight says "Givn". Line twelve says "Thn". And the last row of your table has one cell too few.

**Writer:** All of that in one go?

**Reader:** Would you rather have come back three times?

*Every line that can't be read is told*

### Scene 2: Not here

**Writer:** I put a tag on this scenario. That is good Gherkin.

**Reader:** It is. I don't have tags.

**Writer:** You could have skipped it.

**Reader:** Then you would believe that it did something.

*What isn't covered is refused by name*

## Decisions

1. **A parser of our own instead of a finished one.** Cucumber has none for Rust. The community's reads most of it, but
   in a trial it told one of two misspelled keywords, and the wrong line for a short table row. The price is about 200
   lines to look after.
2. **It refuses what it doesn't cover.** The first trial version took an outline for free text, and its scenarios
   disappeared without a word. Cucumber's test files showed it. A refusal can later become a feature, and nobody has
   come to rely on the silence.
3. **Cucumber's test files decide what Gherkin is.** In the trial, 13 of the 53 good files were read alike and 40 were
   refused. None was read in another way, and all twelve bad ones were refused.
