## Summary

dialekt gets a command. You give it your specifications, the folder with the vocabularies that you approved, and the
command that starts your testbed. It reads everything first. If there is a mistake anywhere, it says so, and nothing has
been started. Otherwise it starts the testbed, asks its questions, and ends it again. What you see is short. When all is
well, it is one line that says how many scenarios pass. When something isn't, you see the file, the line, and what was
different. The one new idea is how the two programs find each other. The testbed takes any free port, and the first line
it prints says which. And it lives as long as its input is open. So no script has to choose a port, wait a few seconds
and hope, or clean up afterwards.

## Script

Setting: a terminal. A person has changed how lamps are switched on.

Actors: Narrator; Person; dialekt; Testbed, a small program beside the code for lamps.

### Scene 1: One line

**Person:** Run the lamps, please. This is how you start the testbed.

**dialekt:** I've read the specification. It has no mistakes. Testbed, where are you?

**Testbed:** At this address. I took the first port that was free.

**Narrator:** Three questions later, dialekt closes the line, and the testbed goes home.

**dialekt:** Three of three scenarios pass.

*Every scenario passes*

### Scene 2: Something is different

**Person:** Again, please. I changed something.

**dialekt:** Line eight. The label of the lamp was to be Sofa, and it isn't so. It is Desk.

**Person:** And the others?

**dialekt:** I ran them as well. One more was stopped, and one passes.

*Two of three are stopped*

### Scene 3: Nothing runs

**Person:** Now all of them.

**dialekt:** In the second file, line seven, it says litt. I don't know that word. And the third asks for a vocabulary
that isn't there.

**Person:** What about the first file?

**dialekt:** That one is fine, but I haven't run it. If I had, you would see a number that looks good, and it would be
about a third of what you asked for.

*Mistakes in two specifications*

## Decisions

1. **dialekt starts the testbed, and doesn't take an address.** An address would be less code here. But then every
   repository writes the same script to start the testbed, wait for it and end it, and each of them gets one of the
   three wrong at some point. The price is that a testbed that already runs somewhere can't be used. A small program that
   prints its address would do for that.
2. **The first line is the address.** The alternative is that dialekt chooses the port and passes it on. Between the
   choice and the use, another program can take it.
3. **The end of its input ends the testbed.** Every language can wait for that, it works through `go run` and a shell,
   and it also happens when dialekt is stopped by force. A signal reaches only the first program, and `go run` leaves the
   real one behind.
4. **No output of its own for each scenario that passes.** One line is enough when all is well, and what went wrong isn't
   lost among the rest.
5. **The folder of vocabularies is a setting, with no usual place.** Nobody has used it yet. A usual place can be added
   when two repositories have chosen the same.

This was tried before it was written. The trial runs this specification, and it ran a small specification 30 times with
a testbed in Go, started with `go run`, without a wrong result or a program left behind.
