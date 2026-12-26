//! The rules for `openspec/` that OpenSpec doesn't check itself: every pull
//! request carries a change, and every change accounts for its architecture
//! decision records (ADRs).

use std::collections::BTreeMap;
use std::env;
use std::error::Error;
use std::fs;
use std::io::ErrorKind;
use std::path::Path;
use std::process::Command;

const CHANGES: &str = "openspec/changes";
const ARCHIVE: &str = "openspec/changes/archive";
const ACCEPTED_ADRS: &str = "openspec/adrs";

const ADR_SECTIONS: [&str; 4] = [
    "## Context",
    "## Decision",
    "## Options considered",
    "## Consequences",
];

/// ADR text by slug, which is the file name without `.md`.
type Adrs = BTreeMap<String, String>;

/// One folder in `openspec/changes/` or its archive.
struct Change {
    path: String,
    archived: bool,
    proposal: Option<String>,
    adrs: Adrs,
}

/// Checks the branch and everything in `openspec/`, and returns the problems.
pub(crate) fn check(root: &Path) -> Result<Vec<String>, Box<dyn Error>> {
    let base = base_commit(root)?;
    let touched = touched_files(root, &base, &[])?;
    let present = touched_files(root, &base, &["--diff-filter=d"])?;
    let mut problems: Vec<String> = missing_change(&touched, &present).into_iter().collect();

    let accepted = read_adrs(&root.join(ACCEPTED_ADRS))?;
    for (slug, text) in &accepted {
        let path = format!("{ACCEPTED_ADRS}/{slug}.md");
        problems.extend(adr_problems(
            &path,
            slug,
            text,
            &["Accepted", "Superseded by ["],
        ));
    }
    for change in read_changes(root)? {
        problems.extend(change_problems(&change, &accepted));
    }
    Ok(problems)
}

/// The commit that the branch is compared with.
///
/// CI sets `CHECK_BASE` for a pull request, because its checkout has no
/// `origin/main`. On `main` itself the two are the same commit, so there is
/// nothing to compare.
fn base_commit(root: &Path) -> Result<String, Box<dyn Error>> {
    if let Some(base) = env::var("CHECK_BASE").ok().filter(|base| !base.is_empty()) {
        return Ok(base);
    }
    git(root, &["merge-base", "origin/main", "HEAD"])
        .map(|commit| commit.trim().to_owned())
        .map_err(|error| {
            format!("Can't find where this branch left main. Try `git fetch origin main`. {error}")
                .into()
        })
}

/// The files that differ from `base`, including work that isn't committed yet.
fn touched_files(root: &Path, base: &str, options: &[&str]) -> Result<Vec<String>, Box<dyn Error>> {
    let mut diff = vec!["diff", "--name-only", "--no-renames", "-z"];
    diff.extend(options);
    diff.extend([base, "--"]);
    let tracked = git(root, &diff)?;
    let untracked = git(root, &["ls-files", "--others", "--exclude-standard", "-z"])?;
    Ok(tracked
        .split('\0')
        .chain(untracked.split('\0'))
        .filter(|path| !path.is_empty())
        .map(str::to_owned)
        .collect())
}

fn git(root: &Path, arguments: &[&str]) -> Result<String, Box<dyn Error>> {
    let output = Command::new("git")
        .args(arguments)
        .current_dir(root)
        .output()?;
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).into());
    }
    Ok(String::from_utf8(output.stdout)?)
}

/// Applies the rule that every pull request carries a change.
///
/// `present` leaves out deleted files, so deleting someone else's change doesn't
/// count. Dropping a change is still possible in a pull request that does
/// nothing else.
fn missing_change(touched: &[String], present: &[String]) -> Option<String> {
    let carries_change = present.iter().any(|path| is_in_change(path));
    let only_drops_changes = touched.iter().all(|path| is_in_change(path));
    if carries_change || only_drops_changes {
        return None;
    }
    Some(format!(
        "This branch has no OpenSpec change. Every pull request adds or updates one in {CHANGES}/: \
         see AGENTS.md"
    ))
}

/// Whether a path is a file inside a change's folder, active or archived.
fn is_in_change(path: &str) -> bool {
    Path::new(path)
        .strip_prefix(ARCHIVE)
        .or_else(|_| Path::new(path).strip_prefix(CHANGES))
        .is_ok_and(|rest| rest.components().count() > 1)
}

