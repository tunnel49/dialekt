## Summary

dialekt gets a command. You give it your specifications and the command that starts your testbed. The specifications say
where their pages are, so there is nothing more to give. dialekt reads everything first. If there is a mistake anywhere,
it says so, and nothing has been started. Otherwise it starts the testbed, asks its questions, and ends it again. When
all is well, you see one line that says how many scenarios pass. When something isn't, you see the file, the line, and
what was different. The testbed takes any free port, and the first line it prints says which. It lives as long as its
input is open. So no script has to choose a port, wait a few seconds and hope, or clean up afterwards.

## Script

**You:** Run the specification of lamps. This command starts the testbed.

**dialekt:** Two of three scenarios pass. In line eight, the label was to be Sofa, and it is Desk.

*Somebody misspells a word in one of three specifications.*

**dialekt:** In the second file, line seven, it says litt. I don't know that word. Nothing has run, not even the first
file, since its number would look like all is well.

## Decisions

1. **dialekt starts the testbed, and doesn't take an address.** An address would be less code here. But then every
   repository writes the same script to start the testbed, wait for it and end it, and each of them gets one of the
   three wrong at some point. The price is that a testbed that already runs somewhere can't be used. A small program
   that prints its address would do for that.
2. **The first line is the address.** The alternative is that dialekt chooses the port and passes it on. Between the
   choice and the use, another program can take it.
3. **The end of its input ends the testbed.** Every language can wait for that, it works through `go run` and a shell,
   and it also happens when dialekt is stopped by force. A signal reaches only the first program, and `go run` leaves
   the real one behind.
4. **No output of its own for each scenario that passes.** One line is enough when all is well, and what went wrong
   isn't lost among the rest.
5. **No folder of vocabularies.** This design had one until a page could be named by its path. Now each specification
   says which pages it uses, so a folder could only say something else.
6. **The word `run` comes first.** Without it, a second thing that the command can do would change how the first is
   written. Putting a Task's change into a specification is the next one.
7. **A root is always needed.** Without git, somebody has to give `--root-path`, also for a specification that names no
   path. That is rare, and one rule is easier to remember than two.

The whole specification was tried in code, on top of the build of dialekt#29, and all its scenarios pass. How a
testbed is started and ended is as in an earlier trial, which ran 30 times with a testbed in Go, started with `go
run`, without a wrong result or a program left behind. That wasn't repeated.
