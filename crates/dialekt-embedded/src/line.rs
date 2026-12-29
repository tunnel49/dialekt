//! The line to a caller that can't be called: a question is kept until the caller comes back with its answer.

use std::cell::RefCell;

use dialekt_http::{Line, without_error};
use serde_json::{Value as Json, json};

/// What was asked and answered since the last thing that is settled. That part is done again with every new answer, and
/// gets the answers that are here already, so the caller never sees a question twice.
#[derive(Debug, Default)]
pub struct Paused(RefCell<Part>);

#[derive(Debug, Default)]
struct Part {
    answers: Vec<Result<Json, String>>,
    /// How many of them were given out since the part began again.
    given: usize,
    /// The one that has no answer yet.
    question: Option<Json>,
}

impl Paused {
    /// The text of a file.
    pub fn read(&self, path: &str) -> Result<String, String> {
        let answer = self.put(json!({ "read": path }))?;
        let text = answer["text"].as_str().map(str::to_string);
        text.ok_or_else(|| format!("this is no text of a file: {answer}"))
    }

    fn put(&self, question: Json) -> Result<Json, String> {
        let part = &mut *self.0.borrow_mut();
        // Nothing is asked behind a question that is open, since its answer can change what comes next.
        if part.question.is_none() {
            if let Some(answer) = part.answers.get(part.given) {
                part.given += 1;
                return answer.clone();
            }
            part.question = Some(question);
        }
        Err("this waits for an answer".to_string())
    }

    /// Whether the part is done, without an open question. The next one then begins, and otherwise the same one again.
    pub fn settled(&self) -> bool {
        let part = &mut *self.0.borrow_mut();
        part.given = 0;
        let settled = part.question.is_none();
        if settled {
            part.answers.clear();
        }
        settled
    }

    /// The question that is open.
    pub fn question(&self) -> Option<Json> {
        self.0.borrow().question.clone()
    }

    pub fn answer(&self, answer: Json) {
        let part = &mut *self.0.borrow_mut();
        part.question = None;
        part.answers.push(without_error(answer));
    }
}

impl Line for Paused {
    fn ask(&self, method: &str, path: &str, body: Option<&Json>) -> Result<Json, String> {
        let mut question = json!({ "method": method, "path": path });
        if let Some(body) = body {
            question["body"] = body.clone();
        }
        self.put(json!({ "ask": question }))
    }
}
