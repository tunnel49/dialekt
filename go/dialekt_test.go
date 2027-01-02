package dialekt

// The scenarios of dialekt/spec/go/go.feature. What they say is about go test, so each runs it in a small repository of
// its own, a copy of testdata/tally.

import (
	"fmt"
	"os"
	"os/exec"
	"path/filepath"
	"regexp"
	"slices"
	"strings"
	"testing"
	"time"
)

const (
	feature  = "dialekt/spec/tally/counting.feature"
	language = "dialekt/dsl/tally.yaml"
	code     = "spec_test.go"
)

// repository gives the folder of a new Go repository that uses this package.
func repository(t *testing.T) string {
	t.Helper()
	repo := t.TempDir()
	for _, file := range []string{feature, language, code} {
		text, err := os.ReadFile(filepath.Join("testdata/tally", file))
		if err != nil {
			t.Fatal(err)
		}
		write(t, repo, file, string(text))
	}
	here, err := os.Getwd()
	if err != nil {
		t.Fatal(err)
	}
	own, err := os.ReadFile("go.mod")
	if err != nil {
		t.Fatal(err)
	}
	mod := strings.Replace(string(own), "module github.com/tunnel49/dialekt/go", "module example.org/tally", 1)
	mod += "\nrequire github.com/tunnel49/dialekt/go v0.0.0\n"
	mod += fmt.Sprintf("\nreplace github.com/tunnel49/dialekt/go => %q\n", here)
	write(t, repo, "go.mod", mod)
	sum, err := os.ReadFile("go.sum")
	if err != nil {
		t.Fatal(err)
	}
	write(t, repo, "go.sum", string(sum))
	return repo
}

// write puts a file there that is an hour old, since Go's cache takes no run that read a newer one.
func write(t *testing.T, repo, file, text string) {
	t.Helper()
	path := filepath.Join(repo, file)
	if err := os.MkdirAll(filepath.Dir(path), 0o755); err != nil {
		t.Fatal(err)
	}
	if err := os.WriteFile(path, []byte(text), 0o644); err != nil {
		t.Fatal(err)
	}
	old := time.Now().Add(-time.Hour)
	for ; path != filepath.Dir(repo); path = filepath.Dir(path) {
		if err := os.Chtimes(path, old, old); err != nil {
			t.Fatal(err)
		}
	}
}

func change(t *testing.T, repo, file, from, to string) {
	t.Helper()
	text, err := os.ReadFile(filepath.Join(repo, file))
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(string(text), from) {
		t.Fatalf("%s has no %q", file, from)
	}
	write(t, repo, file, strings.Replace(string(text), from, to, 1))
}

// goTest runs go test in the repository, and gives what it says and whether it passed.
func goTest(t *testing.T, repo string, args ...string) (string, bool) {
	t.Helper()
	command := exec.CommandContext(t.Context(), "go", append([]string{"test"}, args...)...)
	command.Dir = repo
	command.Env = append(os.Environ(), "GOFLAGS=-mod=mod", "GOPROXY=off", "GOWORK=off")
	out, err := command.CombinedOutput()
	return string(out), err == nil
}

// tests gives the scenarios that ended like this, such as "PASS", by the names of their subtests.
func tests(out, ended string) []string {
	var all []string
	for _, found := range regexp.MustCompile(`--- `+ended+`: TestSpec/(\S+)`).FindAllStringSubmatch(out, -1) {
		all = append(all, found[1])
	}
	return all
}

func equal(t *testing.T, got []string, wanted ...string) {
	t.Helper()
	if !slices.Equal(got, wanted) {
		t.Errorf("got %q, and not %q", got, wanted)
	}
}

func contains(t *testing.T, out string, wanted ...string) {
	t.Helper()
	for _, w := range wanted {
		if !strings.Contains(out, w) {
			t.Errorf("%q isn't in:\n%s", w, out)
		}
	}
}

const (
	emptyInput = "task_55,slow/tally/counting/Empty_input"
	twoLines   = "task_551/tally/counting/Two_lines"
	oneLine    = "-/tally/counting/One_line"
)

// Scenario: Scenarios with and without tags
func TestScenariosWithAndWithoutTags(t *testing.T) {
	t.Parallel()
	out, passed := goTest(t, repository(t), "-v")
	if !passed {
		t.Fatal(out)
	}
	equal(t, tests(out, "PASS"), emptyInput, twoLines, oneLine)
}

