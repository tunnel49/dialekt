// Command release gives what is on main a version, and puts the compiled WebAssembly file into the Go package for it.
// ci runs it, with the file that its tests used:
//
//	release try <file>      makes a release that goes nowhere and uses it in a small Go repository
//	release publish <file>  does the same with the next version, and then pushes its two tags
//	release tell <title>    says what a pull request with this title releases when it is merged
//
// docs/design.md says how a release is made up.
package main

import (
	"fmt"
	"io"
	"os"
)

func main() {
	if err := run(os.Args[1:], os.Stdout); err != nil {
		fmt.Fprintln(os.Stderr, "release:", err)
		os.Exit(1)
	}
}

func run(args []string, out io.Writer) error {
	if len(args) != 2 {
		return fmt.Errorf("it takes try or publish and the WebAssembly file, or tell and a title")
	}
	r := repository{folder: ".", out: out, check: useIt}
	switch args[0] {
	case "try":
		return r.try(args[1])
	case "publish":
		return r.publish(args[1])
	case "tell":
		return r.tell(args[1])
	}
	return fmt.Errorf("it can't %s", args[0])
}
