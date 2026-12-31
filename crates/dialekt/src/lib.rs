//! Runs specifications. It knows no domain: modules bring the words of theirs and answer for them.
//!
//! A specification is a feature in Gherkin or an OpenSpec `spec.md`. [`run`] reads all of it first and runs nothing if
//! there is an error in it. What the sentences mean is written in `dialekt/spec/dialekt/`, in dialekt.

mod change;
mod clash;
mod code;
mod data;
mod inside;
mod map;
mod openspec;
mod page;
mod put;
mod root;
mod run;
mod specification;
mod step;
mod value;
mod vocabulary;

pub use change::change;
pub use code::{Code, texts};
pub use data::Data;
pub use page::{Flaw, Sort, Wrong};
pub use put::put;
pub use root::root;
pub use run::{Answer, Module, Outcome, Part, Ready, Running, Scene, Stop, Stopped, With, run, run_in, run_only};
pub use specification::{blocks, check, check_in, paths, scenarios};
pub use vocabulary::Vocabulary;

/// What kind of error a specification has.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cause {
    UnknownWord,
    UnknownName,
    WrongKind,
    TakenName,
    MissingCheck,
    StrayLine,
    UnreadableBlock,
    UnknownVocabulary,
    UnknownKind,
    Clash,
    /// These three are about a change to a specification.
    AlreadyThere,
    NotThere,
    NoMark,
    /// These two are about the change of a Task, which is files.
    NoFile,
    StrayText,
}

impl std::fmt::Display for Cause {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(match self {
            Cause::UnknownWord => "unknown word",
            Cause::UnknownName => "unknown name",
            Cause::WrongKind => "wrong kind",
            Cause::TakenName => "taken name",
            Cause::MissingCheck => "missing check",
            Cause::StrayLine => "stray line",
            Cause::UnreadableBlock => "unreadable block",
            Cause::UnknownVocabulary => "unknown vocabulary",
            Cause::UnknownKind => "unknown kind",
            Cause::Clash => "clash",
            Cause::AlreadyThere => "already there",
            Cause::NotThere => "not there",
            Cause::NoMark => "no mark",
            Cause::NoFile => "no file",
            Cause::StrayText => "stray text",
        })
    }
}

/// Why a specification is refused. All its errors are told at once.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Error {
    /// Counted from 1.
    pub line: usize,
    /// The text of the step without its keyword, or of the whole line if it isn't a step.
    pub at: String,
    /// The word where it went wrong, or an empty text.
    pub word: String,
    pub cause: Cause,
    /// The same in a sentence, for a person.
    pub why: String,
}

impl Error {
    fn new(cause: Cause, word: &str, why: impl Into<String>) -> Error {
        Error {
            line: 0,
            at: String::new(),
            word: word.to_string(),
            cause,
            why: why.into(),
        }
    }

    fn on(self, line: usize) -> Error {
        Error { line, ..self }
    }
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "line {}: {}: {}: {}", self.line, self.at, self.cause, self.why)
    }
}
