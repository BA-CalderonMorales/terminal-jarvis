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
    let show_act = Action::Show(Some("jules".into()));

    let prev = style::set(true, true);
    let out_mid = run(&Action::Graveyard, &hs, &mid);
    let row_mid = jules_row(&out_mid);
    assert!(out_mid.contains("gemini state=retired"), "{out_mid}");
    assert!(row_mid.contains("state=scheduled"), "{row_mid}");
    assert!(row_mid.contains("still on PATH"), "{row_mid}");
    let out_end = run(&Action::Graveyard, &hs, &end);
    let row_end = jules_row(&out_end);
    assert!(row_end.contains("state=retired"), "{row_end}");
    assert!(row_end.contains("binary=not installed"), "{row_end}");
    assert!(run(&show_act, &hs, &mid).contains("retirement: retires "));
    assert!(run(&show_act, &hs, &end).contains("retirement: retired "));

    style::set(false, true);
    let st_mid = run(&Action::Graveyard, &hs, &mid);
    let st_end = run(&Action::Graveyard, &hs, &end);
    assert!(st_mid.contains("1 retiring"), "{st_mid}");
    assert!(st_mid.contains("still on PATH"), "{st_mid}");
    assert!(st_end.contains("2 retired"), "{st_end}");
    assert!(!st_end.contains("still on PATH"), "{st_end}");
    assert!(run(&show_act, &hs, &mid).contains("retires "));
    assert!(run(&show_act, &hs, &end).contains("retired "));
    style::restore(prev);
}

#[test]
fn list_current_show_and_plan_use_injected_host_only() {
    let hs = catalog();
    let prev = style::set(true, true);
    let host = FakeReadOnlyHost::on("2026-07-01")
        .with_binary("codex")
        .with_active("codex");
    assert!(run(&Action::List, &hs, &host).contains("codex support="));
    assert_eq!(
        run(&Action::Current, &hs, &host),
        "active harness = codex\n"
    );
    assert!(run(&Action::Show(None), &hs, &host).contains("OpenAI Codex (codex)"));
    let plan = Action::Plan {
        harness: None,
        capability: Capability::Headless,
    };
    assert!(run(&plan, &hs, &host).contains("codex:headless"));
    style::restore(prev);
}

#[test]
fn empty_host_reports_no_active_and_skips_mutating_actions() {
    let hs = catalog();
    let prev = style::set(true, true);
    let host = FakeReadOnlyHost::on("2026-07-01");
    let home = Path::new("/nonexistent");
    assert_eq!(run(&Action::Current, &hs, &host), "active harness = none\n");
    let err = try_dispatch(&Action::Show(None), &hs, home, &host)
        .expect("handled")
        .unwrap_err();
    assert_eq!(err.code, "active_harness_missing");
    for act in [
        Action::Use("codex".into()),
        Action::Run(vec![]),
        Action::Install(None),
        Action::Uninstall(None),
        Action::Update(None),
    ] {
        assert!(try_dispatch(&act, &hs, home, &host).is_none());
    }
    style::restore(prev);
}
