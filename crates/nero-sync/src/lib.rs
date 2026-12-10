//! Sync of runs between devices (milestone M2).
//!
//! Devices work offline and exchange signed events, never states. When two devices record in the
//! same run while apart, its history forks. Every device resolves the fork the same way:
//!
//! 1. [`merge`] gathers every known event of the run, rejects the ones whose signature, hash or
//!    rules do not hold, and walks the history from its creation, taking at each fork the valid
//!    continuation with the lowest hash. That is the *canonical* history, identical on every device
//!    that knows the same events.
//! 2. Events that lost a fork are not deleted. Their author re-applies them on top of the canonical
//!    history with [`rebase`]: each action is decided again by the engine's rules. If the rules no
//!    longer allow it (one device passed a step the other failed), nothing is resolved
//!    automatically: the action is recorded as a note on that step for a person to decide, and
//!    reported as a [`Conflict`].
//!
//! [`reconcile`] runs both for one device; [`Mailbox`] is the first transport: a shared folder
//! (a cloud-drive folder, a network share, a USB stick) where each device only ever creates new
//! files in its own subfolder, so no two devices write the same file.
//!
//! Files are encrypted to the run's participants with [`Seal`] (age, hybrid post-quantum) when all
//! of them have a [`MailboxKey`]; see [`files`] for how they are written.
//!
//! Not yet: direct device-to-device transport, and exclusive-step claims. See
//! `docs/adr/0009-sync-of-runs.md`.

pub mod files;
mod mailbox;
mod merge;
mod rebase;
mod seal;

pub use mailbox::{Fetched, MAX_MAILBOX_FILE, Mailbox, MailboxError};
pub use merge::{MergeError, Merged, merge};
pub use rebase::{Conflict, Rebased, Reconciled, SyncError, rebase, reconcile};
pub use seal::{MailboxKey, OpenError, Seal};

/// A signed event of a run.
pub type Event = nero_log::SignedEvent<nero_runbook::RunEvent>;
