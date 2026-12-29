package main

import (
	"fmt"
	"io"
	"os"
	"os/exec"
	"path/filepath"
	"strings"
)

const (
	address = "https://github.com/tunnel49/dialekt"
	module  = "github.com/tunnel49/dialekt/go"
	// sample is a small Go repository with a specification, from the folder that this program runs in.
	sample = "../go/testdata/tally"
	// scenario is one of its subtests, which shows that the specification ran.
	scenario = "--- PASS: TestSpec/-/tally/counting/One_line"
)

// useIt gets the package as anybody would, in a Go repository that knows nothing else about dialekt, and runs its
// specification. Only the address leads to the repository that is given, and Go's public proxy never hears of it.
func useIt(from, version string, out io.Writer) error {
	folder, err := os.MkdirTemp("", "use")
	if err != nil {
		return err
	}
	defer os.RemoveAll(folder)
	repo := filepath.Join(folder, "repo")
	if err := os.CopyFS(repo, os.DirFS(sample)); err != nil {
		return err
	}
	env := append(os.Environ(),
		"GOPRIVATE="+module,
		"GOWORK=off",
		// A cache of its own, so that nothing stays there under this version.
		"GOMODCACHE="+filepath.Join(folder, "cache"),
		"GOFLAGS=-modcacherw",
		"GIT_CONFIG_COUNT=1",
		"GIT_CONFIG_KEY_0=url."+from+".insteadOf",
		"GIT_CONFIG_VALUE_0="+address,
	)
	for _, args := range [][]string{
		{"mod", "init", "example.org/tally"},
		{"get", module + "@" + version},
		{"test", "-v", "./..."},
	} {
		command := exec.Command("go", args...)
		command.Dir, command.Env = repo, env
		said, err := command.CombinedOutput()
		fmt.Fprintf(out, "go %s\n%s", strings.Join(args, " "), said)
		if err != nil {
			return fmt.Errorf("go %s: %w", strings.Join(args, " "), err)
		}
		if args[0] == "test" && !strings.Contains(string(said), scenario) {
			return fmt.Errorf("go test didn't run the specification")
		}
	}
	return nil
}