// Scenario: A scenario that fails
func TestAScenarioThatFails(t *testing.T) {
	t.Parallel()
	repo := repository(t)
	change(t, repo, feature, "$n equals 1", "$n equals 7")
	out, passed := goTest(t, repo, "-v")
	if passed {
		t.Error("the run passes")
	}
	equal(t, tests(out, "FAIL"), oneLine)
	equal(t, tests(out, "PASS"), emptyInput, twoLines)
	contains(t, out, feature+":18: $n equals 7: isn't so", "$n: 1")
}

// Scenario: A function that the test file doesn't have
func TestAFunctionThatTheTestFileDoesntHave(t *testing.T) {
	t.Parallel()
	repo := repository(t)
	change(t, repo, code, `"count":`, `"counts":`)
	out, passed := goTest(t, repo)
	if passed {
		t.Error("the run passes")
	}
	contains(t, out, "tally v0: only in the page: count\n")
}

// Scenario: The scenarios of one Task
func TestTheScenariosOfOneTask(t *testing.T) {
	t.Parallel()
	out, passed := goTest(t, repository(t), "-v", "-run", `TestSpec/\btask_55\b`)
	if !passed {
		t.Fatal(out)
	}
	equal(t, tests(out, "PASS"), emptyInput)
}

// Scenario: A Task that no scenario has
func TestATaskThatNoScenarioHas(t *testing.T) {
	t.Parallel()
	out, passed := goTest(t, repository(t), "-run", `TestSpec/\btask_7\b`)
	if passed {
		t.Error("the run passes")
	}
	contains(t, out, "no scenario in dialekt/spec has the tag @task_7")
}

// Scenario: Without the slow ones
func TestWithoutTheSlowOnes(t *testing.T) {
	t.Parallel()
	out, passed := goTest(t, repository(t), "-v", "-short")
	if !passed {
		t.Fatal(out)
	}
	equal(t, tests(out, "SKIP"), emptyInput)
	equal(t, tests(out, "PASS"), twoLines, oneLine)
}

// An area in prose, which no language fits.
const prose = "Feature: houses\n\n  @task_7\n  Scenario: An empty house\n    Given a house nobody lives in\n    Then it is dark\n"

// elsewhere says in the test file that other tests cover these areas.
func elsewhere(t *testing.T, repo, areas string) {
	t.Helper()
	change(t, repo, code, "		}}\n	})", "		}}\n	}, dialekt.TestedElsewhere("+areas+"))")
}

// Scenario: An area that other tests cover
func TestAnAreaThatOtherTestsCover(t *testing.T) {
	t.Parallel()
	repo := repository(t)
	write(t, repo, "dialekt/spec/houses/houses.feature", prose)
	elsewhere(t, repo, `"houses"`)
	out, passed := goTest(t, repo, "-v")
	if !passed {
		t.Fatal(out)
	}
	equal(t, tests(out, "SKIP"), "task_7/houses/houses/An_empty_house")
	equal(t, tests(out, "PASS"), emptyInput, twoLines, oneLine)
	contains(t, out, "other tests cover its area")
}

// Scenario: An area in prose that nobody has named
func TestAnAreaInProseThatNobodyHasNamed(t *testing.T) {
	t.Parallel()
	repo := repository(t)
	write(t, repo, "dialekt/spec/houses/houses.feature", prose)
	out, passed := goTest(t, repo, "-v")
	if passed {
		t.Fatal(out)
	}
	equal(t, tests(out, "FAIL"), "task_7/houses/houses/An_empty_house")
}

// Scenario: A name that no area has
func TestANameThatNoAreaHas(t *testing.T) {
	t.Parallel()
	repo := repository(t)
	elsewhere(t, repo, `"houses"`)
	out, passed := goTest(t, repo)
	if passed {
		t.Fatal(out)
	}
	contains(t, out, "dialekt/spec has no area houses")
}

// Scenario: A changed specification
func TestAChangedSpecification(t *testing.T) {
	t.Parallel()
	repo := repository(t)
	// Go has a cache only for tests whose packages are named. cached runs them until they are in it, so that the next run
	// shows what a change does.
	cached := func() {
		t.Helper()
		goTest(t, repo, "./...")
		if out, _ := goTest(t, repo, "./..."); !strings.Contains(out, "(cached)") {
			t.Fatalf("nothing is in the cache: %s", out)
		}
	}
	again := func(what string) {
		t.Helper()
		if out, passed := goTest(t, repo, "./..."); strings.Contains(out, "(cached)") || !passed {
			t.Errorf("after %s: %s", what, out)
		}
	}
	cached()
	change(t, repo, feature, "Scenario: One line", "Scenario: One")
	again("a changed feature")
	cached()
	write(t, repo, "dialekt/spec/more/new.feature",
		"Feature: new\n  Uses:\n    data v0\n\n  Scenario: x\n    Then 1 equals 1\n")
	again("a new feature in a new area")
	cached()
	change(t, repo, language, "Counts lines", "Counts all lines")
	again("a changed language")
	cached()
	change(t, repo, code, "return dialekt.Answer", "_ = args\n\t\t\t\treturn dialekt.Answer")
	again("changed code")
}

