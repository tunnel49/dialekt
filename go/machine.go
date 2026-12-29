package dialekt

import (
	"bytes"
	"context"
	_ "embed"
	"encoding/json"
	"errors"
	"fmt"
	"os"
	"path/filepath"
	"strconv"

	"github.com/tetratelabs/wazero"
	"github.com/tetratelabs/wazero/api"
)

// The file is built from crates/dialekt-embedded, whose src/lib.rs has the form of the messages.
//
//go:embed dialekt.wasm
var program []byte

// machine is dialekt, ready to be told something.
type machine struct {
	ctx     context.Context
	runtime wazero.Runtime
	module  api.Module
}

func start(ctx context.Context) (*machine, error) {
	config := wazero.NewRuntimeConfig()
	// Compiling takes a third of a second, so it is kept beside Go's own cache. Without a place for it, it is done again.
	if folder, err := os.UserCacheDir(); err == nil {
		if cache, err := wazero.NewCompilationCacheWithDir(filepath.Join(folder, "dialekt")); err == nil {
			config = config.WithCompilationCache(cache)
		}
	}
	runtime := wazero.NewRuntimeWithConfig(ctx, config)
	module, err := runtime.Instantiate(ctx, program)
	if err != nil {
		return nil, errors.Join(err, runtime.Close(ctx))
	}
	return &machine{ctx, runtime, module}, nil
}

func (m *machine) close() {
	_ = m.runtime.Close(context.Background())
}

type object = map[string]any

// reply is what dialekt says: the scenarios of a feature, a question, or how a scenario ended.
type reply struct {
	Scenarios []scenario
	Run       int
	Read      string
	Ask       *question
	Passed    bool
	Stopped   *mistake
	Mistakes  []mistake
	Error     string
}

// question is one that a testbed gets over HTTP too.
type question struct {
	Method, Path string
	Body         struct {
		Vocabulary, Call string
		Args             []object
	}
}

// mistake is a line of a feature and what is wrong there.
type mistake struct {
	Line int
	Why  string
}

// tell sends dialekt a message and gives its reply.
func (m *machine) tell(message object) (reply, error) {
	var r reply
	text, err := json.Marshal(message)
	if err != nil {
		return r, err
	}
	at, err := m.call("alloc", uint64(len(text)))
	if err != nil {
		return r, err
	}
	if !m.module.Memory().Write(uint32(at), text) {
		return r, errors.New("dialekt has no memory for this")
	}
	packed, err := m.call("tell", at, uint64(len(text)))
	if err != nil {
		return r, err
	}
	at, length := packed>>32, packed&0xffffffff
	answer, ok := m.module.Memory().Read(uint32(at), uint32(length))
	if !ok {
		return r, errors.New("dialekt's reply is outside its memory")
	}
	// An int stays apart from a float.
	decoder := json.NewDecoder(bytes.NewReader(answer))
	decoder.UseNumber()
	if err := decoder.Decode(&r); err != nil {
		return r, err
	}
	if _, err := m.call("free", at, length); err != nil {
		return r, err
	}
	if r.Error != "" {
		return r, errors.New(r.Error)
	}
	return r, nil
}

func (m *machine) call(function string, args ...uint64) (uint64, error) {
	results, err := m.module.ExportedFunction(function).Call(m.ctx, args...)
	if err != nil || len(results) == 0 {
		return 0, err
	}
	return results[0], nil
}

// scenarios gives those of one feature, or its mistakes as an error.
func (m *machine) scenarios(folder, file string) ([]scenario, error) {
	text, err := read(folder, file)
	if err != nil {
		return nil, err
	}
	r, err := m.tell(object{"scenarios": text})
	if err != nil {
		return nil, err
	}
	for i := range r.Scenarios {
		r.Scenarios[i].file, r.Scenarios[i].text = file, text
	}
	return r.Scenarios, wrong(file, r.Mistakes)
}

// run answers dialekt's questions until the scenario is over. If it doesn't pass, the error says where and why.
func (m *machine) run(at place, s scenario, languages Languages) error {
	r, err := m.tell(object{"run": s.text, "scenario": s.Line})
	for err == nil && r.Run != 0 {
		r, err = m.tell(object{"continue": r.Run, "answer": answer(at, r, languages)})
	}
	switch {
	case err != nil:
		return err
	case r.Stopped != nil:
		return wrong(s.file, []mistake{*r.Stopped})
	case !r.Passed && len(r.Mistakes) == 0:
		return errors.New("dialekt didn't say how the scenario ended")
	}
	return wrong(s.file, r.Mistakes)
}

func wrong(file string, mistakes []mistake) error {
	var all []error
	for _, m := range mistakes {
		all = append(all, fmt.Errorf("%s:%d: %s", file, m.Line, m.Why))
	}
	return errors.Join(all...)
}

// answer finds the answer to a question. What can't be sent as JSON is an error too.
func answer(at place, r reply, languages Languages) json.RawMessage {
	found, err := find(at, r, languages)
	if err == nil {
		var text []byte
		if text, err = json.Marshal(found); err == nil {
			return text
		}
	}
	text, _ := json.Marshal(object{"error": err.Error()})
	return text
}

func find(at place, r reply, languages Languages) (any, error) {
	if r.Ask == nil {
		if err := at.follows(filepath.Join(at.root, r.Read)); err != nil {
			return nil, err
		}
		text, err := read(at.root, r.Read)
		return object{"text": text}, err
	}
	switch body := r.Ask.Body; {
	case r.Ask.Method == "GET":
		names := map[string][]string{}
		for language, functions := range languages {
			names[language] = []string{}
			for name := range functions {
				names[language] = append(names[language], name)
			}
		}
		return names, nil
	case r.Ask.Method == "DELETE":
		return object{"done": true}, nil
	case body.Call == "":
		return object{"scenario": "1"}, nil
	default:
		args := make([]any, len(body.Args))
		for i, part := range body.Args {
			args[i] = given(part)
		}
		// dialekt has compared the names before, so the function is there.
		return languages[body.Vocabulary][body.Call](args)
	}
}

// given takes an argument out of its wrapping, which says whether it is a value, a thing or a new thing.
func given(part object) any {
	if fields, ok := part["new"].(object); ok {
		all := object{}
		for name, field := range fields {
			if field, ok := field.(object); ok {
				all[name] = given(field)
			}
		}
		return all
	}
	if thing, ok := part["thing"]; ok {
		return thing
	}
	return plain(part["value"])
}

// plain makes each number an int if it was written as one, and else a float64.
func plain(value any) any {
	switch value := value.(type) {
	case json.Number:
		if i, err := strconv.Atoi(value.String()); err == nil {
			return i
		}
		f, _ := value.Float64()
		return f
	case []any:
		for i := range value {
			value[i] = plain(value[i])
		}
	case object:
		for name := range value {
			value[name] = plain(value[name])
		}
	}
	return value
}
