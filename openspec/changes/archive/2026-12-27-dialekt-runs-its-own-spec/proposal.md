## Why

A specification in prose says what code has to do, but nobody runs it, so it and its tests can part without anyone
noticing. That has shown in Loom. The few of its specs that run are made of whole sentences, each with a function of its
own. Every new thing to say took a new sentence, and nothing kept two sentences from meaning the same or almost the
same.

dialekt replaces such a list with a small language. It knows no domain. A domain brings its words, each with a function,
and dialekt decides what combining them means. Before any other specification is written in it, it has to run its own: a
language that can't say what it does itself isn't ready to say it about something else.

Task: [dialekt#3](https://github.com/tunnel49/dialekt/issues/3), part of
[loom#284](https://github.com/tunnel49/loom/issues/284).

## What Changes

dialekt becomes a library that reads a specification, runs it, and gives a result for each scenario. A small vocabulary
for data comes with it. Its first specification is the one in this change, and a test runs it.

## Capabilities

### New Capabilities

- `dialekt`: how a specification is read, what a step in it means, and when a scenario passes.

### Modified Capabilities

None.

## The vocabularies

The scenarios need two domains. **dialekt's own, `dialekt v0`,** is the one that they are written in: specifications,
vocabularies, mistakes and results. The spec shows its whole text, and its Purpose says what the causes of a mistake
mean. A specification is given as a whole, as `text` or `OpenSpec text`, or as `scenarios`. Those stand in a feature
that uses `data v0`, `lamps v0` and `rooms v0`, so that the examples needn't repeat it. What can be read of it:

- **`mistakes`:** a row for each, in the order of the lines, with `at`, `word` and `cause`. `at` is the text of the step
  without its keyword, or of the whole line if it isn't a step, such as `Uses:` for a clash or an unknown kind. `word` is
  null where there is none.
- **`results`:** a row for each scenario, with `scenario`, `result` and `at`, the step where it stopped, or null.
- **`shown values`:** for each check that failed, a map from a name or a property, as the step has it, to its value.
- **`lines`:** the line numbers of the mistakes, or of the steps where scenarios stopped.

These four can't be given. They are errors before the specification has been read, or run.

**The data vocabulary, `data v0`,** is the one that other specifications will compare values with. Two values are equal
when they hold the same, piece by piece. An int and a float are compared as numbers, so `40` equals `40.0`. Two ints
are compared exactly, however large they are. When two types meet inside a seq or a map, null among them, the function
gives an error. This vocabulary is a file of its own beside the language, and uses only what any domain can use.

**The vocabularies `lamps v0`, `rooms v0` and `stage v0`** are only examples, since the specifications
inside the scenarios have to be about something. The spec shows their whole text too. Reading a property that a lamp or
a room didn't get is an error. A specification that is read finds these three, the data vocabulary, and those that
the scenario has introduced with a name.

## How a domain answers

A module is what brings the vocabularies of a domain and answers for them. dialekt asks every module the same five
things, and how it finds the answer is its own decision. `data v0` needs no system at all, another module calls code
directly, and a third can ask a program in another language over HTTP.

| dialekt asks the module to | It gives back |
|---|---|
| introduce a thing of a kind, with the properties in the step | the thing |
| do an action | nothing, or the thing or the value that the pattern calls new |
| answer a check | yes or no |
| find the things that fit | a list of things |
| read a property of a thing | a value or a thing |

- Each of the five can end in an error instead, which is a text.
- What comes back is what the vocabulary promises, or the step stops: a value of the type of that pattern or property, a
  thing where it names a kind, and nothing where it promises nothing. One case is let through. Where `<float>` is
  promised, an int is taken as that float, since most languages write 40.0 as 40 in JSON.
- dialekt tells the module when a scenario begins and when it has ended, also when a step stopped it. A module that a
  specification doesn't list isn't told. An error at the end fails the scenario, unless a step had failed it already.
- With each comes the vocabulary, with its version, and the pattern or the kind and property, as the vocabulary has it.
- What goes in either direction is a value of YAML's types, a thing, or a new thing with its properties. A thing is a
  text that the module chose itself. So nothing in it belongs to one programming language, and all of it fits in JSON.
- When a scenario begins, the module holds nothing from the last one.
- The vocabularies of one module know each other's things: a room of `rooms v0` gets a lamp of `lamps v0`.

HTTP is a ready-made way to do this, with a specification of its own. It is the next change after this one.

## Which words a specification uses

```text
Feature: lamps
  Uses:
    lamps v0
    rooms v0

  Scenario: two lamps
    Given a lamp $A
    And a lamp $B
    When $A is switched on
    Then $A is lit
    And $B isn't lit
```

- In a feature the list stands above the first scenario, in a `spec.md` under `## Purpose`, where archiving keeps it.
- A vocabulary is the language of a domain and is named after it, not after the tool or the interface through which its
  words reach the system. That stays in the code behind the steps.
- The version is that of the language, and it is written as Kubernetes writes its own: `v0`, `v1alpha1`, `v1beta1`,
  `v1`. It says how much may change. dialekt only looks for that name with that version, and draws no conclusion from
  it.
- The release of a vocabulary from another repository is pinned where that repository pins its other packages. One
  release can bring several versions, so specifications can move one at a time.
- A vocabulary of the same repository isn't pinned: it changes together with the specifications that use it.
- A new sentence in a vocabulary can never change what a specification means. At most it clashes, and that is told.
- Domains may use the same words. If any sentence or kind of two vocabularies clashes, the list is refused, whether or
  not a step uses it. One of them is then listed under a name, `stage v0 as theatre`, and every sentence of it says so:
  `on theatre: $B isn't lit`. The other one is written as before.
- `on theatre:` only chooses the vocabulary that its own step is read in. A thing keeps the kind that it was introduced
  with. A property can be read in any step, so `the colour of $B equals "red"` compares with the data vocabulary.

## How a step is written

- A name is `$` and letters or digits. The marker `$` stands in one place in the code, since it may change.
- The types of values are YAML's, as `yaml_serde` reads them: `<str>`, `<int>`, `<float>`, `<bool>`, `<seq>`, `<map>`.
  In a cell or a block, `09:30` and `2026-12-26` are strs. Only `<value>` takes null. On the step's line a str stands in
  double quotes, so that it can't be taken for a word of the pattern.
- What JSON can't hold is refused, so that a value reaches a module in any language as it was written: `.nan` and
  `.inf`, a map with a key that isn't a text, and YAML's tags.
- `<number>` takes an int or a float. So `<number> is greater than <number>` would be one pattern with one function. A
  function always gets the type that its pattern names, and for `<number>` that is one type, whatever was written.
  `<value>` takes any type and changes nothing.
- dialekt has no relation of its own between values, not even "equals". That is a word of the data vocabulary.
  "Equals" between a text and a number is refused before anything runs, in both wordings, since every `<value>` of
  one pattern takes the same type.
- "a lamp $A" introduces, with "an" before a vowel, and `$A` alone points. "The lamp $A" is refused, so there is one way
  to write it. A thing that no later step needs can go without a name. Properties follow "with", and are divided by a
  comma or "and": `a lamp $A with watts 40 and label "Desk"`.
- A property that a step doesn't give stays open: dialekt tells the function which ones were given, and fills in nothing.
- A step with a block or a table under it ends in `:`, and no other step does. The colon belongs to the pattern, as in
  `<value> equals: <value>`. So `<sign> says <str>` and `<sign> says: <str>` are two patterns, each with a function of
  its own. A colon has no other use, neither in a pattern nor in a step. In a string, a block or a cell it is ordinary
  text.
- Giving a property exists in both forms: `with label "Desk"` and `with label:`.
- A block has no label. A text of several lines begins with a line `|`, and the text stands indented under it. What the
  domain gets is the value, not how it was written.
- A table stands directly under its step, without a block around it. Our own specifications always write the line of
  dashes under the names, and dialekt reads a table without it too.
- A name can also hold a value. `the panel <str> is rendered as <new seq>` gives one a name, as in `is rendered as $t`.
  Then `$t equals "apa"` and `$t equals $apa` are both `<value> equals <value>`, with one function that gets the values
  and never learns which way they were written.
- A seq or a map is written out only in a block, so a `<seq>` on the line takes a name. If a function gives a value of
  another type than its pattern promises, the step fails.
- A property of a thing can stand wherever a value of its type can: `the watts of $A equals 40`, or `the watts of $A` in
  any other pattern. Nothing has to be written in a vocabulary for that. A property whose type is a kind stands where
  such a thing can.
- What every kind can do without a pattern is to be introduced, by a step of its own.
- Clauses clash when any text fits both, also through a number or a property. The check therefore
  compares what the patterns allow, not example sentences. A name fits a place for any kind or type, and so does a
  property, so `<lamp> is ready` and `<room> is ready` clash. So do `<str> equals <str>` and `<int> equals <int>`, which
  is what `<value>` is for.

## Limits to hold to

- The package `gherkin` reads features. Only the part that reads a file knows it, so that another form can take its
  place.
- A vocabulary is plain text. Reading a specification takes the vocabularies that there are, each as a name, a version
  and that text, and needs none of their functions. So a specification can be checked against words that nobody has
  built yet.
- A step that names what it finds stops when several things fit. So the function behind such a check gives back all that
  fit, and dialekt counts them. A domain can't settle it, since it never sees that a name was given.
- A check that isn't so shows the values that dialekt already holds, written as YAML, so that `40` and `"40"` differ to
  the eye. No domain has to do anything for it.
- A step under Then that isn't a check is refused, and so is one under an And that follows it. That is one test on a step
  that has been read already. Nothing else looks at the keyword.
- The function behind a check gives back its answer and an error, apart from each other. dialekt looks at the error
  first, so that "isn't lit" never passes because the lamp couldn't be read. The function behind an action gives back an
  error too, and so does the one that reads a property. dialekt's own functions follow this as well: "$S passes" is an
  error when nothing ran.
- dialekt passes on what a domain's function gives back for a thing and never looks into it. A function never sees the
  name that the specification gave a thing.
- Running gives back a result for each scenario as plain data. A test then fails with every scenario that stopped, the
  step, and why.
- Clauses that clash are always found, and those that don't are never refused. A test tries every pair of patterns up to
  two words long, against every sentence of that length, with an answer worked out in another way.
- Plain Rust, small, without macros of its own and without regular expressions, and no package is added. The code is to
  be written again in another language one day, so nothing that a specification or a module sees depends on Rust.
- The test of this spec reads `openspec/specs/dialekt/spec.md` when that is there, and otherwise the spec in this
  change's folder, `openspec/changes/dialekt-runs-its-own-spec/`. The change is archived in the pull request that builds
  it, and the test has to pass before and after that.

## Impact

- `crates/dialekt`, and nothing outside it. The factory builds it, after the package `gherkin`.
- The YAML parser is in `Cargo.toml` already, since the agent has no network. No workflow changes.
- A program that runs a specification from the command line comes with HTTP.
- Not in this change: a background for a `spec.md`, under its Purpose beside `Uses:`; a kind that is a list of fixed
  things, such as "the buy side"; pointing at the last thing without its name ("the lamp", "it"), "every", "greater
  than", time and outlines. They are dialekt's backlog.
