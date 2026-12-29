//! A module made of functions, each by the name that a page calls it by.

use crate::page::Sort;
use crate::run::{Answer, Module, Part, Scene};
use crate::vocabulary::Vocabulary;

/// What a function does with the state of a scenario, and what it gives.
enum Does<S> {
    Introduces(fn(&mut S, &[Part]) -> Result<String, String>),
    Reads(fn(&mut S, &[Part]) -> Result<Part, String>),
    Acts(fn(&mut S, &[Part]) -> Result<(), String>),
    Gives(fn(&mut S, &[Part]) -> Result<Part, String>),
    Checks(fn(&mut S, &[Part]) -> Result<bool, String>),
    Finds(fn(&mut S, &[Part]) -> Result<Vec<String>, String>),
}

impl<S> Clone for Does<S> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<S> Copy for Does<S> {}

type ByName<S> = Vec<(&'static str, Does<S>)>;

/// The functions behind a page.
#[derive(Clone)]
struct Functions<S> {
    vocabulary: Vocabulary,
    by_name: ByName<S>,
}

/// Pages with the functions that they call. `S` is what one scenario holds, and all the pages here share it.
#[derive(Clone)]
pub struct Code<S> {
    begin: fn() -> S,
    pages: Vec<Functions<S>>,
}

impl<S> Code<S> {
    /// The functions that follow belong to this page.
    pub fn new(page: &str, begin: fn() -> S) -> Self {
        let pages = Vec::new();
        Code { begin, pages }.page(page)
    }

    /// The functions that follow belong to the language with this name, whose page is a file in the repository.
    pub fn of(language: &str, begin: fn() -> S) -> Self {
        let pages = Vec::new();
        Code { begin, pages }.language(language)
    }

    /// The functions that follow belong to another page.
    pub fn page(self, page: &str) -> Self {
        self.behind(Vocabulary::new(page))
    }

    /// The functions that follow belong to another language, whose page is a file in the repository.
    pub fn language(self, language: &str) -> Self {
        self.behind(Vocabulary::without_page(language))
    }

    fn behind(mut self, vocabulary: Vocabulary) -> Self {
        let by_name = Vec::new();
        self.pages.push(Functions { vocabulary, by_name });
        self
    }

    fn put(mut self, name: &'static str, does: Does<S>) -> Self {
        if let Some(page) = self.pages.last_mut() {
            page.by_name.push((name, does));
        }
        self
    }

    /// It gets the fields of a new thing, and gives the text that the thing is known by from then on.
    pub fn introduces(self, name: &'static str, f: fn(&mut S, &[Part]) -> Result<String, String>) -> Self {
        self.put(name, Does::Introduces(f))
    }

    /// It gets a thing and the name of a field.
    pub fn reads(self, name: &'static str, f: fn(&mut S, &[Part]) -> Result<Part, String>) -> Self {
        self.put(name, Does::Reads(f))
    }

    pub fn acts(self, name: &'static str, f: fn(&mut S, &[Part]) -> Result<(), String>) -> Self {
        self.put(name, Does::Acts(f))
    }

    /// It does something too, and gives a value or a thing.
    pub fn gives(self, name: &'static str, f: fn(&mut S, &[Part]) -> Result<Part, String>) -> Self {
        self.put(name, Does::Gives(f))
    }

    /// It says whether the first wording of the check is so.
    pub fn checks(self, name: &'static str, f: fn(&mut S, &[Part]) -> Result<bool, String>) -> Self {
        self.put(name, Does::Checks(f))
    }

    /// It gives all the things that fit.
    pub fn finds(self, name: &'static str, f: fn(&mut S, &[Part]) -> Result<Vec<String>, String>) -> Self {
        self.put(name, Does::Finds(f))
    }
}

impl<S: 'static> Module for Code<S> {
    fn vocabularies(&self) -> Vec<Vocabulary> {
        let sort = |does: &Does<S>| match does {
            Does::Introduces(_) => Sort::Introduces,
            Does::Reads(_) => Sort::Reads,
            Does::Acts(_) => Sort::Acts,
            Does::Gives(_) => Sort::Gives,
            Does::Checks(_) => Sort::Checks,
            Does::Finds(_) => Sort::Finds,
        };
        let with = |page: &Functions<S>| Vocabulary {
            functions: Some(
                page.by_name
                    .iter()
                    .map(|(n, d)| (n.to_string(), Some(sort(d))))
                    .collect(),
            ),
            ..page.vocabulary.clone()
        };
        self.pages.iter().map(with).collect()
    }

    fn begin(&self) -> Result<Box<dyn Scene>, String> {
        let page = |page: &Functions<S>| (page.vocabulary.called(), page.by_name.clone());
        Ok(Box::new(Running {
            state: (self.begin)(),
            pages: self.pages.iter().map(page).collect(),
        }))
    }
}

struct Running<S> {
    state: S,
    pages: Vec<(String, ByName<S>)>,
}

impl<S> Scene for Running<S> {
    fn call(&mut self, vocabulary: &str, function: &str, args: &[Part]) -> Result<Answer, String> {
        let page = self.pages.iter().find(|(name, _)| name == vocabulary);
        let does = page.and_then(|(_, all)| all.iter().find(|(name, _)| *name == function));
        let (_, does) = *does.ok_or_else(|| format!("{vocabulary} has no function {function}"))?;
        let state = &mut self.state;
        Ok(match does {
            Does::Introduces(f) => Answer::Given(Part::Thing(f(state, args)?)),
            Does::Reads(f) | Does::Gives(f) => Answer::Given(f(state, args)?),
            Does::Acts(f) => {
                f(state, args)?;
                Answer::Done
            }
            Does::Checks(f) => Answer::So(f(state, args)?),
            Does::Finds(f) => Answer::Things(f(state, args)?),
        })
    }
}

/// The arguments of a function that takes only texts and things, which are texts too. A null isn't one.
pub fn texts<const N: usize>(args: &[Part]) -> Result<[&str; N], String> {
    let all: Vec<&str> = args.iter().map(Part::text).collect::<Result<_, _>>()?;
    let count = all.len();
    all.try_into()
        .map_err(|_| format!("the function takes {N} arguments, and the page gives it {count}"))
}
