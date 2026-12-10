//! Finding secrets in text before it is signed. A signed event is kept and synced for ever, so a
//! token pasted into a note must never reach a signature: text typed during a run is cleaned with
//! [`redact`] (the secret becomes `[secret removed: <kind>]`), and a runbook holding a secret is
//! refused ([`scan_runbook`]) rather than changed behind its author's back.
//!
//! The patterns favour well-known shapes (cloud and service tokens, JWTs, private keys, passwords
//! in URLs and `password=` assignments). They cannot catch every secret: a bare random string
//! looks like any other word. Operators are still told never to paste secrets.

use std::sync::LazyLock;

use regex::Regex;

use crate::{Runbook, StepId};

/// Text after redaction, and the kinds of secret removed, in order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Redacted {
    pub text: String,
    pub removed: Vec<&'static str>,
}

/// How a secret is found and what part of the match is replaced (the capture group `secret`, or
/// the whole match).
struct Pattern {
    kind: &'static str,
    regex: Regex,
}

fn pattern(kind: &'static str, re: &str) -> Pattern {
    Pattern {
        kind,
        regex: Regex::new(re).expect("secret pattern compiles"),
    }
}

static PATTERNS: LazyLock<Vec<Pattern>> = LazyLock::new(|| {
    vec![
        pattern(
            "private key",
            r"-----BEGIN [A-Z0-9 ]*PRIVATE KEY-----[\s\S]*?(?:-----END [A-Z0-9 ]*PRIVATE KEY-----|\z)",
        ),
        pattern("age secret key", r"AGE-SECRET-KEY-(?:PQ-)?1[0-9A-Z]{40,}"),
        pattern(
            "AWS access key",
            r"\b(?:AKIA|ASIA|AGPA|AIDA|AROA)[0-9A-Z]{16}\b",
        ),
        pattern(
            "GitHub token",
            r"\b(?:gh[pousr]_[A-Za-z0-9]{36,}|github_pat_[A-Za-z0-9_]{60,})",
        ),
        pattern("Slack token", r"\bxox[abprs]-[A-Za-z0-9-]{10,}"),
        pattern("Google API key", r"\bAIza[0-9A-Za-z_\-]{35}"),
        pattern("Stripe key", r"\b(?:sk|rk)_live_[0-9A-Za-z]{16,}"),
        pattern("API key", r"\bsk-(?:ant-|proj-)?[A-Za-z0-9_\-]{32,}"),
        pattern(
            "JWT",
            r"\beyJ[A-Za-z0-9_\-]{8,}\.eyJ[A-Za-z0-9_\-]{8,}\.[A-Za-z0-9_\-]{8,}",
        ),
        pattern(
            "password in URL",
            r"[A-Za-z][A-Za-z0-9+.\-]*://[^\s:/@]+:(?P<secret>[^\s@/]+)@",
        ),
        pattern(
            "password",
            r#"(?i)\b(?:password|passwd|pwd|secret|token|api[_\-]?key|access[_\-]?key|client[_\-]?secret|aws_secret_access_key|accountkey|sharedaccesskey)\s*[:=]\s*"?(?P<secret>[^\s;"',]+)"#,
        ),
    ]
});

/// Removes every secret the patterns recognise.
pub fn redact(text: &str) -> Redacted {
    let mut text = text.to_owned();
    let mut found: Vec<(usize, &'static str)> = Vec::new();
    for p in PATTERNS.iter() {
        let marker = format!("[secret removed: {}]", p.kind);
        let mut out = String::with_capacity(text.len());
        let mut last = 0;
        for caps in p.regex.captures_iter(&text) {
            let whole = caps.get(0).expect("match");
            let secret = caps.name("secret").unwrap_or(whole);
            // A value already replaced by an earlier pattern is not a new secret.
            if secret.as_str().starts_with("[secret removed") {
                continue;
            }
            out.push_str(&text[last..secret.start()]);
            out.push_str(&marker);
            last = secret.end();
            found.push((whole.start(), p.kind));
        }
        if last > 0 {
            out.push_str(&text[last..]);
            text = out;
        }
    }
    found.sort_by_key(|(at, _)| *at);
    Redacted {
        text,
        removed: found.into_iter().map(|(_, kind)| kind).collect(),
    }
}

/// A secret found in a runbook.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Finding {
    /// The step it is in; `None` for the runbook's own title, variables and open points.
    pub step: Option<StepId>,
    /// Which part: `title`, `command`, `expected`, `rollback`...
    pub part: &'static str,
    pub kind: &'static str,
}

/// Every secret in a runbook's text, by step and part.
pub fn scan_runbook(runbook: &Runbook) -> Vec<Finding> {
    let mut out = Vec::new();
    let mut look = |step: Option<&StepId>, part: &'static str, text: &str| {
        for kind in redact(text).removed {
            out.push(Finding {
                step: step.cloned(),
                part,
                kind,
            });
        }
    };
    look(None, "title", &runbook.title);
    for v in &runbook.variables {
        look(None, "variable label", &v.label);
        if let Some(d) = &v.default {
            look(None, "variable default", d);
        }
        if let Some(h) = &v.hint {
            look(None, "variable hint", h);
        }
    }
    for p in &runbook.open_points {
        look(None, "open point", p);
    }
    for s in &runbook.steps {
        let id = Some(&s.id);
        look(id, "title", &s.title);
        for (part, text) in [
            ("command", &s.command),
            ("expected", &s.expected),
            ("rollback", &s.rollback),
            ("agent_override", &s.agent_override),
            ("instructions", &s.instructions),
        ] {
            if let Some(text) = text {
                look(id, part, text);
            }
        }
        for f in &s.fields {
            look(id, "fields", &f.label);
            for c in &f.choices {
                look(id, "fields", c);
            }
        }
    }
    out
}
