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
    // …a second identity can.
    env.as_approver(&["init"]).assert().success();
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
