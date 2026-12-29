package main

import (
	"bytes"
	"errors"
	"io"
	"os"
	"path/filepath"
	"slices"
	"strings"
	"testing"
)

func TestTheCheckedInNumberAndTheFirstFreePatch(t *testing.T) {
	last := version{0, 3, 1}
	for number, wanted := range map[string]string{
		"0.3\n": "v0.3.2",
		"0.4\n": "v0.4.0",
		"0.10":  "v0.10.0",
		"1.0\n": "v1.0.0",
	} {
		if next, err := last.next(number); err != nil || next.String() != wanted {
			t.Errorf("%q gives %s, %v, and not %s", number, next, err, wanted)
		}
	}
	for number, wanted := range map[string]string{
		"0.2\n":   "release/version has 0.2, which is lower than the last version, v0.3.1",
		"0.4.1\n": "not a major and a minor",
		"v0.4\n":  "not a major and a minor",
		"0.04\n":  "not a major and a minor",
		"":        "not a major and a minor",
	} {
		if next, err := last.next(number); err == nil || !strings.Contains(err.Error(), wanted) {
			t.Errorf("%q gives %s, %v", number, next, err)
		}
	}
	if next, err := (version{}).next("0.1\n"); err != nil || next.String() != "v0.1.0" {
		t.Errorf("the first one is %s, %v", next, err)
	}
}

func TestTheLatestVersion(t *testing.T) {
	tags := []string{"v0.9.0", "v0.10.0", "v0.2.11", "go/v0.11.0", "v0.12.0-trial", "v9", "other"}
	if got := latest(tags); got != (version{0, 10, 0}) {
		t.Errorf("got %s", got)
	}
	if got := latest(nil); got != (version{}) {
		t.Errorf("got %s", got)
	}
}

// history is a clone with its origin, in which releases are made.
type history struct {
	*testing.T
	repository
	origin, file string
	said         *bytes.Buffer
}

func begin(t *testing.T) history {
	t.Helper()
	folder := t.TempDir()
	h := history{T: t, said: &bytes.Buffer{}}
	h.origin, h.file = filepath.Join(folder, "origin"), filepath.Join(folder, "built.wasm")
	clone := filepath.Join(folder, "clone")
	if err := os.Mkdir(clone, 0o755); err != nil {
		t.Fatal(err)
	}
	if err := os.WriteFile(h.file, []byte("\x00asm\r\n"), 0o644); err != nil {
		t.Fatal(err)
	}
	h.repository = repository{folder: clone, out: h.said, check: func(string, string, io.Writer) error { return nil }}
	h.do("init", "--quiet", "--bare", h.origin)
	h.do("init", "--quiet", "--initial-branch=main")
	h.do("remote", "add", "origin", h.origin)
	h.merge(numberFile, "0.1\n")
	return h
}

func (h history) do(args ...string) string {
	h.Helper()
	args = append([]string{"-c", "user.name=x", "-c", "user.email=x@example.org", "-c", "commit.gpgsign=false"}, args...)
	out, err := h.git(args...)
	if err != nil {
		h.Fatal(err)
	}
	return out
}

// merge puts a commit on main that writes this text to a file.
func (h history) merge(file, text string) {
	h.Helper()
	path := filepath.Join(h.folder, file)
	if err := os.MkdirAll(filepath.Dir(path), 0o755); err != nil {
		h.Fatal(err)
	}
	if err := os.WriteFile(path, []byte(text), 0o644); err != nil {
		h.Fatal(err)
	}
	h.do("add", "--all")
	// The title asks for a big release, and plays no part.
	h.do("commit", "--quiet", "-m", "feat!: "+file)
	h.do("push", "--quiet", "origin", "main")
}

func (h history) release() {
	h.Helper()
	h.do("fetch", "--quiet", "--tags", "origin")
	if err := h.publish(h.file); err != nil {
		h.Fatal(err)
	}
}

// tags compares the tags that the origin has.
func (h history) tags(wanted ...string) {
	h.Helper()
	slices.Sort(wanted)
	got := strings.Fields(h.do("-C", h.origin, "tag", "--list"))
	slices.Sort(got)
	if !slices.Equal(got, wanted) {
		h.Errorf("the tags are %q, and not %q", got, wanted)
	}
}

func TestAReleaseHasTheFileOutsideEveryBranch(t *testing.T) {
	h := begin(t)
	main := h.do("rev-parse", "HEAD")
	h.release()
	h.tags("v0.1.0", "go/v0.1.0")
	at := func(ref string) string { return h.do("-C", h.origin, "rev-parse", ref) }
	if at("v0.1.0") != main || at("main") != main || at("go/v0.1.0^") != main {
		t.Error("the tag v0.1.0, main and the commit under go/v0.1.0 aren't the same")
	}
	if got := h.do("-C", h.origin, "diff", "--name-only", main, "go/v0.1.0"); got != inPackage {
		t.Errorf("the release changes %q", got)
	}
	if got, want := at("go/v0.1.0:"+inPackage), h.do("hash-object", "--no-filters", h.file); got != want {
		t.Error("the file isn't the one that was built")
	}
	if got := h.do("status", "--porcelain"); got != "" {
		t.Errorf("the clone has changes: %s", got)
	}
}

