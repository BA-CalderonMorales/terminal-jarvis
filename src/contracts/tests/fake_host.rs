use crate::contracts::{Harness, ReadOnlyHost};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

/// In-memory deterministic `ReadOnlyHost` for zero-disk, zero-subprocess tests.
#[derive(Clone, Debug)]
pub struct FakeReadOnlyHost {
    pub today: String,
    pub binaries: BTreeSet<String>,
    pub env: BTreeMap<String, String>,
    pub active: Option<String>,
}

impl FakeReadOnlyHost {
    pub fn on(today: &str) -> Self {
        Self {
            today: today.to_string(),
            binaries: BTreeSet::new(),
            env: BTreeMap::new(),
            active: None,
        }
    }

    pub fn with_binary(mut self, binary: &str) -> Self {
        self.binaries.insert(binary.to_string());
        self
    }

    pub fn with_env(mut self, key: &str, value: &str) -> Self {
        self.env.insert(key.to_string(), value.to_string());
        self
    }

    pub fn with_active(mut self, name: &str) -> Self {
        self.active = Some(name.to_string());
        self
    }
}

impl ReadOnlyHost for FakeReadOnlyHost {
    fn today_utc(&self) -> String {
        self.today.clone()
    }

    fn command_on_path(&self, binary: &str) -> bool {
        self.binaries.contains(binary)
    }

    fn missing_env(&self, harness: &Harness) -> Vec<String> {
        harness
            .env
            .iter()
            .filter(|key| {
                self.env
                    .get(*key)
                    .is_none_or(|value| value.trim().is_empty())
            })
            .cloned()
            .collect()
    }

    fn active_harness(&self, _home: &Path) -> Result<Option<String>, String> {
        Ok(self.active.clone())
    }

    fn env_var(&self, key: &str) -> Option<String> {
        self.env.get(key).cloned()
    }
}
