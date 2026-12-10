//! Plain-text run status for the terminal.

use std::fmt::Write;

use nero_runbook::RunState;

pub fn render(s: &RunState) -> String {
    let mut out = String::new();
    let _ = writeln!(out, "{} (rev {}) — run {}", s.title, s.revision, s.run);
    if let Some(reason) = &s.cancelled {
        let _ = writeln!(out, "CANCELLED: {reason}");
    }
    for entry in s.outline() {
        let step = entry.step;
        let attempt = step.attempts.last();
        let duration = attempt
            .and_then(|a| a.duration_seconds())
            .map(|d| format!("{}m{:02}s", d / 60, d % 60))
            .unwrap_or_default();
        let mut flags = Vec::new();
        if step.attempts.len() > 1 {
            flags.push(format!("attempt {}", step.attempts.len()));
        }
        if step.needs_verification {
            flags.push("in progress · outcome not recorded yet".to_owned());
        }
        match s.proof(step) {
            Some(nero_runbook::Proof::Confirmed) => {
                flags.push("confirmed by a second person".to_owned())
            }
            Some(nero_runbook::Proof::AgentDeclared) => {
                flags.push("declared by an AI agent".to_owned())
            }
            _ => {}
        }
        if let Some(gate) = &step.gate {
            flags.push(format!(
                "{:?} by {}: {}",
                gate.decision,
                gate.by.short(),
                gate.rationale
            ));
        }
        let _ = writeln!(
            out,
            "  {:<10} {:<8} {:<14} {:>8}  {}{}{}",
            step.state.to_string(),
            entry.label,
            step.def.id.as_str(),
            duration,
            "  ".repeat(entry.depth),
            step.def.title,
            if flags.is_empty() {
                String::new()
            } else {
                format!("  [{}]", flags.join("; "))
            }
        );
    }
    out
}
