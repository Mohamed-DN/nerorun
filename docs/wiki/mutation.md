# Mutation testing (nero-sync, nero-log)

cargo-mutants changes the code on purpose (an `==` becomes `!=`, a function returns a default) and
runs the tests: a change no test notices is a place where a real bug would go unnoticed too.
Run locally with `cargo mutants -p nero-sync -p nero-log -j 4`; weekly in
`.github/workflows/mutants.yml`.

## 2026-12-10 (phase 7)

First run: 179 mutants, 114 caught, 42 unviable (do not compile), **23 missed**. Sixteen were real
gaps, now closed by tests:

| Missed | Test that now catches it |
|---|---|
| `format_one` returns 0, `is_format_one` always true | `nero-log/tests/format_v2.rs`: v1 events without a format field, v2 written with it |
| `Debug` of `DeviceKey` / `MailboxKey` returns nothing | key display shows the public half, never the secret |
| merge: no-creation arm deleted | `events_without_their_creation_wait_rather_than_count_as_a_second_creation` |
| merge: `reject_descendants` removed | `everything_built_on_a_rejected_event_is_rejected_with_it` (checks the reason) |
| rebase: "already re-applied" matched by content alone | `identical_notes_from_two_devices_are_two_actions` |
| reconcile: `received` and `others_off_branch` conditions | `received_counts_only_what_was_new_to_this_device`, `another_devices_lost_event_is_counted...` |
| mailbox: size limit arithmetic | `a_mailbox_file_of_exactly_the_limit_is_still_read` |
| mailbox: `runs()` of a new mailbox, sealed re-publish | `a_new_mailbox_has_no_runs`, `sending_the_same_events_sealed_twice_makes_one_file` |
| files: `replace` does nothing, fallback error taken as "exists" | `replace_writes_the_new_content`, `without_hard_links_a_missing_folder_is_an_error_too` |

Accepted (equivalent or not testable portably), 7:

- `files.rs` hard-link branch conditions (4): on a file system with hard links, the link and the
  exclusive-create paths give the same visible result. The fallback itself is tested with
  `Links::Avoid`.
- `mailbox.rs` "not found" guards in `runs()` and `fetch_with()` (2 + 1): the mutant treats any
  read error as an empty folder; provoking a permission error portably in a test is not worth it.

The state-machine model (`nero-sync/tests/model.rs`, proptest-state-machine) runs with the normal
tests: four devices act, sync and get revoked in random order; after every step every history is
valid and nothing already sent leaves the mailbox; at the end all converge, nothing is applied
twice, nothing a device signed after its revocation is accepted.
