use assert_cmd::Command;
use predicates::prelude::*;
use std::path::Path;

const FIXTURE: &str = include_str!("../../../fixtures/synthetic/db-migration.yaml");

struct Env {
    dir: tempfile::TempDir,
}

impl Env {
    fn new() -> Self {
        let env = Self {
            dir: tempfile::tempdir().unwrap(),
        };
        std::fs::write(env.path().join("migration.yaml"), FIXTURE).unwrap();
        env.nero(&["init"]).assert().success();
        env
    }

    fn path(&self) -> &Path {
        self.dir.path()
    }

    /// Runs `nero` as the default operator identity.
    fn nero(&self, args: &[&str]) -> Command {
        let mut cmd = Command::cargo_bin("nero").unwrap();
        cmd.current_dir(self.path())
            .env("NERO_HOME", self.path().join("home"))
            .args(args);
        cmd
    }

    /// Runs `nero` as a second person (the approver).
    fn as_approver(&self, args: &[&str]) -> Command {
        let mut cmd = self.nero(args);
        cmd.env("NERO_HOME", self.path().join("approver-home"));
        cmd
    }

    fn ok(&self, args: &[&str]) -> String {
        let out = self
            .nero(args)
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();
        String::from_utf8(out).unwrap()
    }
}

#[test]
fn validate_accepts_the_fixture_and_rejects_cycles() {
    let env = Env::new();
    env.nero(&["validate", "migration.yaml"])
        .assert()
        .success()
        .stdout(predicate::str::contains("6 steps"));

    std::fs::write(
        env.path().join("cycle.yaml"),
        "id: 0193a5f0-0000-7000-8000-0000000000cc\ntitle: c\nrevision: 1\nsteps:\n  - {id: a, title: a, kind: manual, depends_on: [b]}\n  - {id: b, title: b, kind: manual, depends_on: [a]}\n",
    )
    .unwrap();
    env.nero(&["validate", "cycle.yaml"])
        .assert()
        .failure()
        .stderr(predicate::str::contains("cycle"));
}

#[test]
fn full_run_is_recorded_verified_and_exported() {
    let env = Env::new();
    let run = env
        .ok(&["run", "start", "migration.yaml", "--quiet"])
        .trim()
        .to_owned();

    for step in ["freeze", "backup"] {
        env.ok(&["step", "start", &run, step]);
        env.ok(&["step", "pass", &run, step, "--note", "done"]);
    }

    // The operator cannot approve their own work…
    env.nero(&["gate", "go", &run, "go-migrate", "--rationale", "ok"])
        .assert()
        .failure()
        .stderr(predicate::str::contains(
            "approved by someone who did not execute",
        ));
    // …a second identity can, once the creator has invited it.
    env.as_approver(&["init"]).assert().success();
    env.as_approver(&["gate", "go", &run, "go-migrate", "--rationale", "early"])
        .assert()
        .failure()
        .stderr(predicate::str::contains("not a participant"));
    let approver = String::from_utf8(
        env.as_approver(&["whoami"])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone(),
    )
    .unwrap();
    env.ok(&["run", "invite", &run, approver.trim()]);
    env.as_approver(&[
        "gate",
        "go",
        &run,
        "go-migrate",
        "--rationale",
        "backup verified",
    ])
    .assert()
    .success();

    env.ok(&["step", "start", &run, "migrate"]);
    let status = env.ok(&["run", "status", &run]);
    assert!(status.contains("RUNNING"), "{status}");
    assert!(status.contains("PASSED"), "{status}");

    env.nero(&["run", "verify", &run])
        .assert()
        .success()
        .stdout(predicate::str::contains("verified"));

    env.ok(&["run", "export", &run, "-o", "evidence.json"]);
    let pack: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(env.path().join("evidence.json")).unwrap())
            .unwrap();
    assert_eq!(pack["format"], "nerorun.evidence/1");
    assert_eq!(pack["verified"], true);
    // Each process reopens the run, so a running step is flagged until its outcome is recorded.
    assert_eq!(pack["steps"][3]["state"], "RUNNING");
    assert_eq!(pack["steps"][3]["needs_verification"], true);

    env.nero(&["pack", "verify", "evidence.json"])
        .assert()
        .success()
        .stdout(predicate::str::contains("evidence verified"))
        .stdout(predicate::str::contains(
            "Not proven: that two devices are two people",
        ));
    let mut forged = pack.clone();
    forged["steps"][3]["state"] = "PASSED".into();
    std::fs::write(env.path().join("forged.json"), forged.to_string()).unwrap();
    env.nero(&["pack", "verify", "forged.json"])
        .assert()
        .failure()
        .stderr(predicate::str::contains("does not match"));
}

