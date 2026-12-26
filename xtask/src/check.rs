//! The checks that every change must pass, both locally and in CI.

use std::env;
use std::error::Error;
use std::path::Path;
use std::process::Command;

use crate::{layers, specs};

type Outcome = Result<(), Box<dyn Error>>;

/// One named check.
struct Step {
    name: &'static str,
    run: fn() -> Outcome,
}

const STEPS: &[Step] = &[
    Step {
        name: "format",
        run: || cargo(&["fmt", "--all", "--check"]),
    },
    Step {
        name: "layers",
        run: check_layers,
    },
    Step {
        name: "specs",
        run: check_specs,
    },
    Step {
        name: "lint",
        run: || {
            cargo(&[
                "clippy",
                "--workspace",
                "--all-targets",
                "--locked",
                "--",
                "--deny=warnings",
            ])
        },
    },
    Step {
        name: "test",
        run: || cargo(&["test", "--workspace", "--locked"]),
    },
    Step {
        name: "docs",
        run: check_docs,
    },
    Step {
        name: "wasm",
        run: check_wasm,
    },
    Step {
        name: "dependencies",
        run: check_dependencies,
    },
];

/// Runs the named steps, or every step when none is named.
///
/// A failing step does not stop the later ones, so one run reports everything
/// that needs fixing.
pub(crate) fn run(names: &[String]) -> Outcome {
    if let Some(unknown) = names
        .iter()
        .find(|name| !STEPS.iter().any(|step| step.name == name.as_str()))
    {
        return Err(format!("No step is named {unknown}. Steps: {}", step_names()).into());
    }

    let mut failed = Vec::new();
    for step in STEPS {
        if !names.is_empty() && !names.iter().any(|name| name == step.name) {
            continue;
        }
        eprintln!("==> {}", step.name);
        if let Err(error) = (step.run)() {
            eprintln!("{error}");
            failed.push(step.name);
        }
    }

    if failed.is_empty() {
        eprintln!("==> All checks passed");
        Ok(())
    } else {
        let failed = failed.join(" ");
        Err(format!("==> Failed. Run again with: cargo xtask check {failed}").into())
    }
}

/// The step names, in the order they run.
pub(crate) fn step_names() -> String {
    let names: Vec<&str> = STEPS.iter().map(|step| step.name).collect();
    names.join(", ")
}

fn check_layers() -> Outcome {
    let problems = layers::check(workspace_root()?)?;
    if problems.is_empty() {
        Ok(())
    } else {
        Err(problems.join("\n").into())
    }
}

fn check_specs() -> Outcome {
    let root = workspace_root()?;
    if Command::new("openspec").arg("--version").output().is_err() {
        return Err("OpenSpec is missing. AGENTS.md says how to install it.".into());
    }

    let mut problems = specs::check(root)?;
    for arguments in [
        &["schema", "validate", "agentos"][..],
        &["validate", "--all", "--strict", "--no-interactive"],
        &["validate", "--archived", "--no-interactive"],
    ] {
        let mut command = Command::new("openspec");
        command
            .args(arguments)
            .current_dir(root)
            .env("OPENSPEC_TELEMETRY", "0");
        if let Err(error) = finish(command) {
            problems.push(format!("openspec {}: {error}", arguments.join(" ")));
        }
    }
    if problems.is_empty() {
        Ok(())
    } else {
        Err(problems.join("\n").into())
    }
}

fn check_docs() -> Outcome {
    let mut command = cargo_command(&[
        "doc",
        "--workspace",
        "--no-deps",
        "--document-private-items",
        "--locked",
    ])?;
    command.env("RUSTDOCFLAGS", "--deny=warnings");
    finish(command)
}

fn check_wasm() -> Outcome {
    let mut arguments = vec!["check", "--locked", "--target=wasm32-unknown-unknown"];
    for package in layers::portable_packages() {
        arguments.extend(["--package", package]);
    }
    cargo(&arguments)
}

fn check_dependencies() -> Outcome {
    let installed = cargo_command(&["deny", "--version"])?.output()?;
    if !installed.status.success() {
        return Err(
            "cargo-deny is missing. Install it with: cargo install --locked cargo-deny".into(),
        );
    }
    cargo(&["deny", "--locked", "check"])
}

fn cargo(arguments: &[&str]) -> Outcome {
    finish(cargo_command(arguments)?)
}

/// Builds a Cargo command that runs from the workspace root, so that the checks
/// give the same answer from any directory.
fn cargo_command(arguments: &[&str]) -> Result<Command, Box<dyn Error>> {
    let cargo = env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let mut command = Command::new(cargo);
    command.args(arguments).current_dir(workspace_root()?);
    Ok(command)
}

fn finish(mut command: Command) -> Outcome {
    let status = command.status()?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("The command stopped with {status}").into())
    }
}

fn workspace_root() -> Result<&'static Path, Box<dyn Error>> {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .ok_or_else(|| "xtask has no parent directory".into())
}

#[cfg(test)]
mod tests {
    use super::run;

    #[test]
    fn an_unknown_step_is_an_error() {
        let error = run(&["lnit".to_owned()]).unwrap_err().to_string();

        assert!(error.contains("No step is named lnit"), "{error}");
    }
}
