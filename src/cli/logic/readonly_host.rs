use crate::contracts::{Harness, ReadOnlyHost};
use std::path::Path;

/// Live OS implementation of the read-only host capability boundary.
pub struct SystemReadOnly;

impl ReadOnlyHost for SystemReadOnly {
    fn today_utc(&self) -> String {
        crate::catalog::today_utc()
    }

    fn command_on_path(&self, binary: &str) -> bool {
        crate::security::command_on_path(binary)
    }

    fn missing_env(&self, harness: &Harness) -> Vec<String> {
        crate::security::missing_env(harness)
    }

    fn active_harness(&self, home: &Path) -> Result<Option<String>, String> {
        crate::context::load(home)
            .map(|session| session.map(|value| value.active_harness))
            .map_err(|error| error.to_string())
    }

    fn env_var(&self, key: &str) -> Option<String> {
        std::env::var(key).ok()
    }
}
