//! HeaderDegrade: segment-level narrow-width fallbacks for the top bar so
//! identity shortens cleanly to `TJ` and live telemetry drops low-priority
//! clauses (`gate`, `active`) before readiness ever disappears.

/// Shorter left-identity candidates, longest first:
/// full title + cwd -> full title -> `TJ` initials.
pub fn left_candidates(header: &str, cwd: &str) -> Vec<String> {
    let mut out = Vec::new();
    if !cwd.is_empty() {
        out.push(format!("{header} · {cwd}"));
    }
    out.push(header.to_string());
    let short = abbreviate(header);
    if short != strip_escapes(header) {
        out.push(short);
    }
    out
}

/// Shorter right-telemetry candidates, longest first:
/// drops trailing clauses (`gate:...`) while keeping readiness and active.
pub fn right_candidates(telemetry: &str) -> Vec<String> {
    let clauses: Vec<&str> = telemetry.split(" · ").collect();
    if clauses.len() <= 1 {
        return vec![telemetry.to_string()];
    }
    let mut out = vec![telemetry.to_string()];
    if let Some(pos) = clauses
        .iter()
        .position(|c| strip_escapes(c).contains("ready"))
    {
        if pos > 0 {
            out.push(format!("{} · {}", clauses[0], clauses[pos]));
        }
        out.push(clauses[pos].to_string());
    } else {
        out.push(clauses[0].to_string());
    }
    out
}

fn abbreviate(identity: &str) -> String {
    let plain = strip_escapes(identity);
    let cleaned = plain.trim_start_matches(['◆', '▸', ' ']);
    let mut words = cleaned.split_whitespace();
    match (words.next(), words.next()) {
        (Some(first), Some(second)) => {
            let initial = |word: &str| word.chars().next().unwrap_or(' ');
            format!("{}{}", initial(first), initial(second))
        }
        _ => plain,
    }
}

/// Removes CSI escape sequences (`ESC [ ... <letter>`) and keeps visible text.
pub fn strip_escapes(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars();
    while let Some(c) = chars.next() {
        if c == '\x1b' {
            for next in chars.by_ref() {
                if next.is_ascii_alphabetic() {
                    break;
                }
            }
        } else {
            out.push(c);
        }
    }
    out
}

#[cfg(test)]
#[path = "../../tests/layout_degrade.rs"]
mod tests;
