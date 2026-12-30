use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

const CAP_ORDER: [&str; 9] = [
    "download", "update", "headless", "version", "stats", "models", "security", "yolo", "ui",
];

pub fn emit(root: &Path, out_path: &Path) -> io::Result<()> {
    let mut out = File::create(out_path)?;
    writeln!(
        out,
        "pub struct RawCmd {{ pub command: &'static str, pub args: &'static [&'static str] }}"
    )?;
    writeln!(
        out,
        "pub struct RawSunset {{ pub at: &'static str, pub note: &'static str, pub replaced_by: Option<&'static str> }}"
    )?;
    writeln!(
        out,
        "pub struct RawCap {{ pub cap: Capability, pub summary: &'static str, pub command: RawCmd, pub support: SupportState, pub evidence: EvidenceMode, pub effect: Effect, pub network: bool, pub interaction: Interaction, pub platforms: &'static [&'static str], pub executable: &'static str, pub source: &'static str, pub verified_at: &'static str, pub package: Option<&'static str>, pub uninstall: Option<RawCmd> }}"
    )?;
    writeln!(
        out,
        "pub struct RawHarness {{ pub name: &'static str, pub display: &'static str, pub description: &'static str, pub binary: &'static str, pub env_mode: EnvMode, pub env: &'static [&'static str], pub capabilities: &'static [RawCap], pub sunset: Option<RawSunset> }}"
    )?;
    writeln!(out, "pub const HARNESSES: &[RawHarness] = &[")?;

    if root.is_dir() {
        let mut dirs: Vec<PathBuf> = fs::read_dir(root)?
            .map(|e| e.map(|e| e.path()))
            .collect::<io::Result<Vec<_>>>()?
            .into_iter()
            .filter(|p| p.is_dir())
            .collect();
        dirs.sort();
        for dir in dirs {
            emit_harness(&mut out, &dir)?;
        }
    }
    writeln!(out, "];")
}

fn emit_harness(out: &mut File, dir: &Path) -> io::Result<()> {
    let meta_path = dir.join("index.toml");
    println!("cargo:rerun-if-changed={}", meta_path.display());
    let meta = parse_file(&meta_path);
    let name = req_str(&meta, "name");
    let display = req_str(&meta, "display");
    let description = req_str(&meta, "description");
    let binary = req_str(&meta, "binary");
    let env_mode = map_env_mode(&req_str(&meta, "env_mode"));
    let env = req_list(&meta, "env");
    let sunset = match (
        opt_str(&meta, "sunset_at"),
        opt_str(&meta, "sunset_note"),
        opt_str(&meta, "sunset_replaced_by"),
    ) {
        (Some(at), Some(note), repl) => format!(
            "Some(RawSunset {{ at: {at:?}, note: {note:?}, replaced_by: {} }})",
            opt_lit(repl.as_deref())
        ),
        (None, None, None) => "None".to_string(),
        _ => panic!("invalid sunset fields in {}", meta_path.display()),
    };

    writeln!(out, "    RawHarness {{")?;
    writeln!(out, "        name: {name:?},")?;
    writeln!(out, "        display: {display:?},")?;
    writeln!(out, "        description: {description:?},")?;
    writeln!(out, "        binary: {binary:?},")?;
    writeln!(out, "        env_mode: {env_mode},")?;
    writeln!(out, "        env: &{env:?},")?;
    writeln!(out, "        capabilities: &[")?;
    for cap in CAP_ORDER {
        emit_cap(out, dir, cap)?;
    }
    writeln!(out, "        ],")?;
    writeln!(out, "        sunset: {sunset},")?;
    writeln!(out, "    }},")
}

