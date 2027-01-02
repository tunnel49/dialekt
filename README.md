# dialekt

dialekt is a language for executable specifications: a specification is written in it, and that text is what runs
as the test. It knows no domain. What a domain can say comes from vocabularies, and a specification names the
ones it uses.

```
Feature: lamps
  Uses:
    data v0
    lamps v0

  Scenario: two lamps
    Given a lamp with {watts: 40} -> $A
    And a lamp -> $B
    When $A is switched on
    Then $A is lit
    And $B isn't lit
    And $A.watts equals 40
```

The vocabulary `lamps v0` is a page in YAML. It has the kinds of things there are, what can be done with them, and what
can be asked about them. Each names the function in the code that answers for it, and the order of its arguments:

```yaml
language: lamps
version: v0
about: Lamps that can be switched on.
values:
  - name: is
    means: Whether it is so.
    choice: {is: true, isn't: false}
kinds:
  - name: lamp
    means: Something that shines when it is switched on.
    fields: {watts: number}
    calls: add_lamp(watts)
    reads: read_lamp(lamp, field)
actions:
  - sentence: <lamp> is switched on
    means: It is lit from then on.
    calls: switch_on(lamp)
checks:
  - sentence: <lamp> <is> lit
    means: It has been switched on.
    calls: check_lit(lamp, is)
```

`<lamp>` is short for `<lamp:lamp>`, a name and its type. Two of a kind need names of their own, as in
`<first:lamp> is brighter than <second:lamp>`.

A page can also have `values`: types of YAML's under a name of their own. A map says its `fields`, so a misspelled field,
such as `$bill.totl`, is told before anything runs. A list says what is in it, as in `type: seq(bill)` or `seq(any)`, and
so does a map whose names can be anything, as in `map(str)`:

```yaml
values:
  - name: bill
    means: What all lamps cost together.
    fields: {total: int, paid: str}
```

The code behind the page is a list of its functions. `Lamps` is what one scenario holds:

```rust
Code::new(include_str!("lamps.yaml"), Lamps::default)
    .introduces("add_lamp", Lamps::add)
    .reads("read_lamp", Lamps::read)
    .acts("switch_on", Lamps::switch_on)
    .checks("check_lit", Lamps::check_lit)
```

If the page calls a function that isn't there, or the other way round, nothing runs.

A page in the same repository as the specification needs no version. The specification names it by its path from the
root, and dialekt opens it:

```
Uses:
  data v0
  /words/lamps.yaml
```

Its code is then handed over with the name of the language alone, `Code::of("lamps", Lamps::default)`. The root is the
git root, or the one that is given to `dialekt::run_in`.

An arrow gives a name to what a step gives, and `$result` is always the latest result. A dot leads into
a thing or a value, and brackets to a place in a list, as in `$loans[0].thing`.

A module brings vocabularies and answers for them, and `Code` above is one. `dialekt::run` takes the modules and the text of a
specification, and gives the outcome of each scenario, or every error in the text. The vocabulary `data v0`, for
comparing values, comes with dialekt. The command `dialekt put 70 < change.md` takes the change of an approved Task,
which is the text of its artifact `Change`, and writes its files into the repository that it runs in, or tells every
error and writes nothing. It ends with 0, with 1 for errors in the change, and with 2 for a command line it can't read.

What a Task changes in a specification is written like the specification, with marks: `+` for a new rule or scenario,
`~` for one that replaces the one with the same name, and `x` for one that goes away. A whole new specification has
only a `+` in front of `Feature:`, and a `~` there replaces everything above the first rule and scenario.

```
Feature: lamps
  Rule: A lamp is lit once it has been switched on

    ~ Scenario: a new lamp
      Given a lamp with {watts: 40} -> $A
      Then $A isn't lit

    x Scenario: two lamps
```

`dialekt::change` takes the specification and such a change. It gives the new text, or everything in the change that
doesn't fit. [The specification of changes](dialekt/spec/changes/changes.feature) says the rest.

dialekt runs [its own specification](dialekt/spec/dialekt/README.md), which says all that the language can do. The test
that does it is in `crates/dialekt-command/tests/spec/`. The code is a proof of concept, and will be written again from the
specification.

A module can be written in any language. `dialekt_http::Testbed` asks a program on the same machine over HTTP, and that
program stands beside the code that the specification is about. It gets one question for each step:

```
POST /scenario/1
{"vocabulary": "lamps v0", "call": "check_lit", "args": [{"thing": "0"}, {"value": true}]}

{"so": true}
```

[The specification of `dialekt-http`](dialekt/spec/testbeds/testbeds.feature) has all the questions, and what counts
as an answer.

A Go repository runs its specifications with `go test`, each scenario as a subtest. One test file gives dialekt the code
behind the sentences:

```go
func TestSpec(t *testing.T) {
	dialekt.Run(t, func() dialekt.Languages {
		return dialekt.Languages{"tally v0": {
			"count": func(args []any) (dialekt.Answer, error) {
				return dialekt.Answer{"value": strings.Count(args[0].(string), "\n")}, nil
			},
		}}
	})
}
```

- `go test -run 'TestSpec/\btask_55\b'` runs the scenarios of one Task.
- `go test -short` leaves out those with the tag `@slow`.
- `dialekt.TestedElsewhere("billing")`, as one more argument of `dialekt.Run`, skips the area `billing`, which has ordinary
  tests. So a repository can give its specifications a language one area at a time.

`go get github.com/tunnel49/dialekt/go@latest` adds the package, and `go.mod` then names its version. Import it as
`github.com/tunnel49/dialekt/go`; its name is `dialekt`. [Its specification](dialekt/spec/go/go.feature) says the rest,
and [the design](docs/design.md#releases) says how a version comes about.

To work on the package in the folder [go](go/dialekt.go), build the file that it has inside first:

```
rustup target add wasm32-unknown-unknown
cargo build --release --package dialekt-embedded --target wasm32-unknown-unknown
cp target/wasm32-unknown-unknown/release/dialekt_embedded.wasm go/dialekt.wasm
```

That WebAssembly file can be inside a program in any language. It needs no files and no network: it hands back each
question, and the program goes on with the answer. [Its specification](dialekt/spec/embedded/embedded.feature) says what
such a program gets, and [the code](crates/dialekt-embedded/src/lib.rs) shows the messages.

`crates/gherkin` reads Gherkin files, and knows nothing about dialekt. [Its
specification](dialekt/spec/gherkin/gherkin.feature) says which part of Gherkin.
