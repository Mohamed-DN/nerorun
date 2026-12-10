//! A runbook's design: how its steps are laid out, which parts show and in what order, a cover,
//! an accent colour, dividers between top-level groups, and a colour and icon per step kind.
//! Saved in the runbook as `design:`, so the cockpit, the printed record and every device show
//! the same thing. It changes how a runbook looks, never what a run records.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::runbook::{DefinitionError, StepKind};

/// Where a step's parts go.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Layout {
    /// Instructions on the left, the command on the right.
    #[default]
    SideBySide,
    /// The command first, the rest below it.
    CommandFirst,
    /// Everything in one column, in the order of `sections`.
    OneColumn,
}

/// A part of a step that the design shows or hides.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Section {
    Instructions,
    Command,
    Expected,
    Rollback,
    /// The values the step asks for (its fields).
    Values,
}

impl Section {
    /// Every section, in the default order.
    pub const ALL: [Section; 5] = [
        Section::Instructions,
        Section::Command,
        Section::Expected,
        Section::Rollback,
        Section::Values,
    ];
}

/// The first page of the runbook: who owns it and what it is for.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Cover {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub owner: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub team: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<String>,
    /// One or two sentences on what the runbook does.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub summary: Option<String>,
    /// A logo or picture next to the runbook, by its path relative to the runbook's folder.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub image: Option<String>,
}

/// The colour and icon of one step kind.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct KindStyle {
    pub kind: StepKind,
    /// `#RRGGBB`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub colour: Option<String>,
    /// One of [`ICONS`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
}

/// The icons a design may name.
pub const ICONS: [&str; 10] = [
    "terminal", "database", "hand", "flag", "layers", "link", "check", "alert", "clock", "user",
];

/// How a runbook looks. Every field has a default, so `design: {}` is the plain look.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Design {
    #[serde(default, skip_serializing_if = "is_default")]
    pub layout: Layout,
    /// The parts shown on each step, in this order. Empty: all of them, in the default order.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sections: Vec<Section>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cover: Option<Cover>,
    /// `#RRGGBB`, used for headings, the progress bar and passed steps.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub accent: Option<String>,
    /// A rule between top-level groups.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub dividers: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub kinds: Vec<KindStyle>,
}

fn is_default(layout: &Layout) -> bool {
    *layout == Layout::default()
}

fn is_colour(text: &str) -> bool {
    text.len() == 7 && text.starts_with('#') && text[1..].chars().all(|c| c.is_ascii_hexdigit())
}

/// A path relative to the runbook's folder that stays inside it: no `..`, no root, no drive, no
/// scheme.
fn is_local_path(path: &str) -> bool {
    !path.is_empty()
        && !path.starts_with(['/', '\\'])
        && !path.contains(':')
        && path
            .split(['/', '\\'])
            .all(|part| part != ".." && !part.is_empty())
}

impl Design {
    /// The sections shown, in order.
    pub fn shown(&self) -> Vec<Section> {
        if self.sections.is_empty() {
            Section::ALL.to_vec()
        } else {
            self.sections.clone()
        }
    }

    /// The style of a step kind, if the design gives one.
    pub fn kind_style(&self, kind: StepKind) -> Option<&KindStyle> {
        self.kinds.iter().find(|k| k.kind == kind)
    }

    pub(crate) fn validate(&self) -> Result<(), DefinitionError> {
        let bad = |field: &str, reason: String| DefinitionError::BadDesign {
            field: field.to_owned(),
            reason,
        };
        for (i, s) in self.sections.iter().enumerate() {
            if self.sections[..i].contains(s) {
                return Err(bad("sections", format!("`{s:?}` is listed twice")));
            }
        }
        if let Some(accent) = &self.accent
            && !is_colour(accent)
        {
            return Err(bad(
                "accent",
                format!("`{accent}` is not a colour like #2F6F4E"),
            ));
        }
        for (i, k) in self.kinds.iter().enumerate() {
            if self.kinds[..i].iter().any(|o| o.kind == k.kind) {
                return Err(bad("kinds", format!("`{:?}` is styled twice", k.kind)));
            }
            if let Some(colour) = &k.colour
                && !is_colour(colour)
            {
                return Err(bad(
                    "kinds",
                    format!("`{colour}` is not a colour like #2F6F4E"),
                ));
            }
            if let Some(icon) = &k.icon
                && !ICONS.contains(&icon.as_str())
            {
                return Err(bad(
                    "kinds",
                    format!("icon `{icon}` is not one of: {}", ICONS.join(", ")),
                ));
            }
        }
        if let Some(cover) = &self.cover {
            if cover.tags.len() > 20
                || cover
                    .tags
                    .iter()
                    .any(|t| t.trim().is_empty() || t.len() > 40)
            {
                return Err(bad(
                    "cover",
                    "at most 20 tags of up to 40 characters".into(),
                ));
            }
            if let Some(image) = &cover.image
                && !is_local_path(image)
            {
                return Err(bad(
                    "cover",
                    format!("image `{image}` must be a file next to the runbook, without `..`"),
                ));
            }
        }
        Ok(())
    }
}
