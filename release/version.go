package main

import (
	"fmt"
	"regexp"
	"strconv"
	"strings"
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

var checkedIn = regexp.MustCompile(`^(0|[1-9]\d*)\.(0|[1-9]\d*)$`)

// next gives the version after this one. Its major and minor are those that are checked in, such as 0.4, and it is the
// first patch of them that is free.
func (v version) next(number string) (version, error) {
	m := checkedIn.FindStringSubmatch(strings.TrimSpace(number))
	if m == nil {
		return v, fmt.Errorf("%s has %q, and not a major and a minor such as 0.4", numberFile, number)
	}
	var next version
	next.major, _ = strconv.Atoi(m[1])
	next.minor, _ = strconv.Atoi(m[2])
	if next.major == v.major && next.minor == v.minor {
		next.patch = v.patch + 1
	}
	if next.less(v) {
		return v, fmt.Errorf("%s has %s, which is lower than the last version, %s", numberFile, m[0], v)
	}
	return next, nil
}
