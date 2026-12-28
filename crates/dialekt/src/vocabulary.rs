//! Reads vocabularies: kinds, and patterns with a place for each value. It decides what a sentence can look like.

use std::collections::BTreeMap;

use crate::value;

/// The mark that a name in a step begins with.
pub const MARK: char = '$';

/// The words of a domain, as a person reads and approves them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Vocabulary {
    /// The domain, such as "lamps".
    pub name: String,
    /// The version of the language, such as "v0".
    pub version: String,
    /// The kinds, actions and checks, each under its heading, two spaces in.
    pub text: String,
}

impl Vocabulary {
    pub fn new(name: &str, version: &str, text: &str) -> Vocabulary {
        Vocabulary {
            name: name.to_string(),
            version: version.to_string(),
            text: text.to_string(),
        }
    }

    /// Whether it can be used by itself, without another vocabulary. If not, says why.
    pub fn check(&self) -> Result<(), String> {
        learn_all(&[Listed {
            vocabulary: 0,
            text: &self.text,
            listed_as: "",
        }])
        .map(|_| ())
        .map_err(|r| r.to_string())
    }

    /// Its words: each kind, each property after its kind, and each pattern as it is written. A module that answers from
    /// somewhere else can compare them with what is there.
    pub fn words(&self) -> Vec<String> {
        let (mut all, mut section) = (Vec::new(), "");
        for line in self.text.lines().filter(|l| !l.trim().is_empty()) {
            let entry = line.trim();
            if !line.starts_with(char::is_whitespace) {
                section = entry;
            } else if section == "Kinds" {
                let (kind, properties) = entry.split_once(':').unwrap_or((entry, ""));
                all.push(kind.to_string());
                let names = properties.split(',').filter_map(|p| p.trim().split_once(" <"));
                all.extend(names.map(|(name, _)| format!("{kind} {name}")));
            } else {
                all.push(entry.to_string());
            }
        }
        all
    }
}

/// Why the vocabularies on a list can't be used together.
#[derive(Debug, PartialEq, Eq)]
pub enum Refused {
    UnknownKind(String),
    Clash(String),
}

impl std::fmt::Display for Refused {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            Refused::UnknownKind(kind) => write!(f, "nobody brings the kind {kind:?}"),
            Refused::Clash(why) => f.write_str(why),
        }
    }
}

fn clash<T>(why: String) -> Result<T, Refused> {
    Err(Refused::Clash(why))
}

/// A part of a pattern.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Part {
    Word(String),
    /// A place for a kind or a type. A new one introduces what it names, and a block stands under the step.
    Place {
        kind: String,
        new: bool,
        block: bool,
    },
    /// The name that a step gives to its result.
    Named,
    /// The properties of the new thing, as a block under the step.
    Properties,
}

#[derive(Debug)]
pub struct Pattern {
    /// Which vocabulary brings it, by its number.
    pub vocabulary: usize,
    /// As the vocabulary writes it.
    pub text: String,
    pub says: Vec<Part>,
    pub opposite: Option<Vec<Part>>,
    /// The type or the kind of the result that an action gives.
    pub gives: Option<String>,
}

#[derive(Clone, Debug)]
pub struct Kind {
    /// Which vocabulary brings it, by its number.
    pub vocabulary: usize,
    /// The type or the kind of each property.
    pub properties: BTreeMap<String, String>,
}

/// Kinds by their names. One of a vocabulary listed "as theatre" is "theatre/lamp" here, and "lamp" in a sentence.
pub type Kinds = BTreeMap<String, Kind>;

/// All that a step can say: the words of the vocabularies listed without a name, or of one that is listed under one.
#[derive(Debug, Default)]
pub struct Language {
    /// The kinds that its patterns can use.
    pub kinds: Kinds,
    /// The names of those that it brings itself, and so can introduce.
    pub own: Vec<String>,
    /// The kinds of the whole list, since a step can read a property of any thing.
    pub seen: Kinds,
    pub actions: Vec<Pattern>,
    pub checks: Vec<Pattern>,
}

/// The kind as a sentence writes it.
pub fn bare(kind: &str) -> &str {
    kind.split_once('/').map_or(kind, |(_, k)| k)
}

pub fn article(kind: &str) -> &'static str {
    if kind.starts_with(['a', 'e', 'i', 'o', 'u']) {
        "an"
    } else {
        "a"
    }
}

