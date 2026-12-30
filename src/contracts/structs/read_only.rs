use super::harness::Harness;
use std::path::Path;

/// Capability-locked host view for read-only CLI queries.
///
/// Mirrors the Blood rewrite's `ReadFs`/`ReadEnv`/`ReadClock` separation:
/// functions taking `&dyn ReadOnlyHost` cannot write to disk, mutate session
/// state, or spawn arbitrary subprocesses.
pub trait ReadOnlyHost {
    fn today_utc(&self) -> String;
    fn command_on_path(&self, binary: &str) -> bool;
    fn missing_env(&self, harness: &Harness) -> Vec<String>;
    fn active_harness(&self, home: &Path) -> Result<Option<String>, String>;
    fn env_var(&self, key: &str) -> Option<String>;
}
