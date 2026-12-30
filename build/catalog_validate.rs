use super::parse::Fields;
use std::path::Path;

const HARNESS_KEYS: [&str; 6] = [
    "name",
    "display",
    "description",
    "binary",
    "env_mode",
    "env",
];
const SUNSET_KEYS: [&str; 3] = ["sunset_at", "sunset_note", "sunset_replaced_by"];
const PLAN_KEYS: [&str; 12] = [
    "summary",
    "command",
    "args",
    "support",
    "evidence",
    "effect",
    "network",
    "interaction",
    "platforms",
    "executable",
    "source",
    "verified_at",
];
const OPTIONAL_PLAN_KEYS: [&str; 3] = ["package", "uninstall_command", "uninstall_args"];

pub fn check_harness_keys(path: &Path, fields: &Fields) {
    let mut expected = HARNESS_KEYS.to_vec();
    for key in SUNSET_KEYS {
        if fields.contains_key(key) {
            expected.push(key);
        }
    }
    expected.sort_unstable();
    let actual: Vec<_> = fields.keys().map(String::as_str).collect();
    if actual != expected {
        panic!(
            "{}: metadata keys must be exactly {}; found {}",
            path.display(),
            expected.join(", "),
            actual.join(", ")
        );
    }
}

pub fn check_plan_keys(path: &Path, fields: &Fields) {
    let missing: Vec<_> = PLAN_KEYS
        .into_iter()
        .filter(|k| !fields.contains_key(*k))
        .collect();
    let unknown: Vec<_> = fields
        .keys()
        .filter(|k| !PLAN_KEYS.contains(&k.as_str()) && !OPTIONAL_PLAN_KEYS.contains(&k.as_str()))
        .map(String::as_str)
        .collect();
    if !missing.is_empty() || !unknown.is_empty() {
        panic!(
            "{}: plan keys mismatch; missing {}, unknown {}",
            path.display(),
            missing.join(", "),
            unknown.join(", ")
        );
    }
}

pub fn validate_sunset(path: &Path, at: &str, note: &str) {
    if at.len() != 10 || !valid_date(at) {
        panic!("{}: sunset_at must be YYYY-MM-DD, got {at}", path.display());
    }
    if note.trim().is_empty() {
        panic!("{}: sunset_note must say what happened", path.display());
    }
}

fn valid_date(value: &str) -> bool {
    let b = value.as_bytes();
    if b.len() < 10 || b[4] != b'-' || b[7] != b'-' {
        return false;
    }
    let (Ok(y), Ok(m), Ok(d)) = (
        value[..4].parse::<u32>(),
        value[5..7].parse::<u8>(),
        value[8..10].parse::<u8>(),
    ) else {
        return false;
    };
    let leap = y % 4 == 0 && (y % 100 != 0 || y % 400 == 0);
    let last = match m {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        2 if leap => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => return false,
    };
    (1..=last).contains(&d)
}