/// Divides a step or a pattern into words. A place, a text in quotes, a name, a comma and a colon are words too.
pub fn words(text: &str) -> Vec<&str> {
    let (mut words, mut rest) = (Vec::new(), text.trim_start());
    while let Some(first) = rest.chars().next() {
        let whole = match first {
            '<' => rest.find('>').map(|i| i + 1),
            '"' => end_of_quotes(rest),
            '{' => crate::map::end(rest),
            MARK => Some(1 + end_of_path(&rest[1..])),
            ',' | ':' => Some(1),
            _ => None,
        };
        let end = whole.unwrap_or_else(|| {
            let start = first.len_utf8();
            rest[start..]
                .find(|c: char| c.is_whitespace() || ",\":".contains(c))
                .map_or(rest.len(), |i| i + start)
        });
        words.push(&rest[..end]);
        rest = rest[end..].trim_start();
    }
    words
}

/// Where a path ends: a name, then dots with names and brackets with positions, as in `A.spot.lenses[0].size`.
pub fn end_of_path(text: &str) -> usize {
    let mut end = text.find(|c: char| !c.is_alphanumeric()).unwrap_or(text.len());
    while end > 0 {
        let rest = &text[end..];
        let more = if let Some(name) = rest.strip_prefix('.') {
            let length = name
                .find(|c: char| !(c.is_alphanumeric() || c == '_'))
                .unwrap_or(name.len());
            Some(1 + length).filter(|_| is_property(&name[..length]))
        } else {
            let position = rest.strip_prefix('[').and_then(|r| r.split_once(']')).map(|(p, _)| p);
            let is_position =
                |p: &&str| *p == "0" || !p.is_empty() && !p.starts_with('0') && p.bytes().all(|b| b.is_ascii_digit());
            position.filter(is_position).map(|p| p.len() + 2)
        };
        match more {
            Some(more) => end += more,
            None => break,
        }
    }
    end
}

/// The parts of a path behind its name, in order: a name, or a position with its brackets.
pub fn parts_of_path(path: &str) -> impl Iterator<Item = &str> {
    path.split('.').flat_map(|part| {
        let (name, positions) = part.split_at(part.find('[').unwrap_or(part.len()));
        [name]
            .into_iter()
            .chain(positions.split_inclusive(']'))
            .filter(|p| !p.is_empty())
    })
}

/// Whether a property can have this name, so that it can stand behind a dot.
pub fn is_property(name: &str) -> bool {
    name.starts_with(|c: char| c.is_alphabetic() || c == '_') && name.chars().all(|c| c.is_alphanumeric() || c == '_')
}

/// Where a text in quotes ends, counted in bytes and with its quotes. A backslash takes the next character with it.
fn end_of_quotes(text: &str) -> Option<usize> {
    let mut chars = text.char_indices().skip(1);
    while let Some((i, c)) = chars.next() {
        match c {
            '\\' => drop(chars.next()),
            '"' => return Some(i + 1),
            _ => {}
        }
    }
    None
}

/// Whether a word can name a vocabulary: a letter, and then letters, digits, "-" and "_".
pub fn is_identifier(word: &str) -> bool {
    word.starts_with(char::is_alphabetic) && word.chars().all(|c| c.is_alphanumeric() || c == '-' || c == '_')
}

/// The name in `on theatre: ` at the beginning of a step, and the rest of the step.
pub fn topic(step: &str) -> Option<(&str, &str)> {
    let (name, rest) = step.strip_prefix("on ")?.split_once(':')?;
    is_identifier(name).then_some((name, rest.trim_start()))
}

pub struct Listed<'a> {
    /// The number that its patterns and kinds will carry.
    pub vocabulary: usize,
    pub text: &'a str,
    /// The name behind "as", or an empty text.
    pub listed_as: &'a str,
}

/// Reads those without a name as one language, and each of the others as its own, by its name.
pub fn learn_all(listed: &[Listed]) -> Result<BTreeMap<String, Language>, Refused> {
    let plain: Vec<&Listed> = listed.iter().filter(|l| l.listed_as.is_empty()).collect();
    let first = learn(&plain, &Kinds::new())?;
    let mut seen = first.kinds.clone();
    let mut all = BTreeMap::new();
    for l in listed.iter().filter(|l| !l.listed_as.is_empty()) {
        let language = learn(&[l], &first.kinds)?;
        seen.extend(language.kinds.clone());
        all.insert(l.listed_as.to_string(), language);
    }
    all.insert(String::new(), first);
    for language in all.values_mut() {
        language.seen = seen.clone();
        crate::clash::check(language).map_err(Refused::Clash)?;
    }
    Ok(all)
}

