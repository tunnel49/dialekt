## Summary

dialekt is written in Rust. The code that our first specifications are about is written in Go and TypeScript. So how
does a sentence in a specification reach that code? It asks. Beside the code runs a small program, the testbed, that
knows the words of its domain. For each step, dialekt sends it one question on the same machine, and gets one answer.
There are five kinds of questions, the same five that every module gets, and any language can answer them. So what could
go wrong? Almost everything about the line between them. The testbed can crash, or answer with half a sentence, or with
a page that says something broke. The danger is a check that something is not so, because silence looks a lot like no.
That is why only one form counts as an answer, and everything else stops the scenario. And one more thing. The testbed
never says which words exist. A person has approved those, in a text. If the testbed has other words, nothing runs.

## Script

Setting: a machine with two programs on it, and a line between them.

Actors: Narrator; dialekt, which runs a specification; Testbed, which knows about lamps.

### Scene 1: The first question

**dialekt:** Before we begin, which words do you have?

**Testbed:** Lamp. Is switched on. Is lit, or isn't.

**dialekt:** Those are the ones that I was given. Good. A new scenario, please.

**Testbed:** Call it number one.

**dialekt:** In number one, I need a lamp.

**Testbed:** Here it is. I call it zero.

**dialekt:** Is zero lit?

**Testbed:** No.

**Narrator:** The specification calls that lamp A. The testbed never learns that, and doesn't need to.

*The five questions*

### Scene 2: Silence

**dialekt:** Is the lamp lit?

**Narrator:** The testbed has crashed. The line is quiet.

**dialekt:** The specification says that it isn't lit. I have heard nothing that says otherwise.

**Narrator:** And there it is. The easiest mistake in the world.

**dialekt:** But I haven't heard that it is dark either. I have no answer, so the scenario stops.

*Replies that aren't*

### Scene 3: Other words

**dialekt:** Which words do you have?

**Testbed:** Lamp. Is switched on. And a new one: is glowing.

**dialekt:** Nobody has told me about glowing.

**Testbed:** It's much better than lit.

**dialekt:** Perhaps it is. Then let a person read it first. Until then I don't ask you anything.

*A testbed with other words*

## Who talks to whom

```mermaid
flowchart LR
  words["Vocabularies<br/>texts that a person approved"] --> dialekt
  spec["Specification"] --> dialekt["dialekt"]
  dialekt --> http["dialekt-http<br/>the module"]
  http <-->|"HTTP on the same machine"| testbed["Testbed<br/>in any language"]
  testbed --> core["The code that<br/>the specification is about"]
```

## Decisions

1. **An answer has one form, and holds nothing else.** `{"so": false, "warning": "…"}` could be read as no. But then the
   next testbed writes its errors in a word of its own, and "isn't lit" passes. The price is that a testbed can't add
   notes to an answer. It can print them.
2. **Done is said, not assumed.** An empty answer to "is switched on" could mean that the testbed didn't know what to
   do. A later "isn't lit" would then pass for the wrong reason.
3. **The words come from a text and are compared with the testbed.** If dialekt took them from the testbed, a change in
   its code would change the language that people read and approve, and nobody would have seen it.
4. **HTTP/1.0 by hand instead of a client from a package.** A client brings TLS, reuse of connections and time
   limits, and none of that is needed on one machine. JSON is another matter: its rules for text
   and numbers are easy to get almost right, so a known package does that.
5. **No time limit and no second try.** Both make the result depend on how busy the machine is. A testbed that hangs is
   ended by the job's own limit. The price is that the job then says less about which step it was.
6. **An error at the end counts.** Whatever the testbed couldn't tidy up is there when the next scenario begins.

This was tried before it was written. The trial ran dialekt's own specification with testbeds in Go and Deno, 400 times
in a row without a failure. An earlier version of the client failed now and then over the testbed in Go, since
it sent a request in many pieces. That is why the proposal has a limit about it.
