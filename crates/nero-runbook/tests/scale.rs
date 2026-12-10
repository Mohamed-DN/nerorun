//! Scale probe: 500 steps (50 groups of 9), 900 events, live execution and replay timings.
//! Not a pass/fail test. Run it with:
//! `cargo test --release -p nero-runbook --test scale -- --ignored --nocapture`
mod common;
use common::*;
use nero_log::DeviceKey;
use nero_runbook::Run;
use std::time::Instant;

#[test]
#[ignore = "timing probe, run on demand"]
fn probe_500_steps() {
    // 50 groups x 9 leaves + 50 group nodes = 500 steps; each group depends on the previous one.
    let mut y = String::new();
    for g in 0..50 {
        let dep = if g == 0 {
            String::new()
        } else {
            format!("\n    depends_on: [g{}]", g - 1)
        };
        y.push_str(&format!(
            "  - id: g{g}\n    title: g\n    kind: group{dep}\n    steps:\n"
        ));
        for l in 0..9 {
            y.push_str(&format!(
                "      - {{id: s{g}x{l}, title: s, kind: manual}}\n"
            ));
        }
    }
    let me = DeviceKey::generate();
    let t0 = Instant::now();
    let mut run = Run::create(&me, runbook(&y), at(0));
    let mut t = 1;
    for g in 0..50 {
        let ids: Vec<String> = (0..9).map(|l| format!("s{g}x{l}")).collect();
        let refs: Vec<&str> = ids.iter().map(String::as_str).collect();
        complete(&mut run, &me, &refs, &mut t);
    }
    let live = t0.elapsed();
    let t1 = Instant::now();
    let reopened = Run::open(run.events().to_vec()).unwrap();
    let replay = t1.elapsed();
    let t2 = Instant::now();
    for _ in 0..10 {
        let _ = reopened.state().outline();
    }
    eprintln!(
        "events={} live={live:?} replay={replay:?} outline x10={:?}",
        run.events().len(),
        t2.elapsed()
    );
}