#[test]
fn starting_out_of_order_explains_why() {
    let env = Env::new();
    let run = env
        .ok(&["run", "start", "migration.yaml", "--quiet"])
        .trim()
        .to_owned();
    env.nero(&["step", "start", &run, "migrate"])
        .assert()
        .failure()
        .stderr(predicate::str::contains("waiting on: go-migrate"));
}

#[test]
fn runs_are_listed() {
    let env = Env::new();
    let run = env
        .ok(&["run", "start", "migration.yaml", "--quiet"])
        .trim()
        .to_owned();
    assert!(env.ok(&["run", "list"]).contains(&run));
}

#[test]
fn deleting_the_newest_events_is_noticed() {
    let env = Env::new();
    let run = env
        .ok(&["run", "start", "migration.yaml", "--quiet"])
        .trim()
        .to_owned();
    env.ok(&["step", "start", &run, "freeze"]);
    env.ok(&["step", "fail", &run, "freeze", "--note", "broke the demo"]);

    // Someone removes the failure straight from the database file.
    let db = env.path().join(".nero").join("nero.db");
    tokio::runtime::Builder::new_current_thread()
        .build()
        .unwrap()
        .block_on(async {
            let conn = turso::Builder::new_local(db.to_str().unwrap())
                .build()
                .await
                .unwrap()
                .connect()
                .unwrap();
            conn.execute("DELETE FROM events WHERE seq = 3", ())
                .await
                .unwrap();
        });

    env.nero(&["run", "status", &run])
        .assert()
        .failure()
        .stderr(predicate::str::contains("not the one this device saw"));
}

#[test]
fn init_never_replaces_a_damaged_key() {
    let env = Env::new();
    let key_file = env.path().join("home").join("device.key");
    let damaged = format!("\u{feff}{}", std::fs::read_to_string(&key_file).unwrap());
    std::fs::write(&key_file, &damaged).unwrap();

    env.nero(&["init"])
        .assert()
        .failure()
        .stderr(predicate::str::contains("damaged"));
    assert_eq!(std::fs::read_to_string(&key_file).unwrap(), damaged);
}

#[test]
fn two_devices_exchange_a_run_through_a_mailbox_folder() {
    let laptop = Env::new();
    let desktop = Env::new();
    let shared = tempfile::tempdir().unwrap();
    let mailbox = shared.path().join("nerorun-box");
    let mailbox = mailbox.to_str().unwrap();

    let run = laptop.ok(&["run", "start", "migration.yaml", "--quiet"]);
    let run = run.trim();
    let desk_id = desktop.ok(&["whoami"]);
    let desk_key = desktop.ok(&["whoami", "--mailbox-key"]);
    assert!(desk_key.starts_with("age1pq1"), "{desk_key}");
    laptop.ok(&[
        "run",
        "invite",
        run,
        desk_id.trim(),
        "--mailbox-key",
        desk_key.trim(),
    ]);
    laptop.ok(&["step", "start", run, "freeze"]);

    let sent = laptop.ok(&["sync", mailbox]);
    assert!(sent.contains("sent 3"), "{sent}");
    assert!(!sent.contains("NOT ENCRYPTED"), "{sent}");
    let got = desktop.ok(&["sync", mailbox]);
    assert!(got.contains("received 3"), "{got}");

    // The desktop records in the run; the folder is remembered from now on.
    desktop.ok(&["step", "pass", run, "freeze", "--note", "freeze announced"]);
    desktop.ok(&["sync"]);
    let back = laptop.ok(&["sync"]);
    assert!(back.contains("received 1"), "{back}");
    let status = laptop.ok(&["run", "status", run]);
    assert!(
        status.contains("PASSED") && status.contains("freeze"),
        "{status}"
    );
    assert!(laptop.ok(&["sync"]).contains("up to date"));
}

#[test]
fn sync_without_a_folder_explains_what_to_do() {
    let env = Env::new();
    env.nero(&["sync"])
        .env_remove("NERO_MAILBOX")
        .assert()
        .failure()
        .stderr(predicate::str::contains("no mailbox folder chosen yet"));
}

