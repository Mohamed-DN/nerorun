//! Windows of their own for a run (a linked runbook's child run) or for one pane of a run (the
//! steps, the signed history or the current step), for a second monitor. Each window loads the
//! same page with the run, and the pane, in its address; the page follows the run as the main
//! window does.

use nero_core::RunId;

/// What a window shows besides the whole run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pane {
    Steps,
    History,
    Step,
}

impl Pane {
    pub fn parse(name: &str) -> Result<Self, String> {
        match name {
            "steps" => Ok(Pane::Steps),
            "history" => Ok(Pane::History),
            "step" => Ok(Pane::Step),
            other => Err(format!("`{other}` is not a pane: steps, history or step.")),
        }
    }

    fn name(self) -> &'static str {
        match self {
            Pane::Steps => "steps",
            Pane::History => "history",
            Pane::Step => "step",
        }
    }

    fn words(self) -> &'static str {
        match self {
            Pane::Steps => "steps",
            Pane::History => "signed history",
            Pane::Step => "current step",
        }
    }
}

/// A window to open: its label (one per run and pane, so a second request finds it), the page
/// address and the title.
#[derive(Debug, PartialEq, Eq)]
pub struct Plan {
    pub label: String,
    pub url: String,
    pub title: String,
}

fn run_id(run: &str) -> Result<RunId, String> {
    run.trim()
        .parse()
        .map_err(|_| format!("`{run}` is not a run id."))
}

fn compact(id: RunId) -> String {
    id.to_string().replace('-', "")
}

/// A run in a window of its own, with the run it does a step of, if any.
pub fn run_window(run: &str, parent: Option<&str>) -> Result<Plan, String> {
    let id = run_id(run)?;
    let mut url = format!("index.html?run={id}");
    if let Some(p) = parent {
        url.push_str(&format!("&parent={}", run_id(p)?));
    }
    Ok(Plan {
        label: format!("run-{}", compact(id)),
        url,
        title: format!("nerorun: run {}", &id.to_string()[..8]),
    })
}

/// One pane of a run in a window of its own.
pub fn pane_window(run: &str, pane: &str) -> Result<Plan, String> {
    let id = run_id(run)?;
    let pane = Pane::parse(pane)?;
    Ok(Plan {
        label: format!("pane-{}-{}", pane.name(), compact(id)),
        url: format!("index.html?run={id}&pane={}", pane.name()),
        title: format!("nerorun: {} of run {}", pane.words(), &id.to_string()[..8]),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const RUN: &str = "0193a5f0-7a2e-7000-8000-00000000d3a1";

    #[test]
    fn a_pane_window_has_one_label_per_run_and_pane() {
        let p = pane_window(RUN, "history").unwrap();
        assert_eq!(p.label, "pane-history-0193a5f07a2e7000800000000000d3a1");
        assert_eq!(p.url, format!("index.html?run={RUN}&pane=history"));
        assert!(p.title.contains("signed history"));
        assert_ne!(
            pane_window(RUN, "steps").unwrap().label,
            p.label,
            "each pane its own window"
        );
        assert!(pane_window(RUN, "everything").is_err());
        assert!(pane_window("nope", "steps").is_err());
    }

    #[test]
    fn a_run_window_names_its_parent() {
        let p = run_window(RUN, Some(RUN)).unwrap();
        assert_eq!(p.label, "run-0193a5f07a2e7000800000000000d3a1");
        assert_eq!(p.url, format!("index.html?run={RUN}&parent={RUN}"));
        assert!(run_window(RUN, Some("x")).is_err());
    }

    #[test]
    fn labels_match_the_capability_windows() {
        let caps: serde_json::Value =
            serde_json::from_str(include_str!("../capabilities/default.json")).unwrap();
        let globs: Vec<&str> = caps["windows"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|w| w.as_str())
            .collect();
        for label in [
            run_window(RUN, None).unwrap().label,
            pane_window(RUN, "step").unwrap().label,
        ] {
            assert!(
                globs
                    .iter()
                    .any(|g| g.strip_suffix('*').is_some_and(|p| label.starts_with(p))),
                "{label} is not in {globs:?}: the window could call no command"
            );
        }
    }
}
