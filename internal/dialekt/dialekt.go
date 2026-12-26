// Package dialekt runs specifications.
package dialekt

// The parsers are here before the code that uses them, since the factory's agent can't fetch a module.
import (
	_ "github.com/cucumber/gherkin/go/v43"
	_ "github.com/cucumber/messages/go/v35"
	_ "go.yaml.in/yaml/v3"
)
