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
    let root = std::env::temp_dir();
    let harnesses = [harness("alpha"), harness("beta")];
    let body = render(&harnesses, &root, &root);
    assert!(body.contains("ACTIVE"), "{body}");
    assert!(body.contains("0 of 2 ready"), "{body}");
    assert!(body.contains("one install away"), "{body}");
    assert!(body.contains("alpha") && body.contains("beta"), "{body}");
    assert!(
        !body.contains("ready now"),
        "zero ready skips group: {body}"
    );
    crate::cli::style::restore(previous);
}
