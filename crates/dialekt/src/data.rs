//! The vocabulary for data. It needs no system: it answers by itself.

use yaml_serde::Value;

use crate::value::type_of;
use crate::{Module, Part, Scene, Vocabulary};

/// The module that brings `data v0`, which compares values.
pub struct Data;

const TEXT: &str = "\
Checks
  <value> [equals | doesn't equal] <value>
  <value> [equals | doesn't equal]: <value>
  <seq> [is | isn't] empty
";

impl Module for Data {
    fn vocabularies(&self) -> Vec<Vocabulary> {
        vec![Vocabulary::new("data", "v0", TEXT)]
    }

    fn begin(&self) -> Result<Box<dyn Scene>, String> {
        Ok(Box::new(Data))
    }
}

impl Scene for Data {
    fn check(&mut self, _: &str, _: &str, args: &[Part]) -> Result<bool, String> {
        match args {
            [Part::Value(Value::Sequence(list))] => Ok(list.is_empty()),
            [Part::Value(a), Part::Value(b)] => equal(a, b),
            _ => Err("data v0 has no such check".to_string()),
        }
    }
}

/// Compares piece by piece. Two types are an error, not a no. All pieces are looked at, so the answer doesn't depend on
/// their order.
fn equal(a: &Value, b: &Value) -> Result<bool, String> {
    match (a, b) {
        (Value::Number(a), Value::Number(b)) if a.is_f64() == b.is_f64() => Ok(a == b),
        (Value::Number(a), Value::Number(b)) => Ok(a.as_f64() == b.as_f64()),
        (Value::Sequence(a), Value::Sequence(b)) => {
            let mut same = a.len() == b.len();
            for (a, b) in a.iter().zip(b) {
                same &= equal(a, b)?;
            }
            Ok(same)
        }
        (Value::Mapping(a), Value::Mapping(b)) => {
            let mut same = a.len() == b.len();
            for (key, a) in a {
                same &= match b.get(key) {
                    Some(b) => equal(a, b)?,
                    None => false,
                };
            }
            Ok(same)
        }
        _ if type_of(a) != type_of(b) => {
            let article = |t| if t == "int" { "an" } else { "a" };
            let (a, b) = (type_of(a), type_of(b));
            Err(format!("{} {a} can't be compared with {} {b}", article(a), article(b)))
        }
        _ => Ok(a == b),
    }
}