func TestOnlyWhatIsShippedMakesAVersion(t *testing.T) {
	for file, wanted := range map[string]bool{
		"go/dialekt.go":                     true,
		"go/go.mod":                         true,
		"crates/dialekt/src/change.rs":      true,
		"crates/dialekt/Cargo.toml":         true,
		"crates/new/build.rs":               true,
		"Cargo.toml":                        true,
		"go/dialekt_test.go":                false,
		"go/testdata/tally/spec_test.go":    false,
		"crates/dialekt/tests/lamps/a.yaml": false,
		"crates/dialekt/README.md":          false,
		"README.md":                         false,
		"docs/design.md":                    false,
		".github/workflows/ci.yaml":         false,
		"release/main.go":                   false,
		"dialekt/spec/go/go.feature":        false,
	} {
		t.Run(file, func(t *testing.T) {
			t.Parallel()
			h := begin(t)
			h.release()
			h.said.Reset()
			h.merge(file, "x")
			h.release()
			if wanted {
				h.tags("v0.1.0", "go/v0.1.0", "v0.1.1", "go/v0.1.1")
				if !strings.Contains(h.said.String(), "v0.1.1 differs from v0.1.0 in:\n"+file+"\n") {
					t.Error(h.said)
				}
				return
			}
			h.tags("v0.1.0", "go/v0.1.0")
			if !strings.Contains(h.said.String(), "nothing that is shipped has changed since v0.1.0") {
				t.Error(h.said)
			}
		})
	}
}

func TestAnotherWebAssemblyFileMakesAVersion(t *testing.T) {
	h := begin(t)
	h.release()
	h.merge("Cargo.lock", "x")
	if err := os.WriteFile(h.file, []byte("\x00asm other"), 0o644); err != nil {
		t.Fatal(err)
	}
	h.release()
	h.tags("v0.1.0", "go/v0.1.0", "v0.1.1", "go/v0.1.1")
}

func TestARaisedNumberWaitsForAChange(t *testing.T) {
	h := begin(t)
	h.release()
	h.merge(numberFile, "0.2\n")
	h.release()
	h.tags("v0.1.0", "go/v0.1.0")
	h.merge("go/dialekt.go", "x")
	h.release()
	h.tags("v0.1.0", "go/v0.1.0", "v0.2.0", "go/v0.2.0")
}

func TestALowerNumberIsRefused(t *testing.T) {
	h := begin(t)
	h.merge(numberFile, "0.2\n")
	h.release()
	h.merge(numberFile, "0.1\n")
	if err := h.try(h.file); err == nil || !strings.Contains(err.Error(), "lower than the last version, v0.2.0") {
		t.Errorf("got %v", err)
	}
	h.do("fetch", "--quiet", "--tags", "origin")
	if err := h.publish(h.file); err == nil || !strings.Contains(err.Error(), "lower than the last version, v0.2.0") {
		t.Errorf("got %v", err)
	}
	h.tags("v0.2.0", "go/v0.2.0")
}

func TestACommitThatIsReleasedAlready(t *testing.T) {
	h := begin(t)
	h.merge("go/dialekt.go", "x")
	h.release()
	h.release()
	h.do("checkout", "--quiet", "HEAD^")
	h.release()
	h.tags("v0.1.0", "go/v0.1.0")
	if !strings.Contains(h.said.String(), "v0.1.0 has this commit already") {
		t.Error(h.said)
	}
}

func TestAFailureLeavesNoTag(t *testing.T) {
	h := begin(t)
	h.check = func(from, version string, _ io.Writer) error {
		if got := h.do("-C", from, "tag", "--list"); got != "go/v0.1.0\nv0.1.0" || version != "v0.1.0" {
			t.Errorf("%s is checked with the tags %q", version, got)
		}
		return errors.New("it doesn't work")
	}
	if err := h.publish(h.file); err == nil || err.Error() != "it doesn't work" {
		t.Errorf("got %v", err)
	}
	h.tags()
}

func TestATagThatIsThereAlready(t *testing.T) {
	h := begin(t)
	// Only one of the two, and this clone doesn't know it.
	h.do("commit", "--quiet", "--allow-empty", "-m", "other")
	h.do("push", "--quiet", "origin", "HEAD:refs/tags/go/v0.1.0")
	h.do("reset", "--quiet", "--hard", "HEAD^")
	if err := h.publish(h.file); err == nil || !strings.Contains(err.Error(), "go/v0.1.0") {
		t.Errorf("got %v", err)
	}
	h.tags("go/v0.1.0")
}

func TestATrialInACloneWithOnlyTheLastCommit(t *testing.T) {
	h := begin(t)
	h.merge("go/dialekt.go", "x")
	shallow := filepath.Join(t.TempDir(), "shallow")
	h.do("clone", "--quiet", "--depth=1", "--branch=main", "file://"+h.origin, shallow)
	h.folder = shallow
	h.check = func(from, _ string, _ io.Writer) error {
		if got := h.do("-C", from, "tag", "--list"); got != "go/v0.0.0-trial\nv0.0.0-trial" {
			t.Errorf("the copy has the tags %q", got)
		}
		return nil
	}
	if err := h.try(h.file); err != nil {
		t.Error(err)
	}
}

func TestATrialPushesNothing(t *testing.T) {
	h := begin(t)
	checked := ""
	h.check = func(_, version string, _ io.Writer) error {
		checked = version
		return nil
	}
	if err := h.try(h.file); err != nil {
		t.Fatal(err)
	}
	if checked != "v0.0.0-trial" {
		t.Errorf("checked %q", checked)
	}
	h.tags()
}
