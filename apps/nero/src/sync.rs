//! `nero sync`: exchange runs with other devices through a mailbox folder.

use std::path::PathBuf;

use miette::{IntoDiagnostic, Result, miette};
use nero_sync::Mailbox;
use nero_workspace::{RunSync, Workspace};

const REMEMBERED: &str = "mailbox";

/// The mailbox to use: the one given, else `NERO_MAILBOX`, else the one this workspace used last.
fn choose(ws: &Workspace, given: Option<PathBuf>) -> Result<PathBuf> {
    let remembered = ws.root().join(nero_workspace::DIR).join(REMEMBERED);
    if let Some(path) = given.or_else(|| std::env::var_os("NERO_MAILBOX").map(PathBuf::from)) {
        let absolute = std::path::absolute(&path).into_diagnostic()?;
        std::fs::write(&remembered, absolute.to_string_lossy().as_bytes()).into_diagnostic()?;
        return Ok(absolute);
    }
    match std::fs::read_to_string(&remembered) {
        Ok(text) => Ok(PathBuf::from(text.trim())),
        Err(_) => Err(miette!(
            help = "pass a shared folder, for example a folder of your cloud drive: nero sync <folder>",
            "no mailbox folder chosen yet"
        )),
    }
}

pub async fn sync(ws: &Workspace, given: Option<PathBuf>) -> Result<()> {
    let path = choose(ws, given)?;
    let mailbox = Mailbox::open(&path).map_err(nero_workspace::Error::from)?;
    let me = ws.device_key()?.device_id();
    let synced = ws.sync(&mailbox).await?;
    println!("mailbox {}", path.display());
    if synced.runs.is_empty() && synced.failed.is_empty() {
        println!("  no runs yet on this device or in the mailbox");
    }
    for result in &synced.runs {
        print!("{}", render(result, me));
    }
    for (run, error) in &synced.failed {
        println!("run {run}\n  NOT SYNCED: {error}");
    }
    if !synced.failed.is_empty() {
        miette::bail!(
            "{} run(s) could not be synced; the others were",
            synced.failed.len()
        );
    }
    Ok(())
}

fn render(result: &RunSync, me: nero_core::DeviceId) -> String {
    let r = &result.report;
    let mut out = format!("{} — run {}\n", result.title, result.run);
    if r.is_noop() && r.conflicts.is_empty() {
        out.push_str("  up to date\n");
    } else {
        let mut parts = vec![
            format!("sent {}", r.publish.len()),
            format!("received {}", r.received),
        ];
        if !r.reapplied.is_empty() {
            parts.push(format!("re-applied {} of yours", r.reapplied.len()));
        }
        if !r.already.is_empty() {
            parts.push(format!(
                "{} already recorded by another device",
                r.already.len()
            ));
        }
        out.push_str(&format!("  {}\n", parts.join(", ")));
    }
    for c in &r.conflicts {
        let who = if c.original.author == me {
            "you".to_owned()
        } else {
            c.original.author.short()
        };
        out.push_str(&format!(
            "  CONFLICT: {who} {} offline at {}; not applied because {}\n",
            c.original.payload.describe(),
            c.original.at,
            c.reason
        ));
        out.push_str(if c.noted {
            "            recorded as a note on the step: a person must decide\n"
        } else {
            "            could not be noted in the run (it may be cancelled): decide by hand\n"
        });
    }
    if r.others_off_branch > 0 {
        out.push_str(&format!(
            "  {} event(s) of other devices lost a fork; each device re-applies its own when it syncs\n",
            r.others_off_branch
        ));
    }
    if !r.rejected.is_empty() {
        out.push_str(&format!(
            "  ignored {} event(s) that fail their signature or the rules, or wait for earlier events\n",
            r.rejected.len()
        ));
    }
    if !result.unsealed.is_empty() {
        let who: Vec<String> = result.unsealed.iter().map(|d| d.short()).collect();
        out.push_str(&format!(
            "  NOT ENCRYPTED: no mailbox key for {}; invite again with --mailbox-key (their `nero whoami --mailbox-key`)\n",
            who.join(", ")
        ));
    }
    if result.not_for_me > 0 {
        out.push_str(&format!(
            "  {} encrypted file(s) are not for this device (sent before it had a key, or after it was revoked)\n",
            result.not_for_me
        ));
    }
    if !result.unreadable.is_empty() {
        out.push_str(&format!(
            "  skipped {} file(s) not readable yet (still being copied?)\n",
            result.unreadable.len()
        ));
    }
    out
}
