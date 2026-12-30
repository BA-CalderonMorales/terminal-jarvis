use crate::contracts::{
    Capability, CapabilityPlan, CommandPlan, Effect, EnvMode, EvidenceMode, Harness, Interaction,
    Sunset, SupportState,
};
use std::io;

include!(concat!(env!("OUT_DIR"), "/embedded_catalog.rs"));

pub fn load() -> io::Result<Vec<Harness>> {
    let harnesses = HARNESSES.iter().map(materialize).collect();
    super::validate::checked(harnesses)
}

fn materialize(raw: &RawHarness) -> Harness {
    Harness {
        name: raw.name.to_string(),
        display: raw.display.to_string(),
        description: raw.description.to_string(),
        binary: raw.binary.to_string(),
        env_mode: raw.env_mode,
        env: raw.env.iter().map(|s| (*s).to_string()).collect(),
        capabilities: raw.capabilities.iter().map(materialize_cap).collect(),
        sunset: raw.sunset.as_ref().map(|s| Sunset {
            at: s.at.to_string(),
            note: s.note.to_string(),
            replaced_by: s.replaced_by.map(str::to_string),
        }),
    }
}

fn materialize_cap(raw: &RawCap) -> CapabilityPlan {
    CapabilityPlan {
        capability: raw.cap,
        summary: raw.summary.to_string(),
        command: to_cmd(&raw.command),
        support: raw.support,
        evidence: raw.evidence,
        effect: raw.effect,
        network: raw.network,
        interaction: raw.interaction,
        platforms: raw.platforms.iter().map(|s| (*s).to_string()).collect(),
        executable: raw.executable.to_string(),
        source: raw.source.to_string(),
        verified_at: raw.verified_at.to_string(),
        package: raw.package.map(str::to_string),
        uninstall: raw.uninstall.as_ref().map(to_cmd),
    }
}

fn to_cmd(raw: &RawCmd) -> CommandPlan {
    CommandPlan::new(
        raw.command.to_string(),
        raw.args.iter().map(|s| (*s).to_string()).collect(),
    )
}

#[cfg(test)]
#[path = "../tests/embedded_test.rs"]
mod tests;
