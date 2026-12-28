use std::process::{Command, Stdio};

use crate::domain::action::{Action, ActionKind};
use crate::ports::{ActionRunner, RunError};

/// Starts programs and opens addresses on this computer.
pub struct SystemActionRunner;

impl ActionRunner for SystemActionRunner {
    fn run(&self, action: &Action) -> Result<(), RunError> {
        match &action.kind {
            ActionKind::App { command, args } => {
                let mut child = Command::new(command)
                    .args(args)
                    .stdin(Stdio::null())
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .spawn()
                    .map_err(|e| RunError::Start {
                        target: command.clone(),
                        reason: describe(&e),
                    })?;
                // Reap the process when it exits so it never lingers as a zombie.
                std::thread::spawn(move || {
                    let _ = child.wait();
                });
                Ok(())
            }
            ActionKind::Url { url } => open::that_detached(url).map_err(|e| RunError::Start {
                target: url.clone(),
                reason: describe(&e),
            }),
        }
    }
}

/// A reason a person can act on, instead of an OS error code.
fn describe(err: &std::io::Error) -> String {
    match err.kind() {
        std::io::ErrorKind::NotFound => "is not installed on this PC".to_string(),
        std::io::ErrorKind::PermissionDenied => "is not allowed to run".to_string(),
        _ => format!("could not start ({err})"),
    }
}
