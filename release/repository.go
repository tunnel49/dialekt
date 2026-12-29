package main

import (
	"bytes"
	"errors"
	"fmt"
	"io"
	"os"
	"os/exec"
	"path/filepath"
	"strings"
)

// inPackage is where the Go package has the WebAssembly file. It is there only in a release.
const inPackage = "go/dialekt.wasm"

// numberFile has the major and minor of the next version. A pull request that adds or breaks something raises it.
const numberFile = "release/version"

// shipped is what a repository that uses dialekt gets: the Go package, with the WebAssembly file, and the Rust crates.
// Their tests and texts make no version. The file doesn't show every change in the crates, so their source counts too.
var shipped = []string{
	":(top)go", ":(top)crates", ":(top)Cargo.toml",
	":(top,exclude,glob)go/**/*_test.go", ":(top,exclude,glob)go/**/testdata/**",
	":(top,exclude,glob)crates/*/tests/**", ":(top,exclude,glob)**/*.md",
}

// repository is a clone of dialekt, at the commit that is to be released.
type repository struct {
	folder string
	out    io.Writer
	// check uses a release before anybody can get it. The first argument is a repository that has its tags.
	check func(from, version string, out io.Writer) error
}

// try makes a release of a version that nobody can mistake for a real one, and pushes nothing. It also refuses a number
// that no release could have.
func (r repository) try(file string) error {
	// From the origin, since ci has no tags on a pull request.
	refs, err := r.git("ls-remote", "--tags", "--refs", "origin")
	if err != nil {
		return err
	}
	var tags []string
	for _, ref := range strings.Fields(refs) {
		tags = append(tags, strings.TrimPrefix(ref, "refs/tags/"))
	}
	if _, err := r.next(latest(tags)); err != nil {
		return err
	}
	commit, err := r.withFile(file, "v0.0.0-trial")
	if err != nil {
		return err
	}
	_, err = r.prepare(commit, "v0.0.0-trial")
	return err
}

// publish releases the commit, unless it is in a release already or ships nothing else than the last one.
func (r repository) publish(file string) error {
	tags, err := r.git("tag", "--list")
	if err != nil {
		return err
	}
	last := latest(strings.Fields(tags))
	if last != (version{}) {
		base, err := r.git("merge-base", "HEAD", last.String())
		if err != nil {
			return err
		}
		head, err := r.git("rev-parse", "HEAD")
		if err != nil {
			return err
		}
		if base == head {
			fmt.Fprintf(r.out, "%s has this commit already\n", last)
			return nil
		}
	}
	next, err := r.next(last)
	if err != nil {
		return err
	}
	commit, err := r.withFile(file, next.String())
	if err != nil {
		return err
	}
	if last != (version{}) {
		changed, err := r.git(append([]string{"diff", "--name-only", "go/" + last.String(), commit, "--"}, shipped...)...)
		if err != nil {
			return err
		}
		if changed == "" {
			fmt.Fprintf(r.out, "nothing that is shipped has changed since %s, so there is no %s yet\n", last, next)
			return nil
		}
		fmt.Fprintf(r.out, "%s differs from %s in:\n%s\n", next, last, changed)
	}
	refs, err := r.prepare(commit, next.String())
	if err != nil {
		return err
	}
	// Both tags or none. git refuses one that is there already.
	if _, err := r.git(append([]string{"push", "--atomic", "origin"}, refs...)...); err != nil {
		return err
	}
	fmt.Fprintf(r.out, "%s is released\n", next)
	return nil
}

// next gives the version after this one, with the number that the commit has.
func (r repository) next(last version) (version, error) {
	number, err := r.git("show", "HEAD:"+numberFile)
	if err != nil {
		return last, err
	}
	return last.next(number)
}

// prepare checks the release from a copy, and gives what is to be pushed: the plain tag for the commit on main, and the
// Go package's for the one with the file, which no branch gets.
func (r repository) prepare(commit, version string) ([]string, error) {
	refs := []string{"HEAD:refs/tags/" + version, commit + ":refs/tags/go/" + version}
	from, err := os.MkdirTemp("", "release")
	if err != nil {
		return nil, err
	}
	defer os.RemoveAll(from)
	if _, err := r.git("init", "--quiet", "--bare", from); err != nil {
		return nil, err
	}
	// ci has no more than the last commit on a pull request.
	if _, err := r.git("-C", from, "config", "receive.shallowUpdate", "true"); err != nil {
		return nil, err
	}
	// One by one, since git fails with both at once from such a clone.
	for _, ref := range refs {
		if _, err := r.git("push", "--quiet", from, ref); err != nil {
			return nil, err
		}
	}
	return refs, r.check(from, version, r.out)
}

// withFile makes a commit on top of this one that adds the WebAssembly file. The working tree and its index stay as
// they are.
func (r repository) withFile(file, version string) (string, error) {
	file, err := filepath.Abs(file)
	if err != nil {
		return "", err
	}
	folder, err := os.MkdirTemp("", "index")
	if err != nil {
		return "", err
	}
	defer os.RemoveAll(folder)
	r.folder, err = r.git("rev-parse", "--show-toplevel")
	if err != nil {
		return "", err
	}
	blob, err := r.git("hash-object", "-w", "--no-filters", file)
	if err != nil {
		return "", err
	}
	index := []string{"GIT_INDEX_FILE=" + filepath.Join(folder, "index")}
	if _, err := r.gitWith(index, "read-tree", "HEAD"); err != nil {
		return "", err
	}
	if _, err := r.gitWith(index, "update-index", "--add", "--cacheinfo", "100644,"+blob+","+inPackage); err != nil {
		return "", err
	}
	tree, err := r.gitWith(index, "write-tree")
	if err != nil {
		return "", err
	}
	return r.git("-c", "user.name=github-actions[bot]",
		"-c", "user.email=41898282+github-actions[bot]@users.noreply.github.com",
		"commit-tree", "-p", "HEAD", "-m", "build: put dialekt "+version+" into the Go package", tree)
}

func (r repository) git(args ...string) (string, error) { return r.gitWith(nil, args...) }

// gitWith gives what git prints. An error has git's own message.
func (r repository) gitWith(env []string, args ...string) (string, error) {
	command := exec.Command("git", args...)
	command.Dir = r.folder
	command.Env = append(os.Environ(), env...)
	var errs bytes.Buffer
	command.Stderr = &errs
	out, err := command.Output()
	if err != nil {
		return "", errors.Join(fmt.Errorf("git %s: %w", strings.Join(args, " "), err), errors.New(errs.String()))
	}
	return strings.TrimSpace(string(out)), nil
}
