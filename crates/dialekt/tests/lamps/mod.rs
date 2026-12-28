//! Lamps, rooms and a stage: what the specifications inside the scenarios are about.

use dialekt::{Module, Part, Scene, Vocabulary, With};

pub struct Lamps;

const LAMPS: &str = "\
Kinds
  lamp: watts <number>, label <str>, timer <seq>
Actions
  <lamp> is switched on
  <lamp> gets lost
  the label of <lamp> is read -> <str>
Checks
  <lamp> [is | isn't] lit
";

const ROOMS: &str = "\
Kinds
  room: label <str>
Actions
  <room> gets <new lamp>
Checks
  <room> [has | doesn't have] <new lamp>
";

const STAGE: &str = "\
Kinds
  lamp: colour <str>, spot <map>
  rig: front <lamp>
Actions
  <lamp> is switched on
Checks
  <lamp> [is | isn't] lit
";

impl Module for Lamps {
    fn vocabularies(&self) -> Vec<Vocabulary> {
        [("lamps", LAMPS), ("rooms", ROOMS), ("stage", STAGE)]
            .map(|(n, t)| Vocabulary::new(n, "v0", t))
            .to_vec()
    }

    fn begin(&self) -> Result<Box<dyn Scene>, String> {
        Ok(Box::new(Things::default()))
    }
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
    fn add(&mut self, with: &With) -> String {
        self.0.push(Thing {
            with: with.clone(),
            ..Default::default()
        });
        (self.0.len() - 1).to_string()
    }

    fn get(&mut self, thing: &str) -> Result<&mut Thing, String> {
        let thing = thing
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
}

impl Scene for Things {
    fn introduce(&mut self, _: &str, _: &str, with: &With) -> Result<String, String> {
        Ok(self.add(with))
    }

    fn act(&mut self, _: &str, pattern: &str, args: &[Part]) -> Result<Option<Part>, String> {
        match (pattern, args) {
            ("<lamp> is switched on", [Part::Thing(lamp)]) => self.get(lamp)?.lit = true,
            ("<lamp> gets lost", [Part::Thing(lamp)]) => self.get(lamp)?.lost = true,
            ("the label of <lamp> is read -> <str>", [Part::Thing(lamp)]) => {
                return self.read("", "lamp", "label", lamp).map(Some);
            }
            ("<room> gets <new lamp>", [Part::Thing(room), Part::New(with)]) => {
                let lamp = self.add(with);
                self.get(room)?.lamps.push(lamp.clone());
                return Ok(Some(Part::Thing(lamp)));
            }
            _ => return Err(format!("there is no action {pattern:?} with {args:?}")),
        }
        Ok(None)
    }

    fn check(&mut self, _: &str, pattern: &str, args: &[Part]) -> Result<bool, String> {
        match args {
            [Part::Thing(lamp)] => Ok(self.get(lamp)?.lit),
            _ => Err(format!("there is no check {pattern:?} with {args:?}")),
        }
    }

    fn find(&mut self, _: &str, pattern: &str, args: &[Part], with: &With) -> Result<Vec<String>, String> {
        let [Part::Thing(room)] = args else {
            return Err(format!("there is no check {pattern:?} with {args:?}"));
        };
        let mut found = Vec::new();
        for lamp in self.get(room)?.lamps.clone() {
            let has = &self.get(&lamp)?.with;
            if with.iter().all(|(property, wanted)| has.get(property) == Some(wanted)) {
                found.push(lamp);
            }
        }
        Ok(found)
    }

    fn read(&mut self, _: &str, kind: &str, property: &str, thing: &str) -> Result<Part, String> {
        self.get(thing)?
            .with
            .get(property)
            .cloned()
            .ok_or(format!("the {kind} has no {property}"))
    }
}
