//! Lets dialekt ask a program in any language over HTTP.

// These are here before the code that uses them: the factory's agent can't fetch a package.
use dialekt as _;
use serde_json as _;
use yaml_serde as _;
