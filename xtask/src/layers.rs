//! The rules for which crate may depend on which.
//!
//! [`RULES`] is the source of truth. A crate that has no rule fails the check,
//! so adding a crate means deciding where it belongs.

use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde::Deserialize;

/// What one workspace crate may depend on.
struct Rule {
    package: &'static str,
    /// The workspace crates it may use, in tests too.
    workspace: &'static [&'static str],
    /// The crates from outside the workspace that it may ship with.
    external: External,
}

/// Which outside crates a crate may use. Test-only dependencies are exempt.
enum External {
    /// Any crate that passes the dependency check.
    Any,
    /// Only the listed crates. The crate is also portable: it must compile to
    /// WebAssembly. Anything listed must do no input or output and bring no
    /// async runtime or web framework with it.
    Portable(&'static [&'static str]),
}

const RULES: &[Rule] = &[
    Rule {
        package: "agentos-core",
        workspace: &[],
        external: External::Portable(&[]),
    },
    Rule {
        package: "agentos-app",
        workspace: &["agentos-core"],
        external: External::Portable(&[]),
    },
    // Modules never depend on each other.
    Rule {
        package: "agentos-tracking",
        workspace: &["agentos-core", "agentos-app"],
        external: External::Portable(&[]),
    },
    Rule {
        package: "agentos-docs",
        workspace: &["agentos-core", "agentos-app"],
        external: External::Portable(&[]),
    },
    Rule {
        package: "agentos-services",
        workspace: &["agentos-core", "agentos-app"],
        external: External::Any,
    },
    // The ways in serve whatever the modules declare, so they never name one.
    Rule {
        package: "agentos-api",
        workspace: &["agentos-app"],
        external: External::Any,
    },
    Rule {
        package: "agentos-mcp",
        workspace: &["agentos-app"],
        external: External::Any,
    },
    Rule {
        package: "agentos-web",
        workspace: &["agentos-app"],
        external: External::Any,
    },
    Rule {
        package: "agentos-auth",
        workspace: &["agentos-app"],
        external: External::Any,
    },
    Rule {
        package: "agentos-sqlite",
        workspace: &["agentos-app"],
        external: External::Any,
    },
    Rule {
        package: "agentos-plugin-sdk",
        workspace: &["agentos-core"],
        external: External::Any,
    },
    // Plugins get no private access to AgentOS.
    Rule {
        package: "agentos-plugin-github",
        workspace: &["agentos-plugin-sdk"],
        external: External::Any,
    },
    Rule {
        package: "xtask",
        workspace: &[],
        external: External::Any,
    },
];

/// The part of `cargo metadata` that the rules need.
#[derive(Deserialize)]
struct Metadata {
    packages: Vec<Package>,
}

#[derive(Deserialize)]
struct Package {
    name: String,
    manifest_path: PathBuf,
    dependencies: Vec<Dependency>,
}

#[derive(Deserialize)]
struct Dependency {
    name: String,
    /// `None` for a normal dependency, otherwise `dev` or `build`.
    kind: Option<String>,
    /// Set when the dependency is a crate in this repository.
    path: Option<PathBuf>,
}

/// The crates that must compile to WebAssembly.
pub(crate) fn portable_packages() -> impl Iterator<Item = &'static str> {
    RULES
        .iter()
        .filter(|rule| matches!(rule.external, External::Portable(_)))
        .map(|rule| rule.package)
}

/// Compares every workspace crate with its rule and returns the problems.
pub(crate) fn check(root: &Path) -> Result<Vec<String>, Box<dyn Error>> {
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let output = Command::new(cargo)
        .args(["metadata", "--format-version=1", "--no-deps", "--locked"])
        .current_dir(root)
        .output()?;
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).into());
    }
    let metadata: Metadata = serde_json::from_slice(&output.stdout)?;

    let mut problems = dependency_problems(&metadata.packages);
    for package in &metadata.packages {
        if !inherits_lints(&fs::read_to_string(&package.manifest_path)?)? {
            problems.push(format!(
                "{} must inherit the workspace lints: add `[lints] workspace = true`",
                package.name
            ));
        }
    }
    Ok(problems)
}

