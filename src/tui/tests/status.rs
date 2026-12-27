use super::*;
use crate::contracts::Harness;

fn harness(name: &str) -> Harness {
    Harness {
        name: name.into(),
        display: name.into(),
        description: "probe".into(),
        binary: name.into(),
        env_mode: crate::contracts::EnvMode::None,
        env: vec![],
        capabilities: vec![],
        sunset: None,
    }
}

#[test]
fn render_groups_the_fleet_into_ready_and_pending() {
    let previous = crate::cli::style::set(true, true);
    let root = std::env::temp_dir().join(format!("tj-status-test-{}", std::process::id()));
    let _ = std::fs::create_dir_all(&root);
    let harnesses = [harness("alpha"), harness("beta")];
    let body = render(&harnesses, &root, &root);
    let _ = std::fs::remove_dir_all(&root);
    assert!(body.contains("active"), "{body}");
    assert!(body.contains("0 of 2 ready"), "{body}");
    let (_, pending) = body
        .split_once("Available to Install")
        .expect("pending section missing");
    assert!(
        pending.contains("alpha") && pending.contains("beta"),
        "pending group missing harnesses: {pending}"
    );
    assert!(
        !body.contains("Ready Now"),
        "zero ready skips group: {body}"
    );
    crate::cli::style::restore(previous);
}