fn read_changes(root: &Path) -> Result<Vec<Change>, Box<dyn Error>> {
    let mut changes = Vec::new();
    for (parent, archived) in [(CHANGES, false), (ARCHIVE, true)] {
        for entry in fs::read_dir(root.join(parent))? {
            let entry = entry?;
            let path = format!("{parent}/{}", entry.file_name().to_string_lossy());
            if !entry.file_type()?.is_dir() || path == ARCHIVE {
                continue;
            }
            changes.push(Change {
                path,
                archived,
                proposal: read_if_present(&entry.path().join("proposal.md"))?,
                adrs: read_adrs(&entry.path().join("adrs"))?,
            });
        }
    }
    changes.sort_by(|left, right| left.path.cmp(&right.path));
    Ok(changes)
}

fn read_adrs(folder: &Path) -> Result<Adrs, Box<dyn Error>> {
    let mut adrs = Adrs::new();
    if !folder.exists() {
        return Ok(adrs);
    }
    for entry in fs::read_dir(folder)? {
        let path = entry?.path();
        let slug = path
            .file_name()
            .and_then(|name| name.to_str())
            .and_then(|name| name.strip_suffix(".md"))
            .ok_or_else(|| format!("{} is not a Markdown file", path.display()))?;
        adrs.insert(slug.to_owned(), fs::read_to_string(&path)?);
    }
    Ok(adrs)
}

fn read_if_present(path: &Path) -> Result<Option<String>, Box<dyn Error>> {
    match fs::read_to_string(path) {
        Ok(text) => Ok(Some(text)),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error.into()),
    }
}

/// Compares the decisions that a proposal lists with the ADRs that exist.
fn change_problems(change: &Change, accepted: &Adrs) -> Vec<String> {
    let path = &change.path;
    let Some(proposal) = &change.proposal else {
        return vec![format!("{path} has no proposal.md")];
    };
    let Some(listed) = listed_decisions(proposal) else {
        return vec![format!(
            "{path}/proposal.md must list its ADRs under `## Decisions`, or say `None: <reason>`"
        )];
    };

    let mut problems = Vec::new();
    let (expected, folder) = if change.archived {
        (accepted, ACCEPTED_ADRS.to_owned())
    } else {
        (&change.adrs, format!("{path}/adrs"))
    };
    for slug in &listed {
        if !expected.contains_key(*slug) {
            problems.push(format!(
                "{path}/proposal.md lists the ADR {slug}, but {folder}/{slug}.md does not exist"
            ));
        }
    }
    for (slug, text) in &change.adrs {
        let adr = format!("{path}/adrs/{slug}.md");
        if change.archived {
            problems.push(format!("{adr} must move to {ACCEPTED_ADRS}/"));
            continue;
        }
        if !listed.contains(&slug.as_str()) {
            problems.push(format!("{path}/proposal.md must list the ADR {slug}"));
        }
        problems.extend(adr_problems(&adr, slug, text, &["Proposed"]));
    }
    problems
}

/// The slugs under a proposal's `## Decisions`. The list is empty when the
/// section gives a reason for having none, and `None` when it says neither.
fn listed_decisions(proposal: &str) -> Option<Vec<&str>> {
    let section: Vec<&str> = proposal
        .lines()
        .skip_while(|line| line.trim_end() != "## Decisions")
        .skip(1)
        .take_while(|line| !line.starts_with("## "))
        .collect();
    let slugs: Vec<&str> = section
        .iter()
        .filter_map(|line| line.strip_prefix("- `")?.split_once('`'))
        .map(|(slug, _)| slug)
        .collect();
    let has_reason = section.iter().any(|line| {
        line.strip_prefix("None:")
            .is_some_and(|reason| !reason.trim().is_empty())
    });
    (has_reason || !slugs.is_empty()).then_some(slugs)
}

fn adr_problems(path: &str, slug: &str, text: &str, statuses: &[&str]) -> Vec<String> {
    let mut problems = Vec::new();
    let is_kebab_case = slug.split('-').all(|word| {
        !word.is_empty()
            && word
                .chars()
                .all(|letter| letter.is_ascii_lowercase() || letter.is_ascii_digit())
    });
    if !is_kebab_case {
        problems.push(format!("{path} must have a kebab-case name"));
    }
    let status = text
        .lines()
        .find_map(|line| line.strip_prefix("- **Status:** "));
    let has_status =
        status.is_some_and(|status| statuses.iter().any(|allowed| status.starts_with(allowed)));
    if !has_status {
        let allowed = statuses.join("` or `");
        problems.push(format!(
            "{path} must have a `- **Status:**` line that starts with `{allowed}`"
        ));
    }
    for section in ADR_SECTIONS {
        if !text.lines().any(|line| line.trim_end() == section) {
            problems.push(format!("{path} must have the section `{section}`"));
        }
    }
    problems
}

#[cfg(test)]
mod tests {
    use super::{Adrs, Change, adr_problems, change_problems, listed_decisions, missing_change};