fn emit_cap(out: &mut File, dir: &Path, cap: &str) -> io::Result<()> {
    let cap_path = dir.join(cap).join("index.toml");
    println!("cargo:rerun-if-changed={}", cap_path.display());
    let f = parse_file(&cap_path);
    let cap_enum = map_cap(cap);
    let summary = req_str(&f, "summary");
    let command = req_str(&f, "command");
    let args = req_list(&f, "args");
    let support = map_support(&req_str(&f, "support"));
    let evidence = map_evidence(&req_str(&f, "evidence"));
    let effect = map_effect(&req_str(&f, "effect"));
    let network = req_bool(&f, "network");
    let interaction = map_interaction(&req_str(&f, "interaction"));
    let platforms = req_list(&f, "platforms");
    let executable = req_str(&f, "executable");
    let source = req_str(&f, "source");
    let verified_at = req_str(&f, "verified_at");
    let package = opt_str(&f, "package");
    let uninstall = match (
        opt_str(&f, "uninstall_command"),
        f.contains_key("uninstall_args"),
    ) {
        (Some(uc), true) => {
            let ua = req_list(&f, "uninstall_args");
            format!("Some(RawCmd {{ command: {uc:?}, args: &{ua:?} }})")
        }
        (None, false) => "None".to_string(),
        _ => panic!("invalid uninstall pair in {}", cap_path.display()),
    };

    writeln!(
        out,
        "            RawCap {{ cap: {cap_enum}, summary: {summary:?}, command: RawCmd {{ command: {command:?}, args: &{args:?} }}, support: {support}, evidence: {evidence}, effect: {effect}, network: {network}, interaction: {interaction}, platforms: &{platforms:?}, executable: {executable:?}, source: {source:?}, verified_at: {verified_at:?}, package: {}, uninstall: {uninstall} }},",
        opt_lit(package.as_deref())
    )
}

fn opt_lit(val: Option<&str>) -> String {
    match val {
        Some(v) => format!("Some({v:?})"),
        None => "None".to_string(),
    }
}

fn parse_file(path: &Path) -> BTreeMap<String, String> {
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
        fields.insert(k.trim().to_string(), v.trim().to_string());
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

fn strip_quotes(value: &str) -> String {
    value
        .strip_prefix('"')
        .and_then(|v| v.strip_suffix('"'))
        .unwrap_or_else(|| panic!("expected quoted string, got {value}"))
        .to_string()
}

fn req_str(f: &BTreeMap<String, String>, key: &str) -> String {
    strip_quotes(f.get(key).unwrap_or_else(|| panic!("missing '{key}'")))
}

fn opt_str(f: &BTreeMap<String, String>, key: &str) -> Option<String> {
    f.get(key).map(|v| strip_quotes(v))
}

fn req_bool(f: &BTreeMap<String, String>, key: &str) -> bool {
    match f.get(key).map(String::as_str) {
        Some("true") => true,
        Some("false") => false,
        other => panic!("invalid bool for '{key}': {other:?}"),
    }
}

fn req_list(f: &BTreeMap<String, String>, key: &str) -> Vec<String> {
    let Some(raw) = f.get(key) else {
        return Vec::new();
    };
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
    out.push(strip_quotes(cur.trim()));
    out
}

fn map_env_mode(v: &str) -> &'static str {
    match v {
        "none" => "EnvMode::None",
        "optional" => "EnvMode::Optional",
        "any" => "EnvMode::Any",
        "all" => "EnvMode::All",
        other => panic!("unknown env_mode: {other}"),
    }
}

fn map_cap(v: &str) -> &'static str {
    match v {
        "download" => "Capability::Download",
        "update" => "Capability::Update",
        "headless" => "Capability::Headless",
        "version" => "Capability::Version",
        "stats" => "Capability::Stats",
        "models" => "Capability::Models",
        "security" => "Capability::Security",
        "yolo" => "Capability::Yolo",
        "ui" => "Capability::Ui",
        other => panic!("unknown capability: {other}"),
    }
}

fn map_support(v: &str) -> &'static str {
    match v {
        "verified" => "SupportState::Verified",
        "expected" => "SupportState::Expected",
        "manual" => "SupportState::Manual",
        "stub" => "SupportState::Stub",
        "unsupported" => "SupportState::Unsupported",
        "disabled" => "SupportState::Disabled",
        "unknown" => "SupportState::Unknown",
        other => panic!("unknown support: {other}"),
    }
}

fn map_evidence(v: &str) -> &'static str {
    match v {
        "deterministic" => "EvidenceMode::Deterministic",
        "disposable-real" => "EvidenceMode::DisposableReal",
        "manual" => "EvidenceMode::Manual",
        "unsupported" => "EvidenceMode::Unsupported",
        other => panic!("unknown evidence: {other}"),
    }
}

fn map_effect(v: &str) -> &'static str {
    match v {
        "read-only" => "Effect::ReadOnly",
        "state-changing" => "Effect::StateChanging",
        "dangerous" => "Effect::Dangerous",
        other => panic!("unknown effect: {other}"),
    }
}

fn map_interaction(v: &str) -> &'static str {
    match v {
        "noninteractive" => "Interaction::Noninteractive",
        "interactive" => "Interaction::Interactive",
        other => panic!("unknown interaction: {other}"),
    }
}
