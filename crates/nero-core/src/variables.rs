//! Runbook variables: values declared once in the runbook (a folder, a schema list, a dump file
//! pattern), written `{{NAME}}` in commands and instructions, and filled during the run.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// A value the runbook needs from the people running it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct VariableDef {
    /// The name used in `{{NAME}}`: a letter or `_`, then letters, digits and `_`.
    pub id: String,
    /// What the operator sees.
    pub label: String,
    /// The value used until someone sets another.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default: Option<String>,
    /// No step that uses it can start until it has a value.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub required: bool,
    /// A hint for the operator, for example where to find the value.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hint: Option<String>,
}

/// Whether `name` is a valid variable name.
pub fn valid_name(name: &str) -> bool {
    let mut chars = name.chars();
    chars
        .next()
        .is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
}

/// A piece of a text: plain text, or a `{{NAME}}` placeholder.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Piece<'a> {
    Text(&'a str),
    Var(&'a str),
}

/// Splits `text` into plain text and placeholders. `{{ NAME }}` may have spaces inside the
/// braces; anything else between braces is plain text.
pub fn pieces(text: &str) -> Vec<Piece<'_>> {
    let mut out = Vec::new();
    let mut plain_from = 0;
    let mut at = 0;
    while let Some(open) = text[at..].find("{{").map(|i| at + i) {
        let Some(close) = text[open + 2..].find("}}").map(|i| open + 2 + i) else {
            break;
        };
        let name = text[open + 2..close].trim();
        if valid_name(name) {
            if open > plain_from {
                out.push(Piece::Text(&text[plain_from..open]));
            }
            out.push(Piece::Var(name));
            plain_from = close + 2;
            at = close + 2;
        } else {
            at = open + 2;
        }
    }
    if plain_from < text.len() {
        out.push(Piece::Text(&text[plain_from..]));
    }
    out
}

/// The names used in `text`, in order of first use.
pub fn names(text: &str) -> Vec<&str> {
    let mut out: Vec<&str> = Vec::new();
    for p in pieces(text) {
        if let Piece::Var(name) = p
            && !out.contains(&name)
        {
            out.push(name);
        }
    }
    out
}

/// `text` with every placeholder that `value` knows replaced; the others stay `{{NAME}}`.
pub fn substitute<'a>(text: &str, value: impl Fn(&str) -> Option<&'a str>) -> String {
    let mut out = String::with_capacity(text.len());
    for p in pieces(text) {
        match p {
            Piece::Text(t) => out.push_str(t),
            Piece::Var(name) => match value(name) {
                Some(v) => out.push_str(v),
                None => {
                    out.push_str("{{");
                    out.push_str(name);
                    out.push_str("}}");
                }
            },
        }
    }
    out
}
