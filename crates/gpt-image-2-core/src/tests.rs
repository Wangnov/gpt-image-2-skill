use super::*;
use std::sync::Mutex;

static CODEX_HOME_TEST_LOCK: Mutex<()> = Mutex::new(());

struct TestCodexHome {
    previous: Option<std::ffi::OsString>,
}

impl TestCodexHome {
    fn set(path: &Path) -> Self {
        let previous = std::env::var_os("CODEX_HOME");
        unsafe {
            std::env::set_var("CODEX_HOME", path);
        }
        Self { previous }
    }
}

impl Drop for TestCodexHome {
    fn drop(&mut self) {
        unsafe {
            if let Some(previous) = &self.previous {
                std::env::set_var("CODEX_HOME", previous);
            } else {
                std::env::remove_var("CODEX_HOME");
            }
        }
    }
}

mod auth_refresh;
mod config_provider;
mod history_storage;
mod image_26;
mod image_requests;
mod network_safety;
mod notification_delivery;
mod notifications;
mod proxy;
mod recovery;
mod storage_config;

#[test]
fn cli_information_flags_use_success_envelopes() {
    for args in [vec!["--version"], vec!["-V"], vec!["--json", "--version"]] {
        let argv = std::iter::once(CLI_NAME)
            .chain(args)
            .map(String::from)
            .collect::<Vec<_>>();
        let out = run_json(&argv);
        assert_eq!(out.exit_status, 0);
        assert_eq!(out.payload["ok"], true);
        assert_eq!(out.payload["version"], VERSION);
    }
    for args in [vec!["--help"], vec!["images", "--help"]] {
        let argv = std::iter::once(CLI_NAME)
            .chain(args)
            .map(String::from)
            .collect::<Vec<_>>();
        let out = run_json(&argv);
        assert_eq!(out.exit_status, 0);
        assert_eq!(out.payload["ok"], true);
        assert!(out.payload["help"].as_str().unwrap().contains("Usage:"));
    }
}

#[test]
fn cli_parse_errors_still_fail() {
    for args in [vec![], vec!["--bad-flag"], vec!["images", "generate"]] {
        let argv = std::iter::once(CLI_NAME)
            .chain(args)
            .map(String::from)
            .collect::<Vec<_>>();
        let out = run_json(&argv);
        assert_eq!(out.exit_status, 2);
        assert_eq!(out.payload["error"]["code"], "invalid_command");
    }
}
