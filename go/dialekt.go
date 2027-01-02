// Package dialekt runs a repository's specifications as Go tests. A test file gives it the code behind the sentences:
//
//	func TestSpec(t *testing.T) {
//		dialekt.Run(t, func() dialekt.Languages {
//			return dialekt.Languages{"lamps v0": {"switch_on": switchOn}}
//		})
//	}
//
// What a sentence means is decided in dialekt itself, which is inside this package as WebAssembly. Here, questions and
// answers are only passed on.
package dialekt

import (
	"flag"
	"fmt"
	"io/fs"
	"os"
	"path/filepath"
	"regexp"
	"slices"
	"strings"
	"testing"
)

const specifications = "dialekt/spec"

// Languages has the functions of each language, by its name and version, such as "lamps v0". Without a version, it is
// the name alone.
type Languages map[string]Functions

// Functions has what a language calls, by the names in its file.
type Functions map[string]func(args []any) (Answer, error)

// Answer is one of these, whichever fits the sentence. An error in its place stops the scenario.
//
//	Answer{"done": true}               it did something
//	Answer{"value": 40}                what it gives or read
//	Answer{"thing": "1"}               a thing, by a text of its own
//	Answer{"things": []string{"1"}}    all things that fit
//	Answer{"so": true}                 whether a check is so
//
// An argument is a value: a string, a bool, nil, an int, a float64, a []any or a map[string]any. A thing is the text
// that it was given, and a new thing is a map[string]any of its fields.
type Answer map[string]any

// Option changes what Run does.
type Option func(*options)

type options struct{ elsewhere []string }

// TestedElsewhere names areas, which are folders below dialekt/spec, that have ordinary tests, such as those that are
// still prose. Their scenarios are skipped, and every other area runs.
func TestedElsewhere(areas ...string) Option {
	return func(o *options) { o.elsewhere = append(o.elsewhere, areas...) }
}

// Run runs every feature below dialekt/spec in the repository, each scenario as a subtest. Its name has the tags of the
// scenario, or "-", then its feature and its own name, so that go test's -run can pick by all of them. With -short,
// those with the tag @slow are skipped. begin is called for each scenario, so that nothing is left from another one.
func Run(t *testing.T, begin func() Languages, change ...Option) {
	t.Helper()
	var o options
	for _, c := range change {
		c(&o)
	}
	at, err := findLayout()
	if err != nil {
		t.Fatal(err)
	}
	features, err := findFeatures(at.folder)
	if err != nil {
		t.Fatal(err)
	}
	for _, area := range o.elsewhere {
		if !slices.ContainsFunc(features, func(file string) bool { return areaOf(file) == area }) {
			t.Errorf("%s has no area %s, which this test leaves to others", specifications, area)
		}
	}
	m, err := start(t.Context())
	if err != nil {
		t.Fatal(err)
	}
	defer m.close()

	var all []scenario
	for _, file := range features {
		found, err := m.scenarios(at.folder, file)
		if err != nil {
			t.Error(err)
		}
		all = append(all, found...)
	}
	// Running nothing would pass.
	for _, task := range regexp.MustCompile(`\btask_\d+`).FindAllString(picked(), -1) {
		if !slices.ContainsFunc(all, func(s scenario) bool { return slices.Contains(s.Tags, task) }) {
			t.Fatalf("no scenario in %s has the tag @%s", specifications, task)
		}
	}
	for _, s := range all {
		t.Run(s.test(), func(t *testing.T) {
			if slices.Contains(o.elsewhere, areaOf(s.file)) {
				t.Skip("other tests cover its area")
			}
			if testing.Short() && slices.Contains(s.Tags, "slow") {
				t.Skip("it has the tag @slow")
			}
			if err := m.run(at, s, begin()); err != nil {
				t.Error(err)
			}
		})
	}
}

// areaOf gives the folder below dialekt/spec that a feature is in.
func areaOf(file string) string {
	area, _, _ := strings.Cut(strings.TrimPrefix(file, specifications+"/"), "/")
	return area
}

// picked is what stands behind -run. A \b in front of a Task would hide where its name begins.
func picked() string {
	return strings.ReplaceAll(flag.Lookup("test.run").Value.String(), `\b`, " ")
}

// scenario is one of a feature, as dialekt tells it.
type scenario struct {
	Name string
	Line int
	Tags []string
	// file is the path of the feature from the folder with dialekt/spec, and text what is in it.
	file, text string
}

func (s scenario) test() string {
	tags := "-"
	if len(s.Tags) > 0 {
		tags = strings.Join(s.Tags, ",")
	}
	place := strings.TrimSuffix(strings.TrimPrefix(s.file, specifications+"/"), ".feature")
	return tags + "/" + place + "/" + s.Name
}

// layout says where a repository has what its specifications need.
type layout struct {
	// folder has dialekt/spec, and the paths in a specification begin at root.
	folder, root string
	// module is the folder of the Go module, or nothing.
	module string
}

// findLayout looks from this folder upwards. The nearest folder with specifications counts, and the nearest git root. In a
// copy without git, paths begin at the folder with the specifications.
func findLayout() (layout, error) {
	here, err := os.Getwd()
	if err != nil {
		return layout{}, err
	}
	at := layout{
		folder: above(here, specifications),
		// In a worktree, .git is a file.
		root:   above(here, ".git"),
		module: above(here, "go.mod"),
	}
	if at.folder == "" {
		return at, fmt.Errorf("there is no folder %s in %s or above it", specifications, here)
	}
	if at.root == "" {
		at.root = at.folder
	}
	return at, at.follows(filepath.Join(at.folder, specifications))
}

// above gives the nearest folder, from this one up, that has this in it, or nothing.
func above(folder, name string) string {
	for {
		if _, err := os.Stat(filepath.Join(folder, name)); err == nil {
			return folder
		}
		if folder == filepath.Dir(folder) {
			return ""
		}
		folder = filepath.Dir(folder)
	}
}

// follows refuses a path outside the Go module, unless Go's cache is off: Go wouldn't notice a change there.
func (at layout) follows(path string) error {
	if at.module == "" || uncached() {
		return nil
	}
	if inside, err := filepath.Rel(at.module, path); err == nil && filepath.IsLocal(inside) {
		return nil
	}
	return fmt.Errorf("%s is outside the Go module in %s, and Go's cache would hide its changes: "+
		"run go test with -count=1", path, at.module)
}

// uncached says whether -count was given, with which Go never uses its cache.
func uncached() bool {
	given := false
	flag.Visit(func(f *flag.Flag) { given = given || f.Name == "test.count" })
	return given
}

// findFeatures gives the paths of all features from this folder, in order. Go's cache notices each folder that is read
// here, so a new feature runs the tests again.
func findFeatures(folder string) ([]string, error) {
	var all []string
	below := filepath.Join(folder, specifications)
	err := filepath.WalkDir(below, func(path string, entry fs.DirEntry, err error) error {
		if err != nil || entry.IsDir() || filepath.Ext(path) != ".feature" {
			return err
		}
		file, err := filepath.Rel(folder, path)
		all = append(all, filepath.ToSlash(file))
		return err
	})
	if err == nil && len(all) == 0 {
		err = fmt.Errorf("there is no feature in %s", below)
	}
	return all, err
}

// read gives the text of a file below the root, and never of one outside it.
func read(root, file string) (string, error) {
	below, err := os.OpenRoot(root)
	if err != nil {
		return "", err
	}
	defer below.Close()
	text, err := below.ReadFile(strings.TrimPrefix(file, "/"))
	return string(text), err
}
