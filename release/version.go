package main

import (
	"fmt"
	"regexp"
	"strconv"
)

// version is one that is released, such as v0.4.0. The zero one stands for no release yet.
type version struct{ major, minor, patch int }

func (v version) String() string { return fmt.Sprintf("v%d.%d.%d", v.major, v.minor, v.patch) }

func (v version) less(other version) bool {
	if v.major != other.major {
		return v.major < other.major
	}
	if v.minor != other.minor {
		return v.minor < other.minor
	}
	return v.patch < other.patch
}

var tag = regexp.MustCompile(`^v(\d+)\.(\d+)\.(\d+)$`)

// latest gives the highest version among these tags. The others, such as those of the Go package, aren't versions.
func latest(tags []string) (last version) {
	for _, t := range tags {
		if m := tag.FindStringSubmatch(t); m != nil {
			var v version
			v.major, _ = strconv.Atoi(m[1])
			v.minor, _ = strconv.Atoi(m[2])
			v.patch, _ = strconv.Atoi(m[3])
			if last.less(v) {
				last = v
			}
		}
	}
	return last
}

// The form that pr-title checks: a type, perhaps a scope, and a ! for a breaking change.
var title = regexp.MustCompile(`^([a-z]+)(?:\([^)]*\))?(!)?: `)

// next gives the version after this one for commits with these titles, and whether they need one at all. The biggest
// change among them decides. A breaking change is a minor version, since only a person decides on a major one.
func (v version) next(titles []string) (version, bool) {
	minor, patch := false, false
	for _, t := range titles {
		m := title.FindStringSubmatch(t)
		if m == nil {
			continue
		}
		switch {
		case m[2] != "", m[1] == "feat", m[1] == "revert":
			minor = true
		case m[1] == "fix", m[1] == "perf":
			patch = true
		}
	}
	switch {
	case minor:
		return version{v.major, v.minor + 1, 0}, true
	case patch:
		return version{v.major, v.minor, v.patch + 1}, true
	}
	return v, false
}
