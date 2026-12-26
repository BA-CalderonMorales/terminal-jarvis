use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::MutexGuard;

static COUNTER: AtomicU64 = AtomicU64::new(0);

pub(crate) struct HelpEnvGuard {
    _lock: MutexGuard<'static, ()>,
    home_dir: PathBuf,
    prev: [(&'static str, Option<String>); 3],
}

impl Drop for HelpEnvGuard {
    fn drop(&mut self) {
        for (key, val) in &self.prev {
            match val {
                Some(v) => std::env::set_var(key, v),
                None => std::env::remove_var(key),
            }
        }
        let _ = std::fs::remove_dir_all(&self.home_dir);
    }
}

pub(crate) fn env_guard() -> HelpEnvGuard {
    let lock = crate::ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let id = COUNTER.fetch_add(1, Ordering::Relaxed);
    let home_dir = std::env::temp_dir().join(format!("tj-help-env-{}-{id}", std::process::id()));
    let _ = std::fs::create_dir_all(&home_dir);
    let prev = [
        (
            "TERMINAL_JARVIS_FLAGS",
            std::env::var("TERMINAL_JARVIS_FLAGS").ok(),
        ),
        (
            "TERMINAL_JARVIS_HOME",
            std::env::var("TERMINAL_JARVIS_HOME").ok(),
        ),
        (
            "TJ_FLAG_SCANNER_CHOICE",
            std::env::var("TJ_FLAG_SCANNER_CHOICE").ok(),
        ),
    ];
    std::env::remove_var("TERMINAL_JARVIS_FLAGS");
    std::env::set_var("TERMINAL_JARVIS_HOME", &home_dir);
    std::env::set_var("TJ_FLAG_SCANNER_CHOICE", "0");
    HelpEnvGuard {
        _lock: lock,
        home_dir,
        prev,
    }
}

#[test]
fn help_advertises_the_keys_the_surface_honours() {
    let _env = env_guard();
    let text = super::text(120);
    for key in ["^O", "^P", "^T", "tab", "esc / i", "q / ^D"] {
        assert!(
            text.contains(key),
            "help hides how to reach `{key}`:\n{text}"
        );
    }
}
