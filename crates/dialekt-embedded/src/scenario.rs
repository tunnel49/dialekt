//! One scenario, from the files that its feature names to its end.

use std::collections::BTreeMap;
use std::rc::Rc;

use dialekt::{Data, Error, Module, Ready, Running, Vocabulary};
use dialekt_http::Testbed;
use serde_json::Value as Json;

use crate::line::Paused;

pub struct Scenario {
    feature: String,
    /// Where it stands in the feature.
    line: usize,
    caller: Rc<Paused>,
    at: At,
}

/// What comes next. A part is done again from its beginning until the caller has answered all its questions.
enum At {
    Files,
    /// The specification has no errors. These languages are the caller's.
    Begin(Ready, Vec<Vocabulary>),
    /// Each step is a part.
    Steps(Running),
}

/// What a scenario comes to, for now or for good.
pub enum End {
    /// The caller has a question to answer.
    Waits,
    Passed,
    /// With the line where it stopped.
    Stopped(usize, String),
    Errors(Vec<Error>),
}

impl Scenario {
    pub fn new(feature: &str, line: usize) -> Scenario {
        Scenario {
            feature: feature.to_string(),
            line,
            caller: Rc::default(),
            at: At::Files,
        }
    }

    pub fn answer(&self, answer: Json) {
        self.caller.answer(answer);
    }

    /// Goes on to the next question, or to the end.
    pub fn go(&mut self) -> End {
        loop {
            let next = match &mut self.at {
                At::Files => self.read(),
                At::Begin(ready, languages) => begin(ready, languages, self.line, &self.caller),
                At::Steps(running) => Err(match running.go(&mut || self.caller.settled()) {
                    Some(outcome) => outcome
                        .stopped
                        .map_or(End::Passed, |s| End::Stopped(s.line, s.to_string())),
                    None => End::Waits,
                }),
            };
            match next {
                Ok(at) => self.at = at,
                Err(end) => return end,
            }
        }
    }

    /// The question that a scenario waits with.
    pub fn question(&self) -> Option<Json> {
        self.caller.question()
    }

    fn read(&self) -> Result<At, End> {
        let ask = |path: String| (path.clone(), self.caller.read(&path));
        let mut files: BTreeMap<_, _> = dialekt::paths(&self.feature).into_iter().map(ask).collect();
        let named: Vec<String> = files.keys().cloned().collect();
        for path in dialekt::blocks(&self.feature) {
            if !named.contains(&path) {
                files.insert(path.clone(), self.caller.read(&path));
            }
        }
        if !self.caller.settled() {
            return Err(End::Waits);
        }
        // dialekt brings the code for its own language, and the caller has that for the others.
        let own = Data.vocabularies();
        let mut languages: Vec<Vocabulary> = Vec::new();
        for page in named
            .iter()
            .filter_map(|path| files[path].as_ref().ok())
            .map(|text| Vocabulary::new(text))
        {
            let known = |v: &Vocabulary| v.called() == page.called();
            if !page.name.is_empty() && !own.iter().chain(&languages).any(known) {
                languages.push(page);
            }
        }
        let code = languages.iter().map(|page| Vocabulary::without_page(&page.called()));
        let brought = [code.collect(), own];
        let file = |path: &str| {
            files
                .get(path)
                .cloned()
                .unwrap_or_else(|| Err(format!("{path} wasn't read")))
        };
        let ready = Ready::read(&file, &brought, &self.feature).map_err(End::Errors)?;
        Ok(At::Begin(ready, languages))
    }
}

fn begin(ready: &Ready, languages: &[Vocabulary], line: usize, caller: &Rc<Paused>) -> Result<At, End> {
    let testbed = Testbed::on(caller.clone(), languages.to_vec());
    let running = testbed.map(|testbed| ready.begin(line, &[&testbed, &Data]));
    if !caller.settled() {
        return Err(End::Waits);
    }
    match running {
        Ok(Some(running)) => Ok(At::Steps(running)),
        Ok(None) => Err(End::Stopped(line, "there is no scenario on this line".to_string())),
        Err(refused) => Err(End::Stopped(line, refused.to_string())),
    }
}