// inFolder gives a git repository that has the Go repository in its folder tally, whose specification names its language
// from the git root.
func inFolder(t *testing.T) (git, tally string) {
	t.Helper()
	git = t.TempDir()
	tally = filepath.Join(git, "tally")
	if err := os.Rename(repository(t), tally); err != nil {
		t.Fatal(err)
	}
	if err := os.Mkdir(filepath.Join(git, ".git"), 0o755); err != nil {
		t.Fatal(err)
	}
	change(t, tally, feature, "/dialekt/dsl/", "/tally/dialekt/dsl/")
	return git, tally
}

// Scenario: Specifications in a folder of the repository
func TestSpecificationsInAFolderOfTheRepository(t *testing.T) {
	t.Parallel()
	git, tally := inFolder(t)
	out, passed := goTest(t, tally, "-v")
	if !passed {
		t.Fatal(out)
	}
	equal(t, tests(out, "PASS"), emptyInput, twoLines, oneLine)
	// In a worktree, .git is a file.
	if err := os.Remove(filepath.Join(git, ".git")); err != nil {
		t.Fatal(err)
	}
	write(t, git, ".git", "gitdir: elsewhere\n")
	if out, passed := goTest(t, tally, "-count=1"); !passed {
		t.Error(out)
	}
	// Go's cache follows a file that is named from above the module too.
	goTest(t, tally, "./...")
	if out, _ := goTest(t, tally, "./..."); !strings.Contains(out, "(cached)") {
		t.Fatalf("nothing is in the cache: %s", out)
	}
	change(t, tally, language, "Counts lines", "Counts all lines")
	if out, passed := goTest(t, tally, "./..."); strings.Contains(out, "(cached)") || !passed {
		t.Errorf("after a changed language: %s", out)
	}
}

// Scenario: A copy without git
func TestACopyWithoutGit(t *testing.T) {
	t.Parallel()
	repo := repository(t)
	if root := above(repo, ".git"); root != "" {
		t.Skipf("the folder for tests is in the git repository %s", root)
	}
	if out, passed := goTest(t, repo); !passed {
		t.Error(out)
	}
}

// Scenario: A language file outside the Go module
func TestALanguageFileOutsideTheModule(t *testing.T) {
	t.Parallel()
	git, tally := inFolder(t)
	text, err := os.ReadFile(filepath.Join(tally, language))
	if err != nil {
		t.Fatal(err)
	}
	write(t, git, "words/tally.yaml", string(text))
	change(t, tally, feature, "/tally/dialekt/dsl/", "/words/")
	if out, passed := goTest(t, tally); passed {
		t.Error("Go's cache would hide a change, and the run passes")
	} else {
		contains(t, out, filepath.Join("words", "tally.yaml")+" is outside the Go module", "-count=1")
	}
	if out, passed := goTest(t, tally, "-count=1"); !passed {
		t.Error(out)
	}
}

func TestSpecificationsOutsideTheModule(t *testing.T) {
	t.Parallel()
	repo := repository(t)
	for _, file := range []string{"go.mod", "go.sum", code} {
		if err := os.MkdirAll(filepath.Join(repo, "inner"), 0o755); err != nil {
			t.Fatal(err)
		}
		if err := os.Rename(filepath.Join(repo, file), filepath.Join(repo, "inner", file)); err != nil {
			t.Fatal(err)
		}
	}
	inner := filepath.Join(repo, "inner")
	if out, passed := goTest(t, inner); passed {
		t.Error("Go's cache would hide a change, and the run passes")
	} else {
		contains(t, out, "is outside the Go module", "-count=1")
	}
	if out, passed := goTest(t, inner, "-count=1"); !passed {
		t.Error(out)
	}
}

func TestAFeatureThatCantBeRead(t *testing.T) {
	t.Parallel()
	repo := repository(t)
	write(t, repo, "dialekt/spec/tally/bad.feature", "Feature: bad\n  Scenario: x\n    nonsense\n")
	out, passed := goTest(t, repo, "-v")
	if passed {
		t.Error("the run passes")
	}
	contains(t, out, "dialekt/spec/tally/bad.feature:3: nonsense: stray line")
	equal(t, tests(out, "PASS"), emptyInput, twoLines, oneLine)
}