#[test]
fn report_writes_the_timeline_of_a_run() {
    let env = Env::new();
    let run = env.ok(&["run", "start", "migration.yaml", "--quiet"]);
    let run = run.trim();
    env.ok(&["step", "start", run, "freeze"]);
    env.ok(&["step", "fail", run, "freeze", "--note", "nobody answered"]);
    let md = env.ok(&["run", "report", run]);
    assert!(
        md.starts_with("# Timeline: Synthetic database migration (demo), revision 1"),
        "{md}"
    );
    assert!(md.contains("FAILED `freeze` (nobody answered)"), "{md}");
    assert!(
        md.contains("- 1 failed attempt: 1 `freeze` (nobody answered)."),
        "{md}"
    );
    env.ok(&["run", "report", run, "-o", "timeline.md"]);
    let saved = std::fs::read_to_string(env.path().join("timeline.md")).unwrap();
    assert_eq!(saved, md);
}

#[test]
fn revoke_withdraws_a_device_given_by_its_short_id() {
    let env = Env::new();
    let run = env.ok(&["run", "start", "migration.yaml", "--quiet"]);
    let run = run.trim();
    let laptop = "ab12cd34".repeat(8);
    env.ok(&["run", "invite", run, &laptop]);
    let out = env.ok(&[
        "run",
        "revoke",
        run,
        "ab12cd34",
        "--reason",
        "laptop stolen",
    ]);
    assert!(
        out.contains("device ab12cd34 can no longer record"),
        "{out}"
    );
    let md = env.ok(&["run", "report", run]);
    assert!(md.contains("revoked ab12cd34 (laptop stolen)"), "{md}");
}

#[test]
fn key_where_says_the_test_key_is_a_file_and_warns() {
    let env = Env::new();
    let out = env
        .nero(&["key", "where"])
        .assert()
        .success()
        .get_output()
        .clone();
    let stdout = String::from_utf8(out.stdout).unwrap();
    let stderr = String::from_utf8(out.stderr).unwrap();
    assert!(stdout.starts_with("file "), "{stdout}");
    assert!(stderr.contains("nero key migrate"), "{stderr}");
}

#[test]
fn sync_refuses_plain_files_until_allowed_for_the_run() {
    let laptop = Env::new();
    let desktop = Env::new();
    let shared = tempfile::tempdir().unwrap();
    let mailbox = shared.path().join("box");
    let run = laptop.ok(&["run", "start", "migration.yaml", "--quiet"]);
    let desk_id = desktop.ok(&["whoami"]);
    laptop.ok(&["run", "invite", run.trim(), desk_id.trim()]);
    let refused = laptop
        .nero(&["sync", mailbox.to_str().unwrap()])
        .assert()
        .failure()
        .get_output()
        .clone();
    let out = String::from_utf8(refused.stdout).unwrap();
    assert!(
        out.contains("NOT SYNCED") && out.contains("unencrypted"),
        "{out}"
    );
    let sent = laptop.ok(&["sync", "--allow-plain", run.trim()]);
    assert!(sent.contains("NOT ENCRYPTED"), "{sent}");
}

#[test]
fn markdown_runbooks_validate_start_and_convert_both_ways() {
    let env = Env::new();
    std::fs::write(
        env.path().join("migration.md"),
        include_str!("../../../fixtures/synthetic/db-migration.md"),
    )
    .unwrap();
    env.ok(&["validate", "migration.md"]);
    let run = env.ok(&["run", "start", "migration.md", "--quiet"]);
    let status = env.ok(&["run", "status", run.trim()]);
    assert!(status.contains("Take full backup"), "{status}");

    env.ok(&["convert", "migration.yaml", "-o", "converted.md"]);
    env.ok(&["validate", "converted.md"]);
    env.ok(&["convert", "converted.md", "-o", "back.yaml"]);
    env.ok(&["validate", "back.yaml"]);

    std::fs::write(env.path().join("broken.md"), "## no front matter {#a}\n").unwrap();
    let err = env
        .nero(&["validate", "broken.md"])
        .assert()
        .failure()
        .get_output()
        .clone();
    let stderr = String::from_utf8(err.stderr).unwrap();
    assert!(stderr.contains("front matter"), "{stderr}");
}

