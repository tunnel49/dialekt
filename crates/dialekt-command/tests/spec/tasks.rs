//! The code behind the words about putting the change of a Task into a repository.

use dialekt::{Code, Part};
use yaml_serde::{Mapping, Value};

/// The files are a value, so nothing is kept between two steps.
pub fn tasks<S>(code: Code<S>) -> Code<S> {
    code.gives("no_files", |_, _| Ok(Part::Value(Value::Mapping(Mapping::new()))))
        .gives("put", |_, _| Err("not built yet".to_string()))
}
