use super::*;
use crate::cli::logic::style;
use crate::contracts::{Capability, FakeReadOnlyHost};
use std::path::Path;

fn catalog() -> Vec<Harness> {
    crate::catalog::load(Path::new(crate::context::EMBEDDED_CATALOG)).expect("embedded catalog")
}

fn run(act: &Action, hs: &[Harness], host: &dyn ReadOnlyHost) -> String {
    try_dispatch(act, hs, Path::new("/nonexistent"), host)
        .expect("handled")
        .expect("ok")
        .1
}

fn jules_row(out: &str) -> &str {
    out.lines()
        .find(|l| l.starts_with("jules "))
        .expect("jules row")
}

#[test]
fn graveyard_and_show_transition_deterministically_with_fake_host() {
    let hs = catalog();
    let mid = FakeReadOnlyHost::on("2026-07-01").with_binary("jules");
    let end = FakeReadOnlyHost::on("2027-01-01");
    let show = Action::Show(Some("jules".into()));
    let prev = style::set(true, true);
    let out_mid = run(&Action::Graveyard, &hs, &mid);
    let rm = jules_row(&out_mid);
    assert!(out_mid.contains("gemini state=retired"));
    assert!(rm.contains("state=scheduled") && rm.contains("still on PATH"));
    let out_end = run(&Action::Graveyard, &hs, &end);
    let re = jules_row(&out_end);
    assert!(re.contains("state=retired") && re.contains("binary=not installed"));
    assert!(run(&show, &hs, &mid).contains("retirement: retires "));
    assert!(run(&show, &hs, &end).contains("retirement: retired "));
    style::set(false, true);
    let (sm, se) = (
        run(&Action::Graveyard, &hs, &mid),
        run(&Action::Graveyard, &hs, &end),
    );
    assert!(sm.contains("1 retiring") && sm.contains("still on PATH"));
    assert!(se.contains("2 retired") && !se.contains("still on PATH"));
    assert!(run(&show, &hs, &mid).contains("retires "));
    assert!(run(&show, &hs, &end).contains("retired "));
    style::restore(prev);
}

#[test]
fn list_current_show_and_plan_use_injected_host_only() {
    let hs = catalog();
    let prev = style::set(true, true);
    let h = FakeReadOnlyHost::on("2026-07-01")
        .with_binary("codex")
        .with_active("codex");
    assert!(run(&Action::List, &hs, &h).contains("codex support="));
    assert_eq!(run(&Action::Current, &hs, &h), "active harness = codex\n");
    assert!(run(&Action::Show(None), &hs, &h).contains("OpenAI Codex (codex)"));
    let plan = Action::Plan {
        harness: None,
        capability: Capability::Headless,
    };
    let codex = hs.iter().find(|x| x.name == "codex").unwrap();
    let cap = codex
        .capabilities
        .iter()
        .find(|c| c.capability == Capability::Headless)
        .unwrap();
    let fresh = FakeReadOnlyHost::on(&cap.verified_at[..10]).with_active("codex");
    let stale = FakeReadOnlyHost::on("2030-01-01").with_active("codex");
    let out = run(&plan, &hs, &fresh);
    assert!(out.contains("codex:headless") && out.contains("(fresh)"));
    assert!(run(&plan, &hs, &stale).contains("(stale)"));
    style::restore(prev);
}

#[test]
fn empty_host_reports_no_active_and_skips_mutating_actions() {
    let hs = catalog();
    let prev = style::set(true, true);
    let host = FakeReadOnlyHost::on("2026-07-01");
    let home = Path::new("/nonexistent");
    assert_eq!(run(&Action::Current, &hs, &host), "active harness = none\n");
    let err = try_dispatch(&Action::Show(None), &hs, home, &host);
    assert_eq!(err.unwrap().unwrap_err().code, "active_harness_missing");
    let skipped = [
        Action::Use("codex".into()),
        Action::Run(vec![]),
        Action::Install(None),
        Action::Uninstall(None),
        Action::Update(None),
    ];
    assert!(skipped
        .iter()
        .all(|a| try_dispatch(a, &hs, home, &host).is_none()));
    style::restore(prev);
}
