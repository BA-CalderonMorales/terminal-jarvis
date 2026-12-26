//! Grouped help contract: keys first, commands under groups, wording shared
//! with `help_table`, and graceful degradation at narrow widths.

use super::super::help_table::ROWS;
use super::groups::GROUPS;
use crate::tui::screen::visible_width;
use crate::tui::shell::help::text;

#[test]
fn grouped_help_puts_the_keys_first_and_groups_the_commands() {
    let _env = super::tests::env_guard();
    let body = text(120);
    let keys = body.find("Keys").expect("keys section");
    let agents = body.find("Your agents").expect("agents group");
    let preview = body.find("Preview and change").expect("preview group");
    assert!(keys < agents && agents < preview, "order: {body}");
    assert!(body.contains("open the command palette"));
    assert!(body.contains("installs and runs pass the Trivy gate"));
}

#[test]
fn every_command_row_is_grouped_once_and_wears_the_table_wording() {
    let grouped: Vec<&str> = GROUPS
        .iter()
        .flat_map(|(_, cmds)| cmds.iter().copied())
        .collect();
    for (command, _) in ROWS {
        assert_eq!(
            grouped.iter().filter(|name| *name == command).count(),
            1,
            "`{command}` must appear in exactly one group"
        );
    }
    for command in &grouped {
        assert!(
            ROWS.iter().any(|(name, _)| name == command),
            "group names `{command}`, which the table lacks"
        );
    }
    let _env = super::tests::env_guard();
    let body = text(120);
    for (command, purpose) in ROWS {
        assert!(body.contains(command), "missing `{command}`");
        assert!(body.contains(purpose), "`{command}` lost its wording");
    }
}

#[test]
fn narrow_grouped_help_drops_the_purpose_column_and_fits() {
    let _env = super::tests::env_guard();
    let body = text(40);
    assert!(body.contains("list [filter]"), "{body}");
    assert!(
        !body.contains("numbered fleet picker"),
        "purpose wrapped: {body}"
    );
    for line in body.lines() {
        assert!(visible_width(line) <= 40, "{line}");
    }
}

#[test]
fn eighty_column_grouped_help_keeps_command_purposes() {
    let _env = super::tests::env_guard();
    let body = text(78);
    assert!(body.contains("numbered fleet picker"), "{body}");
    assert!(body.lines().all(|line| visible_width(line) <= 78));
}
