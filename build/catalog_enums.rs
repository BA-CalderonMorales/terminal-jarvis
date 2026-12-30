pub const HEADER: &str = "\
pub struct RawCmd { pub command: &'static str, pub args: &'static [&'static str] }
pub struct RawSunset { pub at: &'static str, pub note: &'static str, pub replaced_by: Option<&'static str> }
pub struct RawCap { pub cap: Capability, pub summary: &'static str, pub command: RawCmd, pub support: SupportState, pub evidence: EvidenceMode, pub effect: Effect, pub network: bool, pub interaction: Interaction, pub platforms: &'static [&'static str], pub executable: &'static str, pub source: &'static str, pub verified_at: &'static str, pub package: Option<&'static str>, pub uninstall: Option<RawCmd> }
pub struct RawHarness { pub name: &'static str, pub display: &'static str, pub description: &'static str, pub binary: &'static str, pub env_mode: EnvMode, pub env: &'static [&'static str], pub capabilities: &'static [RawCap], pub sunset: Option<RawSunset> }
pub const HARNESSES: &[RawHarness] = &[
";

pub fn opt_lit(val: Option<&str>) -> String {
    match val {
        Some(v) => format!("Some({v:?})"),
        None => "None".to_string(),
    }
}

pub fn map_env_mode(v: &str) -> &'static str {
    match v {
        "none" => "EnvMode::None",
        "optional" => "EnvMode::Optional",
        "any" => "EnvMode::Any",
        "all" => "EnvMode::All",
        other => panic!("unknown env_mode: {other}"),
    }
}

pub fn map_cap(v: &str) -> &'static str {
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

pub fn map_support(v: &str) -> &'static str {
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

pub fn map_evidence(v: &str) -> &'static str {
    match v {
        "deterministic" => "EvidenceMode::Deterministic",
        "disposable-real" => "EvidenceMode::DisposableReal",
        "manual" => "EvidenceMode::Manual",
        "unsupported" => "EvidenceMode::Unsupported",
        other => panic!("unknown evidence: {other}"),
    }
}

pub fn map_effect(v: &str) -> &'static str {
    match v {
        "read-only" => "Effect::ReadOnly",
        "state-changing" => "Effect::StateChanging",
        "dangerous" => "Effect::Dangerous",
        other => panic!("unknown effect: {other}"),
    }
}

pub fn map_interaction(v: &str) -> &'static str {
    match v {
        "noninteractive" => "Interaction::Noninteractive",
        "interactive" => "Interaction::Interactive",
        other => panic!("unknown interaction: {other}"),
    }
}
