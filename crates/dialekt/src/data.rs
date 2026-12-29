//! The vocabulary for data. It needs no system: it answers by itself.

use yaml_serde::Value;

use crate::value::type_of;
use crate::{Code, Module, Part, Scene, Vocabulary};

/// The module that brings `data v0`, which compares values.
pub struct Data;

fn code() -> Code<()> {
    Code::new(include_str!("../../../dialekt/dsl/data.yaml"), || ())
        .checks("compare", compare)
        .checks("check_empty", check_empty)
}

impl Module for Data {
    fn vocabularies(&self) -> Vec<Vocabulary> {
        code().vocabularies()
    }

    fn begin(&self) -> Result<Box<dyn Scene>, String> {
        code().begin()
    }
}

fn compare((): &mut (), args: &[Part]) -> Result<bool, String> {
    match args {
        [Part::Value(a), Part::Value(b), equals] => Ok(equal(a, b)? == equals.so()?),
        _ => Err("two values are compared, and nothing else".to_string()),
    }
}

fn check_empty((): &mut (), args: &[Part]) -> Result<bool, String> {
    match args {
        [Part::Value(Value::Sequence(list)), is] => Ok(list.is_empty() == is.so()?),
        _ => Err("only a list can be empty".to_string()),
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
