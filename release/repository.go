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

// repository is a clone of dialekt, at the commit that is to be released.
type repository struct {
	folder string
	out    io.Writer
	// check uses a release before anybody can get it. The first argument is a repository that has its tags.
	check func(from, version string, out io.Writer) error
}

// try makes a release of a version that nobody can mistake for a real one, and pushes nothing.
func (r repository) try(file string) error {
	_, err := r.prepare(file, "v0.0.0-trial")
	return err
}

// publish releases the commit, unless it is in a release already or nothing since the last one needs a version.
func (r repository) publish(file string) error {
	tags, err := r.git("tag", "--list")
	if err != nil {
		return err
	}
	last := latest(strings.Fields(tags))
	since := "HEAD"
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
		since = last.String() + "..HEAD"
	}
	titles, err := r.git("log", "--format=%s", since)
	if err != nil {
		return err
	}
	next, needed := last.next(strings.Split(titles, "\n"))
	if !needed {
		fmt.Fprintf(r.out, "nothing since %s needs a version:\n%s\n", last, titles)
		return nil
	}
	fmt.Fprintf(r.out, "%s is made up of:\n%s\n", next, titles)
	refs, err := r.prepare(file, next.String())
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

// prepare makes the commit with the file, checks the release from a copy, and gives what is to be pushed: the plain tag
// for the commit on main, and the Go package's for the new one, which no branch gets.
func (r repository) prepare(file, version string) ([]string, error) {
	commit, err := r.withFile(file, version)
	if err != nil {
		return nil, err
	}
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