fn learn(listed: &[&Listed], others: &Kinds) -> Result<Language, Refused> {
    let mut language = Language {
        kinds: others.clone(),
        ..Default::default()
    };
    let mut patterns = Vec::new();
    for l in listed {
        let mut section = "";
        for line in l.text.lines().filter(|l| !l.trim().is_empty()) {
            let entry = line.trim();
            if !line.starts_with(char::is_whitespace) {
                section = entry;
                if !["Kinds", "Actions", "Checks"].contains(&section) {
                    return clash(format!("{section:?} isn't Kinds, Actions or Checks"));
                }
                continue;
            }
            match section {
                "Kinds" => {
                    let (name, kind) = kind(l, entry)?;
                    if language.kinds.insert(name.clone(), kind).is_some() {
                        return clash(format!("the kind {:?} is there twice", bare(&name)));
                    }
                    language.own.push(name);
                }
                "" => return clash(format!("{entry:?} stands above Kinds, Actions and Checks")),
                _ => patterns.push((*l, section, entry)),
            }
        }
    }
    // A vocabulary can use a kind that stands further down or that another one brings, so the names come first.
    let names = language.kinds.clone();
    for name in &language.own {
        for kind in language
            .kinds
            .get_mut(name)
            .into_iter()
            .flat_map(|k| k.properties.values_mut())
        {
            let listed_as = name.strip_suffix(bare(name)).unwrap_or_default().trim_end_matches('/');
            *kind = known(&names, listed_as, kind)?;
        }
    }
    for (l, section, entry) in patterns {
        let pattern = pattern(&names, l, section, entry)?;
        if section == "Actions" {
            &mut language.actions
        } else {
            &mut language.checks
        }
        .push(pattern);
    }
    Ok(language)
}

fn under(listed_as: &str, name: &str) -> String {
    if listed_as.is_empty() {
        name.to_string()
    } else {
        format!("{listed_as}/{name}")
    }
}

/// The type, or the whole name of the kind, that a vocabulary means by a name.
fn known(kinds: &Kinds, listed_as: &str, name: &str) -> Result<String, Refused> {
    let own = under(listed_as, name);
    if value::is_type(name) || !kinds.contains_key(&own) && kinds.contains_key(name) {
        Ok(name.to_string())
    } else if kinds.contains_key(&own) {
        Ok(own)
    } else {
        Err(Refused::UnknownKind(name.to_string()))
    }
}

/// Whether a kind or a property can have this name, so that it reads as plain words in a sentence.
fn is_name(name: &str) -> bool {
    !name.is_empty() && name.split(' ').all(is_identifier)
}

/// Reads a line such as `lamp: watts <number>, label <str>`.
fn kind(listed: &Listed, entry: &str) -> Result<(String, Kind), Refused> {
    let (name, rest) = entry.split_once(':').unwrap_or((entry, ""));
    if !is_name(name) || value::is_type(name) {
        return clash(format!("{name:?} can't be the name of a kind"));
    }
    let mut properties = BTreeMap::new();
    for property in rest.split(',').map(str::trim).filter(|_| !rest.trim().is_empty()) {
        let parts = property
            .strip_suffix('>')
            .and_then(|p| p.split_once(" <"))
            .filter(|(p, _)| is_property(p));
        let Some((property, kind)) = parts else {
            return clash(format!("{property:?} of {name:?} isn't a name and a <type>"));
        };
        if properties.insert(property.to_string(), kind.to_string()).is_some() {
            return clash(format!("the kind {name:?} has {property:?} twice"));
        }
    }
    Ok((
        under(listed.listed_as, name),
        Kind {
            vocabulary: listed.vocabulary,
            properties,
        },
    ))
}

