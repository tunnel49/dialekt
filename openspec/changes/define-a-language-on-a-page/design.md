## Summary

A domain's language now stands on a page that anybody can read. For each sentence, the page says what it means in plain
words, and which function in the code answers for it. The function's arguments are named after the places in the sentence,
in the order the function wants them. Before anything runs, dialekt compares the page with the code. If a sentence has no
function, or a function has no sentence, you are told. So a mistake on the page is found at once, and not in the middle of
a scenario.

## The page of lending

This is the whole language of the sample `lend`, as it was tried:

```yaml
language: lending
version: v0
about: Who has borrowed what, and since when.

values:
  thing:
    means: What is lent.
    type: str
  person:
    means: Who has it.
    type: str
  day:
    means: A day in the calendar, written as 2026-11-06.
    type: str
  loans:
    means: A list with the thing, the person and the first day of each loan.
    type: seq

kinds:
  loan:
    means: One thing that one person has, from a day until it ends.
    fields: {thing: thing, person: person, since: day}
    calls: lend(thing, person, since)
  answer:
    means: What comes of trying to lend a thing or to give it back.
    fields: {refused: bool, reason: str}
    reads: read_answer(answer, field)

actions:
  the stored loans are:
    means: The loans are there already, as an earlier version of lend has stored them.
    block: loans
    calls: store(loans)
  <loan> ends:
    means: The thing is given back.
    calls: end(loan)
  the loans are read:
    means: Gives the loans that haven't ended, in the order they were made.
    gives: loans
    calls: read_loans()
  we try to lend <thing> to <person> on <day>:
    means: Makes a loan from that day, unless lend refuses it.
    gives: answer
    calls: try_to_lend(thing, person, day)
  we try to give back <thing>:
    means: Ends the loan of the thing, unless lend refuses it.
    gives: answer
    calls: try_to_give_back(thing)
```

The code hands its functions over by name, with nothing generated:

```rust
Code::new(include_str!("../lending.yaml"), Lender::new)
    .introduces("lend", Lender::lend)
    .gives("try_to_lend", Lender::try_to_lend)
```

## Decisions

1. **A place has a name and a type.** `<thing>` is short for a place that has the name of its type. `<first:thing>` has
   both. There is no space behind the colon, since YAML would end the key there.
2. **`day` is a name for a text, and isn't checked.** A specification has to be able to say 2026-11-31, to show that it is
   refused.
3. **The call has the order, and only names.** A fixed value in it would be something the sentence doesn't say.
4. **A kind points at its code too.** `calls` introduces a thing from its fields, and `reads` reads one of them. A kind
   without `calls`, such as an answer, can only come from a step. Today it could be introduced by mistake.
5. **A testbed over HTTP is asked in the same way.** It then never has to know a sentence, so a sentence can be reworded on
   the page alone.
6. **`means` is required.** The page is for people, and a sentence that nobody explained is what it is meant to prevent.

## What it doesn't notice

- Two arguments of the same type in the wrong order: `try_to_lend(person, thing, day)` is accepted.
- How many arguments a function takes is found out when it is called.
- In a `means`, YAML cuts off what follows a space and a `#`. A sentence can't be cut like that unnoticed.

The page was tried with `lend`'s own code before this was written. Its nine scenarios passed without a change, and so did a
sentence that joins two things, with its arguments the other way round. The page has 48 lines, where the text had 10. The
code behind it went from 173 lines to about 115. The scenarios of this change haven't been run.
