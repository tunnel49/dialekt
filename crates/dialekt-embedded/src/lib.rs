//! Runs specifications inside a program in any language, as one WebAssembly file that asks for nothing by itself. When
//! dialekt needs something, it hands back a question, and the caller goes on with the answer whenever it has it.
//!
//! All that is told and answered is JSON. The caller sends one of these:
//!
//! ```text
//! {"scenarios": "<a feature>"}                asks for the scenarios of a feature
//! {"run": "<a feature>", "scenario": 7}       begins the scenario on line 7
//! {"continue": 1, "answer": {...}}            answers the question of run 1
//! ```
//!
//! and gets one of these back:
//!
//! ```text
//! {"scenarios": [{"name": "a dark lamp", "line": 7, "tags": ["task_7"]}]}
//! {"run": 1, "read": "/words/lamps.yaml"}     a question for a file: {"text": "..."} answers it
//! {"run": 1, "ask": {"method": "POST", "path": "/scenario/1", "body": {...}}}
//! {"passed": true}
//! {"stopped": {"line": 9, "why": "..."}}
//! {"mistakes": [{"line": 4, "why": "..."}]}
//! {"error": "..."}                            the caller sent something else than the above
//! ```
//!
//! What is behind "ask" is what a testbed gets over HTTP, and its answer is the same too: see
//! `dialekt/spec/testbeds/testbeds.feature`. Any question can be answered with `{"error": "..."}`. Several scenarios can
//! be on their way at the same time.

#[cfg(target_arch = "wasm32")]
mod exports;
mod line;
mod scenario;

use std::collections::BTreeMap;

use dialekt::Mistake;
use serde_json::{Value as Json, json};

use scenario::{End, Scenario};

/// Answers the caller, and keeps the scenarios that wait for an answer.
#[derive(Default)]
pub struct Dialekt {
    waiting: BTreeMap<u64, Scenario>,
    /// How many have begun, so that no number comes twice.
    begun: u64,
}

impl Dialekt {
    pub fn tell(&mut self, told: &Json) -> Json {
        self.answer(told).unwrap_or_else(|why| json!({ "error": why }))
    }

    fn answer(&mut self, told: &Json) -> Result<Json, String> {
        if let Some(feature) = told["scenarios"].as_str() {
            return Ok(match dialekt::scenarios(feature) {
                Ok(all) => {
                    let all = all.iter();
                    let all = all.map(|s| json!({ "name": s.name, "line": s.line, "tags": s.tags }));
                    json!({ "scenarios": all.collect::<Vec<_>>() })
                }
                Err(all) => mistakes(&all),
            });
        }
        if let (Some(feature), Some(line)) = (told["run"].as_str(), told["scenario"].as_u64()) {
            let line = usize::try_from(line).map_err(|e| e.to_string())?;
            return match dialekt::scenarios(feature) {
                Ok(all) if all.iter().any(|s| s.line == line) => {
                    self.begun += 1;
                    Ok(self.go(self.begun, Scenario::new(feature, line)))
                }
                Ok(_) => Err(format!("there is no scenario on line {line}")),
                Err(all) => Ok(mistakes(&all)),
            };
        }
        if let (Some(run), Some(answer)) = (told["continue"].as_u64(), told.get("answer")) {
            let scenario = self.waiting.remove(&run);
            let scenario = scenario.ok_or_else(|| format!("run {run} waits for no answer"))?;
            scenario.answer(answer.clone());
            return Ok(self.go(run, scenario));
        }
        Err(format!("dialekt can't do anything with this: {told}"))
    }

    /// Goes on with a scenario to its next question or its end.
    fn go(&mut self, run: u64, mut scenario: Scenario) -> Json {
        match scenario.go() {
            End::Waits => {
                let mut question = scenario.question().unwrap_or_default();
                question["run"] = run.into();
                self.waiting.insert(run, scenario);
                question
            }
            End::Passed => json!({ "passed": true }),
            End::Stopped(line, why) => json!({ "stopped": { "line": line, "why": why } }),
            End::Mistakes(all) => mistakes(&all),
        }
    }
}

fn mistakes(all: &[Mistake]) -> Json {
    let one = |m: &Mistake| json!({ "line": m.line, "why": format!("{}: {}: {}", m.at, m.cause, m.why) });
    json!({ "mistakes": all.iter().map(one).collect::<Vec<_>>() })
}
