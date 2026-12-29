//! Describes how the GUI opens a product in a new terminal window.
//!
//! The CLI keeps running the product in the current terminal (`cove run`);
//! the GUI has no console, so it asks the platform for a fresh terminal.

use std::path::{Path, PathBuf};

use crate::adapter::Launch;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TerminalCommand {
    pub program: String,
    pub args: Vec<String>,
    pub cwd: PathBuf,
}

#[derive(Debug, thiserror::Error)]
pub enum LaunchError {
    #[error("no terminal emulator found; run `{program}` from a terminal instead")]
    NoTerminal { program: String },
}

/// Build the command that opens a new terminal in `project_dir` and runs the
/// product launcher. `available` reports whether a program exists on PATH.
pub fn terminal_command(
    project_dir: &Path,
    launch: Launch,
    available: impl Fn(&str) -> bool,
) -> Result<TerminalCommand, LaunchError> {
    let dir = project_dir.display().to_string();
    let mut product_args = vec![launch.program.to_string()];
    product_args.extend(launch.args.iter().map(|arg| arg.to_string()));

    #[cfg(windows)]
    {
        if available("wt") {
            let mut args = vec!["-d".to_string(), dir];
            args.extend(product_args);
            return Ok(TerminalCommand {
                program: "wt".into(),
                args,
                cwd: project_dir.to_path_buf(),
            });
        }
        // `start` takes an empty title argument before flags and the command.
        let mut args = vec![
            "/C".to_string(),
            "start".to_string(),
            String::new(),
            "/D".to_string(),
            dir,
            "cmd".to_string(),
            "/K".to_string(),
        ];
        args.extend(product_args);
        Ok(TerminalCommand {
            program: "cmd".into(),
            args,
            cwd: project_dir.to_path_buf(),
        })
    }

    #[cfg(unix)]
    {
        let candidates: [(&str, &str); 3] = [
            ("x-terminal-emulator", "-e"),
            ("gnome-terminal", "--"),
            ("konsole", "-e"),
        ];
        for (program, separator) in candidates {
            if available(program) {
                let mut args = vec![separator.to_string()];
                args.extend(product_args);
                return Ok(TerminalCommand {
                    program: program.into(),
                    args,
                    cwd: project_dir.to_path_buf(),
                });
            }
        }
        Err(LaunchError::NoTerminal {
            program: launch.program.to_string(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LAUNCH: Launch = Launch {
        program: "claude",
        args: &[],
    };

    #[test]
    #[cfg(windows)]
    fn prefers_windows_terminal_when_available() {
        let dir = Path::new("d:/work/proj");

        let command = terminal_command(dir, LAUNCH, |program| program == "wt").unwrap();

        assert_eq!(command.program, "wt");
        assert_eq!(command.args, vec!["-d", "d:/work/proj", "claude"]);
        assert_eq!(command.cwd, dir);
    }

    #[test]
    #[cfg(windows)]
    fn falls_back_to_cmd_start() {
        let dir = Path::new("d:/work/proj");

        let command = terminal_command(dir, LAUNCH, |_| false).unwrap();

        assert_eq!(command.program, "cmd");
        assert_eq!(
            command.args,
            vec![
                "/C",
                "start",
                "",
                "/D",
                "d:/work/proj",
                "cmd",
                "/K",
                "claude"
            ]
        );
    }

    #[test]
    #[cfg(unix)]
    fn picks_first_available_terminal() {
        let dir = Path::new("/work/proj");

        let command = terminal_command(dir, LAUNCH, |program| program == "gnome-terminal").unwrap();
        assert_eq!(command.program, "gnome-terminal");
        assert_eq!(command.args, vec!["--", "claude"]);

        assert!(matches!(
            terminal_command(dir, LAUNCH, |_| false),
            Err(LaunchError::NoTerminal { .. })
        ));
    }
}
