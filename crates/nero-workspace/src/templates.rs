//! Ready-made runbooks to start from. Each template is a complete Markdown runbook in
//! `templates/`, built into the binary; a new runbook made from one gets a fresh id and the title
//! the person chose, and is then theirs to change.

use std::sync::LazyLock;

use nero_core::RunbookId;

pub use crate::template_list::JOBS;
use crate::template_list::SOURCES;

/// A runbook to start from.
#[derive(Clone, Debug)]
pub struct Template {
    /// Short name, used to pick it: `postgres-major-upgrade`.
    pub slug: &'static str,
    /// Who it is for: one of the jobs of [`JOBS`].
    pub job: &'static str,
    /// The section of that job it belongs to.
    pub section: &'static str,
    /// The title written in the template.
    pub title: String,
    /// The first paragraph of its introduction.
    pub summary: String,
    /// How many steps it has, sub-steps included.
    pub steps: usize,
    /// The Markdown runbook itself.
    pub text: &'static str,
}

static ALL: LazyLock<Vec<Template>> = LazyLock::new(|| {
    SOURCES
        .iter()
        .map(|&(slug, job, section, text)| Template {
            slug,
            job,
            section,
            title: front_value(text, "title").unwrap_or_default(),
            summary: summary(text),
            steps: text.lines().filter(|l| is_step_heading(l)).count(),
            text,
        })
        .collect()
});

/// Every template, grouped by job and section in the order of [`JOBS`].
pub fn all() -> &'static [Template] {
    &ALL
}

/// The template named `slug`.
pub fn find(slug: &str) -> Option<&'static Template> {
    all().iter().find(|t| t.slug == slug)
}

/// The template's text with `id` and `title` in place of its own: in the front matter and in the
/// `# Title` heading that repeats it.
pub fn instantiate(text: &str, id: RunbookId, title: &str) -> String {
    let title = title.replace(['\n', '\r'], " ");
    let old_title = front_value(text, "title");
    let mut out = String::with_capacity(text.len() + title.len());
    let mut fences = 0;
    let mut in_front = false;
    for (i, line) in text.lines().enumerate() {
        if line == "---" && fences < 2 {
            fences += 1;
            in_front = fences == 1;
        } else if in_front && line.starts_with("id:") {
            out.push_str(&format!("id: {id}\n"));
            continue;
        } else if in_front && line.starts_with("title:") {
            out.push_str(&format!("title: {title:?}\n"));
            continue;
        } else if !in_front
            && i > 0
            && old_title
                .as_deref()
                .is_some_and(|old| line.strip_prefix("# ") == Some(old))
        {
            out.push_str(&format!("# {title}\n"));
            continue;
        }
        out.push_str(line);
        out.push('\n');
    }
    out
}

/// A value of the front matter, unquoted: `title: "A title"` gives `A title`.
fn front_value(text: &str, key: &str) -> Option<String> {
    let front = text.strip_prefix("---\n")?.split("\n---\n").next()?;
    let raw = front
        .lines()
        .find_map(|l| l.strip_prefix(key)?.strip_prefix(':'))?
        .trim();
    Some(
        match raw.strip_prefix('"').and_then(|r| r.strip_suffix('"')) {
            Some(quoted) => quoted.replace("\\\"", "\""),
            None => raw.to_owned(),
        },
    )
}

/// The first paragraph after the `# Title` heading, on one line.
fn summary(text: &str) -> String {
    let body = text
        .strip_prefix("---\n")
        .and_then(|t| t.split_once("\n---\n"))
        .map_or(text, |(_, body)| body);
    body.lines()
        .skip_while(|l| !l.starts_with("# "))
        .skip(1)
        .skip_while(|l| l.trim().is_empty())
        .take_while(|l| !l.trim().is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// A heading that starts a step: `## Title {#id}`, any depth below the title.
fn is_step_heading(line: &str) -> bool {
    line.starts_with("##") && line.trim_end().ends_with('}') && line.contains("{#")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_summary_is_the_first_paragraph() {
        let t = find("ntp-time-drift").unwrap();
        assert_eq!(
            t.summary,
            "Wrong clocks break TLS, Kerberos, cluster leases and log timelines."
        );
    }

    #[test]
    fn sub_steps_count_as_steps() {
        assert_eq!(find("server-onboarding").unwrap().steps, 10);
    }

    #[test]
    fn every_section_has_a_template_and_they_come_in_gallery_order() {
        let order: Vec<(&str, &str)> = JOBS
            .iter()
            .flat_map(|(job, sections)| sections.iter().map(move |s| (*job, *s)))
            .collect();
        for pair in &order {
            assert!(
                all().iter().any(|t| (t.job, t.section) == *pair),
                "{pair:?}"
            );
        }
        let mut seen: Vec<(&str, &str)> = all().iter().map(|t| (t.job, t.section)).collect();
        seen.dedup();
        assert_eq!(seen, order);
    }
}