fn dependency_problems(packages: &[Package]) -> Vec<String> {
    let mut problems = Vec::new();
    for package in packages {
        let Some(rule) = RULES.iter().find(|rule| rule.package == package.name) else {
            problems.push(format!(
                "{} has no rule: add one to xtask/src/layers.rs",
                package.name
            ));
            continue;
        };
        for dependency in &package.dependencies {
            if !is_allowed(rule, dependency) {
                problems.push(format!(
                    "{} may not depend on {}: see xtask/src/layers.rs",
                    package.name, dependency.name
                ));
            }
        }
    }
    problems
}

fn is_allowed(rule: &Rule, dependency: &Dependency) -> bool {
    let name = dependency.name.as_str();
    if dependency.path.is_some() {
        return rule.workspace.contains(&name);
    }
    match rule.external {
        External::Any => true,
        External::Portable(allowed) => {
            dependency.kind.as_deref() == Some("dev") || allowed.contains(&name)
        }
    }
}

fn inherits_lints(manifest: &str) -> Result<bool, toml::de::Error> {
    let manifest: toml::Table = toml::from_str(manifest)?;
    Ok(manifest
        .get("lints")
        .and_then(|lints| lints.get("workspace"))
        .and_then(toml::Value::as_bool)
        .unwrap_or(false))
}

#[cfg(test)]
mod tests {
    use super::{Dependency, Package, dependency_problems, inherits_lints};

    const NONE: [&str; 0] = [];

    fn workspace(name: &str) -> Dependency {
        Dependency {
            name: name.to_owned(),
            kind: None,
            path: Some(name.into()),
        }
    }

    fn external(name: &str, kind: Option<&str>) -> Dependency {
        Dependency {
            name: name.to_owned(),
            kind: kind.map(str::to_owned),
            path: None,
        }
    }

    fn problems(package: &str, dependency: Dependency) -> Vec<String> {
        dependency_problems(&[Package {
            name: package.to_owned(),
            manifest_path: "Cargo.toml".into(),
            dependencies: vec![dependency],
        }])
    }

    #[test]
    fn a_module_may_use_the_core() {
        let problems = problems("agentos-tracking", workspace("agentos-core"));

        assert_eq!(problems, NONE);
    }

    #[test]
    fn a_module_may_not_use_another_module() {
        let problems = problems("agentos-tracking", workspace("agentos-docs"));

        assert_eq!(
            problems,
            ["agentos-tracking may not depend on agentos-docs: see xtask/src/layers.rs"]
        );
    }

    #[test]
    fn a_plugin_may_not_use_the_core() {
        let problems = problems("agentos-plugin-github", workspace("agentos-core"));

        assert_eq!(problems.len(), 1, "{problems:?}");
    }

    #[test]
    fn a_portable_crate_may_use_an_outside_crate_only_in_tests() {
        assert_eq!(problems("agentos-core", external("tokio", None)).len(), 1);
        assert_eq!(
            problems("agentos-core", external("tokio", Some("build"))).len(),
            1
        );
        assert_eq!(
            problems("agentos-core", external("tokio", Some("dev"))),
            NONE
        );
    }

    #[test]
    fn a_crate_without_a_rule_is_a_problem() {
        let problems = problems("agentos-new", workspace("agentos-core"));

        assert_eq!(
            problems,
            ["agentos-new has no rule: add one to xtask/src/layers.rs"]
        );
    }

    #[test]
    fn lints_count_only_when_inherited() {
        assert!(inherits_lints("[lints]\nworkspace = true").unwrap());
        assert!(!inherits_lints("[lints.rust]\nunsafe_code = \"allow\"").unwrap());
        assert!(!inherits_lints("[package]\nname = \"x\"").unwrap());
    }
}
