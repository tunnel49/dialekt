package tally

import (
	"strings"
	"testing"

	"github.com/tunnel49/dialekt/go"
)

func TestSpec(t *testing.T) {
	dialekt.Run(t, func() dialekt.Languages {
		return dialekt.Languages{"tally v0": {
			"count": func(args []any) (dialekt.Answer, error) {
				return dialekt.Answer{"value": strings.Count(args[0].(string), "\n")}, nil
			},
		}}
	})
}
