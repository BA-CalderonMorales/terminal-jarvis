use super::{style, table};
use crate::diagnostics::{Report, Severity};

pub fn diagnostics(report: &Report) -> String {
    if style::plain() {
        return report.plain();
    }
    let rows = report
        .records
        .iter()
        .map(|r| {
            vec![
                r.key.clone(),
                r.code.as_str().to_string(),
                r.severity.as_str().to_string(),
                r.value.clone(),
                r.action.clone().unwrap_or_default(),
            ]
        })
        .collect::<Vec<_>>();
    table::render(
        "Terminal Jarvis Diagnostics",
        &["CHECK", "STATE", "SEVERITY", "VALUE", "NEXT ACTION"],
        &rows,
    )
}

pub fn diagnostics_summary(report: &Report) -> String {
    if style::plain() {
        return report.plain();
    }
    let find = |k: &str| {
        report
            .records
            .iter()
            .find(|r| r.key == k)
            .map(|r| r.value.as_str())
            .unwrap_or("-")
    };
    let issues: Vec<Vec<String>> = report
        .records
        .iter()
        .filter(|r| r.severity != Severity::Info)
        .map(|r| {
            let sev = match r.severity {
                Severity::Error => style::warning("error"),
                Severity::Warning => style::warning("warning"),
                Severity::Info => "info".into(),
            };
            vec![
                r.key.clone(),
                sev,
                r.value.clone(),
                r.action.clone().unwrap_or_default(),
            ]
        })
        .collect();
    let total_harnesses = report
        .records
        .iter()
        .filter(|r| r.key.starts_with("harness.") && r.key.ends_with(".readiness"))
        .count();
    let summary = vec![
        vec!["version".into(), find("tj.version").into()],
        vec!["active".into(), find("harness.active").into()],
        vec![
            "fleet".into(),
            format!("{} of {total_harnesses} ready", report.ready_harnesses),
        ],
        vec!["home".into(), find("state.home").into()],
        vec![
            "health".into(),
            if issues.is_empty() {
                style::success("ok (0 warnings)")
            } else {
                style::warning(&format!("{} issue(s) need attention", issues.len()))
            },
        ],
    ];
    let mut out = table::render("Terminal Jarvis Diagnostics", &["ITEM", "STATUS"], &summary);
    if !issues.is_empty() {
        out.push('\n');
        out.push_str(&table::render(
            "Attention",
            &["CHECK", "SEVERITY", "VALUE", "NEXT ACTION"],
            &issues,
        ));
    }
    out.push_str(&format!(
        "\n{}\n",
        style::dim(&format!(
            "Showing summary ({} total records). Run `terminal-jarvis check --verbose` for all checks.",
            report.records.len()
        ))
    ));
    out
}