#[test]
fn the_library_takes_a_runbook_from_draft_to_runs_to_retired() {
    let env = Env::new();
    let added = env.ok(&["library", "add", "migration.yaml"]);
    assert!(added.contains("stage: draft"), "{added}");
    let id = added.split_whitespace().next().unwrap().to_owned();

    let refused = env
        .nero(&["library", "start", &id])
        .assert()
        .failure()
        .get_output()
        .clone();
    assert!(
        String::from_utf8(refused.stderr)
            .unwrap()
            .contains("no published revision")
    );

    let published = env.ok(&["library", "publish", &id]);
    assert!(
        published.contains("published without review"),
        "{published}"
    );
    let run = env.ok(&["library", "start", &id]);
    env.ok(&["run", "status", run.trim()]);

    assert!(env.ok(&["library", "edit", &id]).contains("being changed"));
    assert!(env.ok(&["library", "list"]).contains("rev 1"));
    let retired = env.ok(&["library", "retire", &id, "replaced"]);
    assert!(retired.contains("stage: retired"), "{retired}");

    let new = env.ok(&[
        "library",
        "new",
        "drafts/restart.md",
        "Restart the demo service",
    ]);
    assert!(new.contains("Restart the demo service"), "{new}");
    env.ok(&["validate", "drafts/restart.md"]);
}

#[test]
fn a_plain_text_runbook_is_imported_as_markdown() {
    let env = Env::new();
    std::fs::write(
        env.path().join("procedure.txt"),
        include_str!("../../../fixtures/synthetic/plain-migration.txt"),
    )
    .unwrap();
    let out = env.ok(&["import", "procedure.txt", "-o", "procedure.md"]);
    assert!(out.contains("5 parts, 9 steps"), "{out}");
    env.ok(&["validate", "procedure.md"]);
    let refused = env
        .nero(&["import", "procedure.txt", "-o", "procedure.md"])
        .assert()
        .failure()
        .get_output()
        .clone();
    assert!(
        String::from_utf8(refused.stderr)
            .unwrap()
            .contains("already exists"),
        "an import never overwrites a file"
    );
}

#[test]
fn a_deviation_is_recorded_and_a_run_closes_only_when_finished() {
    let env = Env::new();
    std::fs::write(
        env.path().join("small.yaml"),
        "id: 0193a5f0-0000-7000-8000-0000000000c7\ntitle: s\nrevision: 1\nsteps:\n  - {id: copy, title: Copy, kind: manual}\n  - {id: check, title: Check, kind: manual, final: true}\n",
    )
    .unwrap();
    let run = env
        .ok(&["run", "start", "small.yaml", "--quiet"])
        .trim()
        .to_owned();
    env.ok(&["step", "start", &run, "copy"]);
    env.ok(&[
        "deviate",
        &run,
        "copy",
        "--instead",
        "used rsync",
        "--why",
        "no scp",
    ]);
    env.ok(&["step", "pass", &run, "copy"]);
    env.nero(&["close", &run])
        .assert()
        .failure()
        .stderr(predicate::str::contains("check"));
    env.ok(&["step", "start", &run, "check"]);
    env.ok(&["step", "pass", &run, "check"]);
    env.ok(&["close", &run, "--note", "done"]);
    let report = env.ok(&["run", "report", &run]);
    assert!(
        report.contains("## Deviations") && report.contains("used rsync"),
        "{report}"
    );
    assert!(report.contains("Closed by"), "{report}");
}

#[test]
fn lessons_of_a_run_go_into_a_draft_of_its_runbook() {
    let env = Env::new();
    let added = env.ok(&["library", "add", "migration.yaml"]);
    let id = added.split_whitespace().next().unwrap().to_owned();
    env.ok(&["library", "publish", &id]);
    let run = env.ok(&["library", "start", &id]).trim().to_owned();
    env.ok(&[
        "deviate",
        &run,
        "backup",
        "--instead",
        "used pg_basebackup",
        "--why",
        "faster",
    ]);
    let out = env.ok(&["run", "lessons", &run]);
    assert!(out.contains("1 lesson"), "{out}");
    let yaml = std::fs::read_to_string(env.path().join("migration.yaml")).unwrap();
    assert!(
        yaml.contains("pg_basebackup") && yaml.contains(&run),
        "{yaml}"
    );
}

#[test]
fn output_is_attached_from_standard_input_and_shows_in_the_record() {
    let env = Env::new();
    std::fs::write(
        env.path().join("out.yaml"),
        "id: 0193a5f0-0000-7000-8000-0000000000ca\ntitle: s\nrevision: 1\nsteps:\n  - {id: dump, title: Dump, kind: shell, command: echo hi}\n",
    )
    .unwrap();
    let run = env
        .ok(&["run", "start", "out.yaml", "--quiet"])
        .trim()
        .to_owned();
    env.ok(&["step", "start", &run, "dump"]);
    env.nero(&["attach", &run, "dump", "-"])
        .write_stdin("schema dumped: 3 tables\n")
        .assert()
        .success();
    let record = env.ok(&["run", "record", &run]);
    assert!(
        record.contains("## Output attached") && record.contains("schema dumped: 3 tables"),
        "{record}"
    );
}

