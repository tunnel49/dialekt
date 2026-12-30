package dialekt

import (
	"errors"
	"reflect"
	"strconv"
	"strings"
	"testing"
)

type lamp struct {
	fields     map[string]any
	lit        bool
	neighbours []string
}

// lamps answers with every kind of answer there is, and looks at the types of what it gets.
func lamps(t *testing.T) func() Languages {
	return func() Languages {
		var all []*lamp
		put := func(fields map[string]any) string {
			all = append(all, &lamp{fields: fields})
			return strconv.Itoa(len(all) - 1)
		}
		of := func(thing any) *lamp {
			i, _ := strconv.Atoi(thing.(string))
			return all[i]
		}
		return Languages{"lamps v0": {
			"add_lamp": func(a []any) (Answer, error) {
				if more := []any{1, 1.5, nil}; a[2] != nil && !reflect.DeepEqual(a[2], more) {
					t.Errorf("got %#v, and not %#v", a[2], more)
				}
				return Answer{"thing": put(map[string]any{"watts": a[0], "label": a[1], "more": a[2]})}, nil
			},
			"read_lamp": func(a []any) (Answer, error) { return Answer{"value": of(a[0]).fields[a[1].(string)]}, nil },
			"switch_on": func(a []any) (Answer, error) {
				of(a[0]).lit = true
				return Answer{"done": true}, nil
			},
			"add_neighbour": func(a []any) (Answer, error) {
				thing := put(a[1].(map[string]any))
				of(a[0]).neighbours = append(of(a[0]).neighbours, thing)
				return Answer{"thing": thing}, nil
			},
			"find_neighbours": func(a []any) (Answer, error) {
				found := []string{}
				for _, thing := range of(a[0]).neighbours {
					if reflect.DeepEqual(of(thing).fields, a[1]) {
						found = append(found, thing)
					}
				}
				return Answer{"things": found}, nil
			},
			"check_lit": func(a []any) (Answer, error) { return Answer{"so": of(a[0]).lit == a[1].(bool)}, nil },
		}}
	}
}

func TestEveryKindOfQuestionAndAnswer(t *testing.T) {
	t.Chdir("testdata/lamps")
	Run(t, lamps(t))
}

func TestWhatStopsAScenario(t *testing.T) {
	m, err := start(t.Context())
	if err != nil {
		t.Fatal(err)
	}
	defer m.close()
	at := layout{folder: "testdata/lamps", root: ".."}
	all, err := m.scenarios(at.folder, "dialekt/spec/lamps/lamps.feature")
	if err != nil {
		t.Fatal(err)
	}
	for name, c := range map[string]struct {
		answer Answer
		err    error
		why    string
	}{
		"the code's error":     {nil, errors.New("no power"), "no power"},
		"no answer":            {nil, nil, "isn't an object"},
		"another answer":       {Answer{"done": true}, nil, "neither yes nor no"},
		"what JSON can't hold": {Answer{"so": func() {}}, nil, "unsupported type"},
	} {
		t.Run(name, func(t *testing.T) {
			languages := lamps(t)()
			languages["lamps v0"]["check_lit"] = func([]any) (Answer, error) { return c.answer, c.err }
			err := m.run(at, all[1], languages)
			if err == nil || !strings.Contains(err.Error(), "lamps.feature:22: ") || !strings.Contains(err.Error(), c.why) {
				t.Errorf("got %v, and not %q", err, c.why)
			}
		})
	}
	all[0].text = strings.ReplaceAll(all[0].text, "dsl/lamps.yaml", "dsl/lost.yaml")
	if err := m.run(at, all[0], nil); err == nil || !strings.Contains(err.Error(), "lamps.feature:4: ") {
		t.Errorf("a file that isn't there: %v", err)
	}
}
