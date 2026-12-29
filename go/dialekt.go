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

// Run runs every feature below dialekt/spec in the repository, each scenario as a subtest. Its name has the tags of the
// scenario, or "-", then its feature and its own name, so that go test's -run can pick by all of them. With -short,
// those with the tag @slow are skipped. begin is called for each scenario, so that nothing is left from another one.
func Run(t *testing.T, begin func() Languages) {
	t.Helper()
	root, err := findRoot()
	if err != nil {
		t.Fatal(err)
	}
	features, err := findFeatures(root)
	if err != nil {
		t.Fatal(err)
	}
	m, err := start(t.Context())
	if err != nil {
		t.Fatal(err)
	}
	defer m.close()

	var all []scenario
	for _, file := range features {
		found, err := m.scenarios(root, file)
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
			if testing.Short() && slices.Contains(s.Tags, "slow") {
				t.Skip("it has the tag @slow")
			}
			if err := m.run(root, s, begin()); err != nil {
				t.Error(err)
			}
		})
	}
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
	// file is the path of the feature from the root, and text what is in it.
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

// findRoot gives the nearest folder, from this one up, that has specifications.
func findRoot() (string, error) {
	here, err := os.Getwd()
	if err != nil {
		return "", err
	}
	module := ""
	for folder := here; ; folder = filepath.Dir(folder) {
		if _, err := os.Stat(filepath.Join(folder, "go.mod")); err == nil && module == "" {
			module = folder
		}
		if info, err := os.Stat(filepath.Join(folder, specifications)); err == nil && info.IsDir() {
			if module != "" && module != folder && !uncached() {
				return "", fmt.Errorf("%s in %s is outside the Go module in %s, and Go's cache would hide its changes: "+
					"run go test with -count=1", specifications, folder, module)
			}
			return folder, nil
		}
		if folder == filepath.Dir(folder) {
			return "", fmt.Errorf("there is no folder %s in %s or above it", specifications, here)
		}
	}
}

// uncached says whether -count was given, with which Go never uses its cache.
func uncached() bool {
	given := false
	flag.Visit(func(f *flag.Flag) { given = given || f.Name == "test.count" })
	return given
}

// findFeatures gives the paths of all features from the root, in order. Go's cache notices each folder that is read
// here, so a new feature runs the tests again.
func findFeatures(root string) ([]string, error) {
	var all []string
	below := filepath.Join(root, specifications)
	err := filepath.WalkDir(below, func(path string, entry fs.DirEntry, err error) error {
		if err != nil || entry.IsDir() || filepath.Ext(path) != ".feature" {
			return err
		}
		file, err := filepath.Rel(root, path)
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
	folder, err := os.OpenRoot(root)
	if err != nil {
		return "", err
	}
	defer folder.Close()
	text, err := folder.ReadFile(strings.TrimPrefix(file, "/"))
	return string(text), err
}