#[test]
fn an_attached_file_is_verified_and_a_changed_one_fails_verify() {
    let env = Env::new();
    std::fs::write(
        env.path().join("f.yaml"),
        "id: 0193a5f0-0000-7000-8000-0000000000cb\ntitle: s\nrevision: 1\nsteps:\n  - {id: dump, title: Dump, kind: shell, command: echo hi}\n",
    )
    .unwrap();
    std::fs::write(env.path().join("out.txt"), "3 tables\n").unwrap();
    let run = env
        .ok(&["run", "start", "f.yaml", "--quiet"])
        .trim()
        .to_owned();
    env.ok(&["step", "start", &run, "dump"]);
    let said = env.ok(&["attach-file", &run, "dump", "out.txt"]);
    let hash = said.trim().rsplit(' ').next().unwrap().to_owned();
    let verified = env.ok(&["run", "verify", &run]);
    assert!(
        verified.contains("file out.txt on `dump`: intact"),
        "{verified}"
    );
    assert!(env.ok(&["run", "record", &run]).contains(&hash));

    std::fs::write(env.path().join(".nero/blobs").join(&hash), "4 tables\n").unwrap();
    env.nero(&["run", "verify", &run])
        .assert()
        .failure()
        .stdout(predicate::str::contains("CHANGED"));
}

#[test]
fn a_witnessed_checkpoint_travels_in_the_pack_and_catches_a_cut_short_copy() {
    let env = Env::new();
    std::fs::write(
        env.path().join("c.yaml"),
        "id: 0193a5f0-0000-7000-8000-0000000000cd\ntitle: s\nrevision: 1\nsteps:\n  - {id: a, title: A, kind: manual}\n",
    )
    .unwrap();
    let run = env
        .ok(&["run", "start", "c.yaml", "--quiet"])
        .trim()
        .to_owned();
    env.ok(&["step", "start", &run, "a"]);
    env.ok(&["step", "pass", &run, "a"]);
    env.ok(&["checkpoint", "sign", &run, "-o", "cp.note"]);
    let note = std::fs::read_to_string(env.path().join("cp.note")).unwrap();
    assert!(note.contains("\n\n\u{2014} nerorun.dev/device/"), "{note}");

    // A second device, holding the same history, witnesses it.
    env.as_approver(&["init"]).assert().success();
    env.as_approver(&["checkpoint", "witness", "cp.note", "-o", "cp.note"])
        .assert()
        .success();
    env.ok(&["checkpoint", "keep", "cp.note"]);
    let verified = env.ok(&["run", "verify", &run]);
    assert!(
        verified.contains("checkpoint of 3 events, cosigned by"),
        "{verified}"
    );

    env.ok(&["run", "export", &run, "-o", "pack.json"]);
    let ok = env.ok(&["pack", "verify", "pack.json"]);
    assert!(ok.contains("Witnessed: the whole history"), "{ok}");

    // The same pack with its last event removed: the checkpoint catches it.
    let mut pack: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(env.path().join("pack.json")).unwrap())
            .unwrap();
    pack["events"].as_array_mut().unwrap().pop();
    std::fs::write(env.path().join("short.json"), pack.to_string()).unwrap();
    env.nero(&["pack", "verify", "short.json"])
        .assert()
        .failure()
        .stderr(predicate::str::contains("cut short"));
}

#[test]
fn a_new_runbook_starts_from_a_listed_template() {
    let env = Env::new();
    let list = env.ok(&["library", "templates"]);
    assert!(list.contains("POSTGRESQL DBA"), "{list}");
    assert!(list.contains(" Upgrades and migrations"), "{list}");
    assert!(list.contains("postgres-major-upgrade"), "{list}");

    let added = env.ok(&[
        "library",
        "new",
        "upgrade.md",
        "Upgrade the demo database",
        "--template",
        "postgres-major-upgrade",
    ]);
    assert!(added.contains("stage: draft"), "{added}");
    let text = std::fs::read_to_string(env.path().join("upgrade.md")).unwrap();
    assert!(
        text.contains("title: \"Upgrade the demo database\""),
        "{text}"
    );
    assert!(text.contains("pg_upgradecluster"), "{text}");

    env.nero(&["library", "new", "x.md", "X", "--template", "nope"])
        .assert()
        .failure()
        .stderr(predicate::str::contains("no runbook template named"));
}
