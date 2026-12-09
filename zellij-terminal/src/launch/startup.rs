//! `startup_sessions` in the `terminal` section: the sessions a plain app launch (double-click,
//! Dock, or a Dock click with no windows open) opens, one window each, instead of a new session.
//!
//! ```kdl
//! terminal {
//!     startup_sessions {
//!         session "home"
//!         session "work" mode="fullscreen"
//!     }
//! }
//! ```
//!
//! Each session is attached, resurrected if it exited, or created. `mode` takes the same values as
//! `startup_mode`. Read straight from the file so the shared config types stay untouched.

use clap::ValueEnum;
use kdl::KdlDocument;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use zellij_utils::app_control::OpenWindowRequest;
use zellij_utils::input::terminal::StartupMode;

static APP_LAUNCH: AtomicBool = AtomicBool::new(false);

/// Called by the binary when it was opened as an app with no arguments.
pub fn mark_app_launch() {
    APP_LAUNCH.store(true, Ordering::SeqCst);
}

pub(crate) fn is_app_launch() -> bool {
    APP_LAUNCH.load(Ordering::SeqCst)
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct StartupSession {
    pub name: String,
    pub mode: Option<StartupMode>,
}

pub(crate) fn parse(text: &str) -> Vec<StartupSession> {
    let Ok(doc) = text.parse::<KdlDocument>() else {
        return vec![];
    };
    let Some(list) = doc
        .get("terminal")
        .and_then(|terminal| terminal.children())
        .and_then(|terminal| terminal.get("startup_sessions"))
        .and_then(|list| list.children())
    else {
        return vec![];
    };
    list.nodes()
        .iter()
        .filter(|node| node.name().value() == "session")
        .filter_map(|node| {
            let name = node
                .entries()
                .iter()
                .find(|entry| entry.name().is_none())?
                .value()
                .as_string()?
                .to_owned();
            let mode = node
                .entries()
                .iter()
                .find(|entry| entry.name().map(|n| n.value()) == Some("mode"))
                .and_then(|entry| entry.value().as_string())
                .and_then(|mode| StartupMode::from_str(mode, true).ok());
            Some(StartupSession { name, mode })
        })
        .collect()
}

pub(crate) fn requests(config_path: Option<&Path>) -> Vec<OpenWindowRequest> {
    let Some(text) = config_path.and_then(|path| std::fs::read_to_string(path).ok()) else {
        return vec![];
    };
    parse(&text)
        .into_iter()
        .map(|session| OpenWindowRequest {
            session: Some(session.name),
            create: true,
            startup_mode: session.mode,
            ..OpenWindowRequest::default()
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sessions_and_modes_are_read_in_order() {
        let text = r#"
            keybinds { }
            terminal {
                font_size 15
                startup_sessions {
                    session "home"
                    session "work" mode="fullscreen"
                    session "bad" mode="sideways"
                }
            }
        "#;
        assert_eq!(
            parse(text),
            vec![
                StartupSession { name: "home".into(), mode: None },
                StartupSession { name: "work".into(), mode: Some(StartupMode::Fullscreen) },
                StartupSession { name: "bad".into(), mode: None },
            ]
        );
    }

    #[test]
    fn no_list_means_no_startup_sessions() {
        assert!(parse("terminal { font_size 15 }").is_empty());
        assert!(parse("not kdl {").is_empty());
    }
}