/// Reads a line such as `<lamp> [is | isn't] lit`.
fn pattern(kinds: &Kinds, listed: &Listed, section: &str, entry: &str) -> Result<Pattern, Refused> {
    if topic(entry).is_some() {
        return clash(format!("{entry:?} begins as a step that names its vocabulary"));
    }
    let read = |text: &str| parts(kinds, listed.listed_as, entry, text);
    if let Some((says, gives)) = entry.split_once(" -> ") {
        let gives = gives.strip_prefix('<').and_then(|g| g.strip_suffix('>'));
        let Some(gives) = gives.filter(|_| section == "Actions" && !entry.contains(['[', ']'])) else {
            return clash(format!(
                "{entry:?}: an arrow stands only before the last <type> of an action"
            ));
        };
        let gives = known(kinds, listed.listed_as, gives)?;
        let says = read(says)?;
        if says.iter().any(is_new) {
            return clash(format!("{entry:?} gives a thing and introduces one"));
        }
        return Ok(Pattern {
            vocabulary: listed.vocabulary,
            text: entry.to_string(),
            says,
            opposite: None,
            gives: Some(gives),
        });
    }
    let (says, opposite) = match entry.split_once('[') {
        None => (read(entry)?, None),
        Some((before, rest)) => {
            let wordings = rest
                .split_once(']')
                .and_then(|(w, after)| Some((w.split_once('|')?, after)));
            let Some(((one, other), after)) = wordings.filter(|((_, other), _)| !other.contains(['|', '['])) else {
                return clash(format!("{entry:?} has no [one wording | its opposite]"));
            };
            if section == "Actions" {
                return clash(format!("{entry:?}: an action has no opposite"));
            }
            (
                read(&format!("{before}{one}{after}"))?,
                Some(read(&format!("{before}{other}{after}"))?),
            )
        }
    };
    for wording in [Some(&says), opposite.as_ref()].into_iter().flatten() {
        if wording.iter().any(is_new_value) {
            return clash(format!(
                "{entry:?}: only a thing is new, and a value is what an action gives: -> <type>"
            ));
        }
        let new: Vec<usize> = (0..wording.len()).filter(|i| is_new(&wording[*i])).collect();
        if new.len() > 1 {
            return clash(format!("{entry:?} has more than one <new …>"));
        }
        if section == "Checks"
            && new
                .iter()
                .any(|i| *i + 1 != wording.len() || is_new_value(&wording[*i]))
        {
            return clash(format!("{entry:?}: a check finds a thing, and at its end"));
        }
    }
    Ok(Pattern {
        vocabulary: listed.vocabulary,
        text: entry.to_string(),
        gives: says.iter().filter(|_| section == "Actions").find_map(|p| match p {
            Part::Place { kind, new: true, .. } => Some(kind.clone()),
            _ => None,
        }),
        says,
        opposite,
    })
}

/// All that a step can add to a pattern: a name for what it gives, and the properties of a new thing as a block.
pub fn forms(says: &[Part], gives: bool) -> Vec<Vec<Part>> {
    let new = says.iter().any(is_new);
    let colon = says.iter().any(|p| matches!(p, Part::Place { block: true, .. }));
    let mut all = vec![says.to_vec()];
    if gives || new {
        let at = says.len() - if colon { 2 } else { 0 };
        let mut named = says.to_vec();
        named.splice(at..at, [Part::Word("->".to_string()), Part::Named]);
        all.push(named);
    }
    if new && !colon {
        for mut form in all.clone() {
            form.extend([Part::Word(":".to_string()), Part::Properties]);
            all.push(form);
        }
    }
    all
}

fn is_new(part: &Part) -> bool {
    matches!(part, Part::Place { new: true, .. })
}

fn is_new_value(part: &Part) -> bool {
    matches!(part, Part::Place { new: true, kind, .. } if value::is_type(kind))
}

fn parts(kinds: &Kinds, listed_as: &str, entry: &str, text: &str) -> Result<Vec<Part>, Refused> {
    let words = words(text);
    let mut parts = Vec::new();
    for (i, word) in words.iter().enumerate() {
        let block = i > 0 && words[i - 1] == ":";
        let Some(place) = word.strip_prefix('<').and_then(|w| w.strip_suffix('>')) else {
            if *word == ":" && !(i + 2 == words.len() && words[i + 1].starts_with('<')) {
                return clash(format!("{entry:?}: a colon stands only before a last <type>"));
            }
            if word.starts_with(MARK) || word.contains(['[', ']', '|', '{', '}']) || *word == "->" {
                return clash(format!("{entry:?}: {word:?} can't stand in a pattern"));
            }
            parts.push(Part::Word(word.to_string()));
            continue;
        };
        let (name, new) = place.strip_prefix("new ").map_or((place, false), |name| (name, true));
        let kind = known(kinds, listed_as, name)?;
        if block && (new || !value::is_type(&kind)) {
            return clash(format!("{entry:?}: a colon stands only before a last <type>"));
        }
        parts.push(Part::Place { kind, new, block });
    }
    Ok(parts)
}
