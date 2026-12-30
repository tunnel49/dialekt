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

// try makes a release of a version that nobody can mistake for a real one, and pushes nothing.
func (r repository) try(file string) error {
	commit, err := r.withFile(file, "v0.0.0-trial")
	if err != nil {
		return err
	}
	_, err = r.prepare(commit, "v0.0.0-trial")
	return err
}

// tell says what a pull request releases if it is merged with this title. The commit is the one that GitHub makes of
// main and the pull request, with main as its first parent. The WebAssembly file isn't built for this, so a new version
// of a package or of Rust is told as a maybe.
func (r repository) tell(title string) error {
	last, err := r.last()
	if err != nil {
		return err
	}
	titles, err := r.titles(last, "HEAD^1")
	if err != nil {
		return err
	}
	next, needed := last.next(append(titles, title))
	own, err := r.changed("HEAD^1", "HEAD")
	if err != nil {
		return err
	}
	changed := own
	if last != (version{}) {
		if changed, err = r.changed(last.String(), "HEAD"); err != nil {
			return err
		}
	}
	says := "The merge releases " + next.String()
	switch {
	case !needed:
		says = "The merge releases nothing."
	case changed != "":
		says += ", for good."
	default:
		says += " only if it changes the WebAssembly file, such as with a new version of a package. Else it releases nothing."
	}
	level := "notice"
	if _, asks := last.next([]string{title}); !asks && own != "" {
		level = "warning"
		says += " This title asks for no version, but the pull request changes what is shipped: " +
			strings.ReplaceAll(own, "\n", ", ") + ". If the repositories that use dialekt notice it, the title begins with fix or " +
			"feat, or has a ! when it breaks something."
	}
	// GitHub shows such a line on the pull request.
	fmt.Fprintf(r.out, "::%s title=Release::%s\n", level, says)
	return nil
}

// publish releases the commit, unless it is in a release already, no title since the last one asks for a version, or it
// ships nothing else than the last one.
func (r repository) publish(file string) error {
	last, err := r.last()
	if err != nil {
		return err
	}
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
	titles, err := r.titles(last, "HEAD")
	if err != nil {
		return err
	}
	since := strings.Join(titles, "\n")
	next, needed := last.next(titles)
	if !needed {
		fmt.Fprintf(r.out, "no title since %s asks for a version:\n%s\n", last, since)
		return nil
	}
	commit, err := r.withFile(file, next.String())
	if err != nil {
		return err
	}
	if last != (version{}) {
		changed, err := r.changed("go/"+last.String(), commit)
		if err != nil {
			return err
		}
		if changed == "" {
			fmt.Fprintf(r.out, "nothing that is shipped has changed since %s, so there is no %s yet:\n%s\n", last, next, since)
			return nil
		}
		fmt.Fprintf(r.out, "%s differs from %s in:\n%s\n", next, last, changed)
	}
	fmt.Fprintf(r.out, "%s is made up of:\n%s\n", next, since)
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

// last gives the newest version that this clone knows.
func (r repository) last() (version, error) {
	tags, err := r.git("tag", "--list")
	return latest(strings.Fields(tags)), err
}

// titles gives those of the commits up to this one that the last version doesn't have.
func (r repository) titles(last version, commit string) ([]string, error) {
	if last != (version{}) {
		commit = last.String() + ".." + commit
	}
	titles, err := r.git("log", "--format=%s", commit)
	return strings.Split(titles, "\n"), err
}

// changed gives the files that are shipped and that differ between the two.
func (r repository) changed(from, to string) (string, error) {
	return r.git(append([]string{"diff", "--name-only", from, to, "--"}, shipped...)...)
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
