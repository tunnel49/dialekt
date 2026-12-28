//! Lamps, rooms and a stage: what the specifications inside the scenarios are about.

use dialekt::{Code, Part, With, texts};
use yaml_serde::Value;

/// The pages, with the functions that they call.
pub fn lamps() -> Code<Things> {
    Code::new(include_str!("lamps.yaml"), Things::default)
        .introduces("add_lamp", |all, args| all.add(&["watts", "label", "timer"], args))
        .reads("read_lamp", |all, args| all.read("lamp", args))
        .acts("switch_on", Things::switch_on)
        .acts("lose", |all, args| all.get(&args[0]).map(|lamp| lamp.lost = true))
        .gives("read_label", |all, args| all.read("lamp", &[args[0].clone(), label()]))
        .checks("is_lit", Things::is_lit)
        .page(include_str!("rooms.yaml"))
        .introduces("add_room", |all, args| all.add(&["label"], args))
        .reads("read_room", |all, args| all.read("room", args))
        .gives("put_lamp", Things::put)
        .finds("find_lamps", Things::find)
        .page(include_str!("stage.yaml"))
        .introduces("add_lamp", |all, args| all.add(&["colour", "spot"], args))
        .reads("read_lamp", |all, args| all.read("lamp", args))
        .introduces("add_rig", |all, args| all.add(&["front"], args))
        .reads("read_rig", |all, args| all.read("rig", args))
        .acts("switch_on", Things::switch_on)
        .checks("is_lit", Things::is_lit)
        .page(include_str!("bills.yaml"))
        .gives("make_bill", |_, args| make_bill(args))
        .gives("copy_bill", |_, args| Ok(args[0].clone()))
}

fn make_bill(args: &[Part]) -> Result<Part, String> {
    let [Part::Value(lines)] = args else {
        return Err("a list belongs here".to_string());
    };
    let prices = lines.as_sequence().into_iter().flatten();
    let total: i64 = prices.filter_map(|line| line["price"].as_i64()).sum();
    let bill = [("total", total.into()), ("lines", lines.clone()), ("paid", Value::Null)];
    let bill = bill.into_iter().map(|(k, v)| (k.into(), v));
    Ok(Part::Value(Value::Mapping(bill.collect())))
}

fn label() -> Part {
    Part::Value("label".into())
}

/// A lamp, or a room with its lamps.
#[derive(Default)]
struct Thing {
    with: With,
    lit: bool,
    lost: bool,
    lamps: Vec<String>,
}

/// Each is known by its number.
#[derive(Default)]
pub struct Things(Vec<Thing>);

impl Things {
    fn add(&mut self, fields: &[&str], args: &[Part]) -> Result<String, String> {
        let given = fields
            .iter()
            .zip(args)
            .filter(|(_, arg)| **arg != Part::Value(Value::Null));
        Ok(self.keep(given.map(|(field, arg)| (field.to_string(), arg.clone())).collect()))
    }

    fn keep(&mut self, with: With) -> String {
        self.0.push(Thing {
            with,
            ..Default::default()
        });
        (self.0.len() - 1).to_string()
    }

    fn get(&mut self, thing: &Part) -> Result<&mut Thing, String> {
        let thing = thing
            .text()?
            .parse::<usize>()
            .ok()
            .and_then(|i| self.0.get_mut(i))
            .ok_or("there is no such thing")?;
        if thing.lost {
            Err("the lamp is lost".to_string())
        } else {
            Ok(thing)
        }
    }

    fn switch_on(&mut self, args: &[Part]) -> Result<(), String> {
        self.get(&args[0]).map(|lamp| lamp.lit = true)
    }

    fn is_lit(&mut self, args: &[Part]) -> Result<bool, String> {
        self.get(&args[0]).map(|lamp| lamp.lit)
    }

    fn put(&mut self, args: &[Part]) -> Result<Part, String> {
        let [room, Part::New(with)] = args else {
            return Err(format!("a room and a new lamp belong here, and not {args:?}"));
        };
        let lamp = self.keep(with.clone());
        self.get(room)?.lamps.push(lamp.clone());
        Ok(Part::Thing(lamp))
    }

    fn find(&mut self, args: &[Part]) -> Result<Vec<String>, String> {
        let [room, Part::New(with)] = args else {
            return Err(format!("a room and a new lamp belong here, and not {args:?}"));
        };
        let mut found = Vec::new();
        for lamp in self.get(room)?.lamps.clone() {
            let has = &self.get(&Part::Thing(lamp.clone()))?.with;
            if with.iter().all(|(property, wanted)| has.get(property) == Some(wanted)) {
                found.push(lamp);
            }
        }
        Ok(found)
    }

    fn read(&mut self, kind: &str, args: &[Part]) -> Result<Part, String> {
        let [_, field] = texts(args)?;
        let with = &self.get(&args[0])?.with;
        with.get(field)
            .cloned()
            .ok_or_else(|| format!("the {kind} has no {field}"))
    }
}
