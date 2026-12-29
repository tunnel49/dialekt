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

func TestTheTitlesGiveTheNumber(t *testing.T) {
	last := version{0, 3, 1}
	for titles, wanted := range map[string]string{
		"feat: x":                       "v0.4.0",
		"feat(go): x":                   "v0.4.0",
		"revert: x":                     "v0.4.0",
		"refactor!: x":                  "v0.4.0",
		"chore(deps)!: x":               "v0.4.0",
		"fix(run): x":                   "v0.3.2",
		"perf: x":                       "v0.3.2",
		"docs: x\nfix: x\nfix: y":       "v0.3.2",
		"fix: x\nfeat: x\nfeat: y":      "v0.4.0",
		"docs: feat: x":                 "",
		"chore: x\nrefactor: x\nci: x":  "",
		"test: x\nbuild: x\ndocs(a): x": "",
		"Initial commit":                "",
		"":                              "",
	} {
		next, needed := last.next(strings.Split(titles, "\n"))
		if got := next.String(); needed != (wanted != "") || needed && got != wanted {
			t.Errorf("%q gives %s, %v, and not %q", titles, got, needed, wanted)
		}
	}
	if next, _ := (version{}).next([]string{"feat: x"}); next.String() != "v0.1.0" {
		t.Errorf("the first one is %s", next)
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

// merge puts a commit with this title on main.
func (h history) merge(title string) {
	h.Helper()
	h.do("commit", "--quiet", "--allow-empty", "-m", title)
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
	h.merge("feat: x")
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

func TestAReleaseHoldsEverythingSinceTheLast(t *testing.T) {
	h := begin(t)
	h.merge("feat: x")
	h.release()
	h.merge("docs: x")
	h.release()
	h.tags("v0.1.0", "go/v0.1.0")
	h.merge("fix: x")
	h.release()
	h.tags("v0.1.0", "go/v0.1.0", "v0.1.1", "go/v0.1.1")
	h.merge("feat: y")
	h.merge("fix: y")
	h.release()
	h.tags("v0.1.0", "go/v0.1.0", "v0.1.1", "go/v0.1.1", "v0.2.0", "go/v0.2.0")
}

func TestACommitThatIsReleasedAlready(t *testing.T) {
	h := begin(t)
	h.merge("feat: x")
	h.merge("feat: y")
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
	h.merge("feat: x")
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
	h.merge("feat: x")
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
	h.merge("feat: x")
	h.merge("feat: y")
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
	h.merge("feat: x")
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
