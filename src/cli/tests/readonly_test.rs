use super::*;
use crate::cli::logic::style;
use crate::contracts::{Capability, FakeReadOnlyHost};
use std::path::Path;

fn catalog() -> Vec<Harness> {
    crate::catalog::load(Path::new(crate::context::EMBEDDED_CATALOG)).expect("embedded catalog")
}

#[test]
fn graveyard_transitions_deterministically_with_fake_clock_and_path() {
    let harnesses = catalog();
    let prev = style::set(true, true);
    let mid_2026 = FakeReadOnlyHost::on("2026-07-01").with_binary("jules");
    let (_, out_mid) = try_dispatch(
        &Action::Graveyard,
        &harnesses,
        Path::new("/none"),
        &mid_2026,
    )
    .expect("handled")
    .expect("ok");
    assert!(out_mid.contains("gemini state=retired"), "{out_mid}");
    assert!(out_mid.contains("jules state=scheduled"), "{out_mid}");
    assert!(out_mid.contains("still on PATH"), "{out_mid}");

    let early_2027 = FakeReadOnlyHost::on("2027-01-01");
    let (_, out_2027) = try_dispatch(
        &Action::Graveyard,
        &harnesses,
        Path::new("/none"),
        &early_2027,
    )
    .expect("handled")
    .expect("ok");
    assert!(out_2027.contains("jules state=retired"), "{out_2027}");
    assert!(out_2027.contains("binary=not installed"), "{out_2027}");
    style::restore(prev);
}

#[test]
fn list_current_show_and_plan_use_injected_host_only() {
    let harnesses = catalog();
    let prev = style::set(true, true);
    let host = FakeReadOnlyHost::on("2026-07-01")
        .with_binary("codex")
        .with_active("codex");
    let home = Path::new("/nonexistent");

    let (_, list) = try_dispatch(&Action::List, &harnesses, home, &host)
        .expect("handled")
        .expect("ok");
    assert!(list.contains("codex support="), "{list}");

    let (_, cur) = try_dispatch(&Action::Current, &harnesses, home, &host)
        .expect("handled")
        .expect("ok");
    assert_eq!(cur, "active harness = codex\n");

    let (_, show) = try_dispatch(&Action::Show(None), &harnesses, home, &host)
        .expect("handled")
        .expect("ok");
    assert!(show.contains("OpenAI Codex (codex)"), "{show}");

    let plan_act = Action::Plan {
        harness: None,
        capability: Capability::Headless,
    };
    let (_, plan) = try_dispatch(&plan_act, &harnesses, home, &host)
        .expect("handled")
        .expect("ok");
    assert!(plan.contains("codex:headless"), "{plan}");
    style::restore(prev);
}

#[test]
fn empty_host_reports_no_active_and_skips_mutating_actions() {
    let harnesses = catalog();
    let prev = style::set(true, true);
    let host = FakeReadOnlyHost::on("2026-07-01");
    let home = Path::new("/nonexistent");

    let (_, cur) = try_dispatch(&Action::Current, &harnesses, home, &host)
        .expect("handled")
        .expect("ok");
    assert_eq!(cur, "active harness = none\n");

    let err = try_dispatch(&Action::Show(None), &harnesses, home, &host)
        .expect("handled")
        .unwrap_err();
    assert_eq!(err.code, "active_harness_missing");

    assert!(try_dispatch(&Action::Use("codex".into()), &harnesses, home, &host).is_none());
    assert!(try_dispatch(&Action::Run(vec![]), &harnesses, home, &host).is_none());
    assert!(try_dispatch(&Action::Install(None), &harnesses, home, &host).is_none());
    assert!(try_dispatch(&Action::Uninstall(None), &harnesses, home, &host).is_none());
    assert!(try_dispatch(&Action::Update(None), &harnesses, home, &host).is_none());
    style::restore(prev);
}
