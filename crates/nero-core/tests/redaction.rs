//! Secrets are kept out of signatures as far as they can be recognised: text typed during a run is cleaned before it is signed, and a
//! runbook that holds a secret is refused. Every secret here is synthetic and assembled at run
//! time, so no secret-shaped string sits in the repository.

use nero_core::redact::{redact, scan_runbook};

fn join(parts: &[&str]) -> String {
    parts.concat()
}

fn cases() -> Vec<(&'static str, String)> {
    let x40 = "x".repeat(40);
    vec![
        ("AWS access key", join(&["AK", "IA", "ZZZZZZZZZZZZZZZZ"])),
        ("GitHub token", join(&["gh", "p_", &"A".repeat(36)])),
        ("GitHub token", join(&["github", "_pat_", &"B".repeat(82)])),
        (
            "Slack token",
            join(&["xo", "xb-", "000000000000-ZZZZZZZZZZZZ"]),
        ),
        ("Google API key", join(&["AI", "za", &"C".repeat(35)])),
        ("Stripe key", join(&["sk", "_live_", &"D".repeat(24)])),
        ("API key", join(&["sk-", "ant-", &"E".repeat(40)])),
        (
            "JWT",
            join(&[
                "ey",
                "JhbGciOiJub25lIn0",
                ".",
                "ey",
                "JzdWIiOiJkZW1vIn0",
                ".",
                "c2lnbmF0dXJl",
            ]),
        ),
        (
            "private key",
            join(&[
                "-----BEGIN ",
                "OPENSSH PRIVATE KEY",
                "-----\nAAAAAAAA\nBBBBBBBB\n-----END ",
                "OPENSSH PRIVATE KEY",
                "-----",
            ]),
        ),
        (
            "age secret key",
            join(&["AGE-SECRET", "-KEY-1", &"Q".repeat(58)]),
        ),
        (
            "age secret key",
            join(&["AGE-SECRET", "-KEY-PQ-1", &"Q".repeat(60)]),
        ),
        ("password", join(&["password", "=", "hunter-demo-2"])),
        ("password", join(&["Pass", "word=", "demo-pass-7"])),
        ("password", join(&["aws_secret", "_access_key: ", &x40])),
    ]
}

#[test]
fn every_kind_of_secret_is_removed_and_named() {
    for (kind, secret) in cases() {
        let text = format!("restarted the job with {secret} and it worked");
        let out = redact(&text);
        assert_eq!(out.removed, vec![kind], "{secret}");
        let secret_value = secret.rsplit(['=', ':']).next().unwrap().trim();
        assert!(
            !out.text.contains(secret_value),
            "{kind} still visible: {}",
            out.text
        );
        assert!(
            out.text.contains(&format!("[secret removed: {kind}]")),
            "{}",
            out.text
        );
        assert!(out.text.starts_with("restarted the job with"));
    }
}

#[test]
fn a_password_inside_a_url_is_removed_but_the_rest_stays_readable() {
    let url = join(&[
        "postgres://demo_user:",
        "s3cr3t-demo",
        "@db.example.invalid:5432/demo",
    ]);
    let out = redact(&format!("connected with {url}"));
    assert_eq!(
        out.text,
        "connected with postgres://demo_user:[secret removed: password in URL]@db.example.invalid:5432/demo"
    );
    assert_eq!(out.removed, vec!["password in URL"]);
}

#[test]
fn ordinary_operator_text_is_left_alone() {
    for text in [
        "backup.dump exists and its checksum is 9f86d081884c7d659a2feaa0c55ad015",
        "row count 1,204,331 matches; see https://wiki.example.invalid/runbooks/migration",
        "the password policy was checked, nothing to change",
        "token bucket refilled at 12:04",
        "SELECT count(*) FROM demo_orders WHERE archived = false;",
        "",
    ] {
        let out = redact(text);
        assert!(out.removed.is_empty(), "{text}: {:?}", out.removed);
        assert_eq!(out.text, text);
    }
}

#[test]
fn several_secrets_are_all_removed() {
    let text = format!(
        "{} then {}",
        join(&["gh", "p_", &"A".repeat(36)]),
        join(&["token", "=", "abc123demo"])
    );
    let out = redact(&text);
    assert_eq!(out.removed, vec!["GitHub token", "password"]);
}

#[test]
fn a_runbook_with_a_secret_is_named_by_step() {
    let yaml = format!(
        "id: 0193a5f0-0000-7000-8000-0000000000aa\ntitle: t\nrevision: 1\nsteps:\n  - {{id: login, title: Log in, kind: shell, command: \"psql postgres://demo:{}@db.example.invalid/demo\"}}\n  - {{id: fine, title: Fine, kind: manual}}\n",
        "pw-demo-9"
    );
    let rb = nero_core::Runbook::from_yaml(&yaml).unwrap();
    let found = scan_runbook(&rb);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].step.as_ref().map(|s| s.as_str()), Some("login"));
    assert_eq!(found[0].kind, "password in URL");
    let clean = nero_core::Runbook::from_yaml(include_str!(
        "../../../fixtures/synthetic/db-migration.yaml"
    ))
    .unwrap();
    assert!(scan_runbook(&clean).is_empty());
}

#[test]
fn a_connection_string_keeps_its_other_settings() {
    let text = join(&[
        "Server=db.example.invalid;Database=demo;User Id=demo;",
        "Password=",
        "demo-pass-7",
        ";Encrypt=true",
    ]);
    let out = redact(&text);
    assert_eq!(
        out.text,
        "Server=db.example.invalid;Database=demo;User Id=demo;Password=[secret removed: password];Encrypt=true"
    );
}

#[test]
fn every_signed_text_of_a_runbook_is_scanned() {
    let token = join(&["gh", "p_", &"A".repeat(36)]);
    let yaml = format!(
        "id: 0193a5f0-0000-7000-8000-0000000000ab\ntitle: t\nrevision: 1\nvariables:\n  - {{id: TOKEN, label: Token, default: \"{token}\", hint: \"for example {token}\"}}\nopen_points:\n  - \"ask for {token}\"\nsteps:\n  - id: doc\n    title: Read me\n    kind: manual\n    instructions: \"Use {token} to log in\"\n"
    );
    let rb = nero_core::Runbook::from_yaml(&yaml).unwrap();
    let mut parts: Vec<(Option<String>, &str)> = scan_runbook(&rb)
        .into_iter()
        .map(|f| (f.step.map(|s| s.to_string()), f.part))
        .collect();
    parts.sort();
    assert_eq!(
        parts,
        [
            (None, "open point"),
            (None, "variable default"),
            (None, "variable hint"),
            (Some("doc".to_owned()), "instructions"),
        ]
    );
}