    const NONE: [&str; 0] = [];

    const ADR: &str = "# Use X\n\n- **Status:** Proposed\n\n## Context\n\n## Decision\n\n\
                       ## Options considered\n\n## Consequences\n";

    fn owned(texts: &[&str]) -> Vec<String> {
        texts.iter().map(|&text| text.to_owned()).collect()
    }

    fn adrs(slugs: &[&str]) -> Adrs {
        slugs
            .iter()
            .map(|&slug| (slug.to_owned(), ADR.to_owned()))
            .collect()
    }

    fn change(archived: bool, decisions: &str, slugs: &[&str]) -> Change {
        Change {
            path: "openspec/changes/add-x".to_owned(),
            archived,
            proposal: Some(format!(
                "# Proposal\n\n## Decisions\n\n{decisions}\n\n## Impact\n"
            )),
            adrs: adrs(slugs),
        }
    }

    #[test]
    fn a_branch_with_code_and_no_change_is_a_problem() {
        let code = owned(&["core/src/lib.rs", "openspec/config.yaml"]);

        assert!(missing_change(&code, &code).is_some());
    }

    #[test]
    fn a_branch_that_edits_an_active_or_archived_change_passes() {
        for change in [
            "openspec/changes/add-x/tasks.md",
            "openspec/changes/archive/2026-01-02-add-x/proposal.md",
        ] {
            let files = owned(&["core/src/lib.rs", change]);

            assert_eq!(missing_change(&files, &files), None);
        }
    }

    #[test]
    fn a_file_beside_the_changes_is_not_a_change() {
        for file in [
            "openspec/changes/notes.md",
            "openspec/changes/archive/.gitkeep",
        ] {
            let files = owned(&["core/src/lib.rs", file]);

            assert!(missing_change(&files, &files).is_some(), "{file}");
        }
    }

    #[test]
    fn deleting_a_change_counts_only_when_nothing_else_is_touched() {
        let change = "openspec/changes/add-x/proposal.md";
        let code = "core/src/lib.rs";

        assert_eq!(missing_change(&owned(&[change]), &[]), None);
        assert!(missing_change(&owned(&[code, change]), &owned(&[code])).is_some());
    }

    #[test]
    fn a_branch_with_no_differences_passes() {
        assert_eq!(missing_change(&[], &[]), None);
    }

    #[test]
    fn decisions_are_a_list_or_a_reason() {
        let decisions = |section: &str| {
            let proposal = format!("## Decisions\n{section}\n## Impact\n- `other`: x\n");
            listed_decisions(&proposal).map(|slugs| owned(&slugs))
        };

        assert_eq!(
            decisions("- `use-x`: why\n- `use-y`: why"),
            Some(owned(&["use-x", "use-y"]))
        );
        assert_eq!(decisions("None: it only fixes a typo"), Some(Vec::new()));
        assert_eq!(decisions("None:"), None);
        assert_eq!(decisions(""), None);
        assert_eq!(listed_decisions("# Proposal"), None);
    }

    #[test]
    fn an_active_change_keeps_its_list_and_its_adrs_in_step() {
        let problems = |decisions: &str, slugs: &[&str]| {
            change_problems(&change(false, decisions, slugs), &Adrs::new())
        };

        assert_eq!(problems("- `use-x`: why", &["use-x"]), NONE);
        assert_eq!(problems("- `use-x`: why", &[]).len(), 1);
        assert_eq!(problems("None: a typo", &["use-x"]).len(), 1);
    }

    #[test]
    fn archiving_a_change_moves_its_adrs() {
        let archived = change(true, "- `use-x`: why", &[]);
        assert_eq!(change_problems(&archived, &adrs(&["use-x"])), NONE);

        let left_behind = change(true, "- `use-x`: why", &["use-x"]);
        assert_eq!(change_problems(&left_behind, &Adrs::new()).len(), 2);
    }

    #[test]
    fn a_change_without_a_proposal_is_a_problem() {
        let mut change = change(false, "None: a typo", &[]);
        change.proposal = None;

        assert_eq!(
            change_problems(&change, &Adrs::new()),
            ["openspec/changes/add-x has no proposal.md"]
        );
    }

    #[test]
    fn an_adr_needs_its_name_status_and_sections() {
        assert_eq!(adr_problems("a.md", "use-x", ADR, &["Proposed"]), NONE);
        assert_eq!(adr_problems("a.md", "Use_X", ADR, &["Proposed"]).len(), 1);
        assert_eq!(adr_problems("a.md", "use-x", ADR, &["Accepted"]).len(), 1);
        assert_eq!(adr_problems("a.md", "use-x", "", &["Accepted"]).len(), 5);
    }
}
