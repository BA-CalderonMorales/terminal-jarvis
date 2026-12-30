use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

pub type Fields = BTreeMap<String, String>;

pub fn parse_file(path: &Path) -> Fields {
    let text = fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let mut fields = BTreeMap::new();
    for (idx, raw) in text.lines().enumerate() {
        let line = strip_comment(raw).trim();
        if line.is_empty() {
            continue;
        }
        let (k, v) = line
            .split_once('=')
            .unwrap_or_else(|| panic!("{}:{}: missing '='", path.display(), idx + 1));
        let key = k.trim().to_string();
        if fields.insert(key.clone(), v.trim().to_string()).is_some() {
            panic!("{}:{}: duplicate key '{key}'", path.display(), idx + 1);
        }
    }
    fields
}

fn strip_comment(line: &str) -> &str {
    let mut quoted = false;
    let mut escaped = false;
    for (at, ch) in line.char_indices() {
        match ch {
            _ if escaped => escaped = false,
            '\\' if quoted => escaped = true,
            '"' => quoted = !quoted,
            '#' if !quoted => return &line[..at],
            _ => {}
        }
    }
    line
}

pub fn strip_quotes(value: &str) -> String {
    value
        .strip_prefix('"')
        .and_then(|v| v.strip_suffix('"'))
        .unwrap_or_else(|| panic!("expected quoted string, got {value}"))
        .to_string()
}

pub fn req_str(f: &Fields, key: &str) -> String {
    strip_quotes(f.get(key).unwrap_or_else(|| panic!("missing '{key}'")))
}

pub fn opt_str(f: &Fields, key: &str) -> Option<String> {
    f.get(key).map(|v| strip_quotes(v))
}

pub fn req_bool(f: &Fields, key: &str) -> bool {
    match f.get(key).map(String::as_str) {
        Some("true") => true,
        Some("false") => false,
        other => panic!("invalid bool for '{key}': {other:?}"),
    }
}

pub fn req_list(f: &Fields, key: &str) -> Vec<String> {
    let raw = f.get(key).unwrap_or_else(|| panic!("missing '{key}'"));
    let inner = raw
        .trim()
        .strip_prefix('[')
        .and_then(|v| v.strip_suffix(']'))
        .unwrap_or_else(|| panic!("'{key}' must be an array: {raw}"));
    if inner.trim().is_empty() {
        return Vec::new();
    }
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut quoted = false;
    for ch in inner.chars() {
        match ch {
            '"' => {
                quoted = !quoted;
                cur.push(ch);
            }
            ',' if !quoted => {
                out.push(strip_quotes(cur.trim()));
                cur.clear();
            }
            _ => cur.push(ch),
        }
    }
    if quoted {
        panic!("unterminated quoted string array value for '{key}': {raw}");
    }
    out.push(strip_quotes(cur.trim()));
    out
}
