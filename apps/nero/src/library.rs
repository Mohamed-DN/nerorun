//! `nero library …`: the runbook library of the workspace.

use miette::Result;
use nero_runbook::{LifecycleCommand, LifecycleEvent, Stage};
use nero_workspace::identity;

use crate::{LibraryCmd, home, workspace};

/// How a stage reads in a listing.
pub fn stage_name(stage: Stage) -> &'static str {
    match stage {
        Stage::Draft => "draft",
        Stage::InReview => "in review",
        Stage::InUse => "in use",
        Stage::BeingChanged => "in use, being changed",
        Stage::Retired => "retired",
    }
}

fn describe(event: &LifecycleEvent) -> String {
    match event {
        LifecycleEvent::Added { path, .. } => format!("added from {path}"),
        LifecycleEvent::SubmittedForReview {
            hash,
            approvers,
            runbook,
        } => format!(
            "revision {} submitted for review by {} (content {hash})",
            runbook.revision,
            approvers
                .iter()
                .map(|a| a.to_string())
                .collect::<Vec<_>>()
                .join(", ")
        ),
        LifecycleEvent::Approved { .. } => "approved".into(),
        LifecycleEvent::ChangesRequested { reason } => format!("changes requested: {reason}"),
        LifecycleEvent::Published {
            runbook, approvers, ..
        } => {
            if approvers.is_empty() {
                format!("revision {} published without review", runbook.revision)
            } else {
                format!(
                    "revision {} published, approved by {}",
                    runbook.revision,
                    approvers.len()
                )
            }
        }
        LifecycleEvent::DraftOpened => "new draft opened".into(),
        LifecycleEvent::Retired { reason } => format!("retired: {reason}"),
    }
}

pub async fn run(cmd: LibraryCmd) -> Result<()> {
    if let LibraryCmd::Templates = cmd {
        let (mut job, mut section) = ("", "");
        for t in nero_workspace::templates::all() {
            if t.job != job {
                job = t.job;
                section = "";
                println!("\n{}", job.to_uppercase());
            }
            if t.section != section {
                section = t.section;
                println!("\n {section}");
            }
            println!("  {:<30} {:>2} steps  {}", t.slug, t.steps, t.title);
        }
        return Ok(());
    }
    let ws = workspace().await?;
    let key = || identity::load(&home()?).map_err(miette::Report::from);
    let entry = match cmd {
        LibraryCmd::List => {
            for e in ws.library()? {
                let published = e
                    .published()
                    .map(|rb| format!("rev {}", rb.revision))
                    .unwrap_or_else(|| "not published".into());
                println!(
                    "{}  {:<22} {:<14} {}",
                    e.runbook_id(),
                    stage_name(e.stage()),
                    published,
                    e.title()
                );
            }
            return Ok(());
        }
        LibraryCmd::Start { runbook } => {
            let run = ws.start_published(&key()?, runbook).await?;
            println!("{}", run.id());
            return Ok(());
        }
        LibraryCmd::Show { runbook } => ws.library_entry(runbook)?,
        LibraryCmd::Add { file } => ws.library_add(&key()?, &file)?,
        LibraryCmd::New {
            file,
            title,
            template,
        } => ws.library_new_from(&key()?, &file, &title, template.as_deref())?,
        LibraryCmd::Templates => unreachable!("handled above"),
        LibraryCmd::Submit { runbook, approvers } => {
            ws.library_submit_draft(&key()?, runbook, approvers)?
        }
        LibraryCmd::Approve { runbook, hash } => {
            ws.library_change(&key()?, runbook, LifecycleCommand::Approve { hash })?
        }
        LibraryCmd::RequestChanges { runbook, reason } => ws.library_change(
            &key()?,
            runbook,
            LifecycleCommand::RequestChanges { reason },
        )?,
        LibraryCmd::Publish { runbook } => ws.library_publish_draft(&key()?, runbook)?,
        LibraryCmd::Edit { runbook } => {
            ws.library_change(&key()?, runbook, LifecycleCommand::OpenDraft)?
        }
        LibraryCmd::Retire { runbook, reason } => {
            ws.library_change(&key()?, runbook, LifecycleCommand::Retire { reason })?
        }
    };
    println!("{}  {}", entry.runbook_id(), entry.title());
    println!("stage: {}", stage_name(entry.stage()));
    println!("draft file: {}", entry.path());
    if let Some(rb) = entry.published() {
        println!("published: revision {}", rb.revision);
    }
    for device in entry.awaiting() {
        println!("awaiting approval from {device}");
    }
    for event in entry.history() {
        println!(
            "  #{} {}  {}",
            event.seq,
            event.at,
            describe(&event.payload)
        );
    }
    Ok(())
}
