//! Traceability: every requirement ID in docs/requirements.md is named by at least one test (`// F-1`),
//! listed with a manual check in docs/traceability.md, or deferred there (its "## Deferred" table).
//! Fails naming the uncovered IDs, and the deferred IDs a test already names.

use std::fs;
use std::path::{Path, PathBuf};

/// IDs like `F-1` that start a markdown table row: `| F-1 | ...`.
fn table_ids(markdown: &str) -> Vec<String> {
    markdown
        .lines()
        .filter_map(|line| line.strip_prefix("| ")?.split(" |").next())
        .filter(|cell| {
            let mut parts = cell.splitn(2, '-');
            let (kind, number) = (parts.next().unwrap_or(""), parts.next().unwrap_or(""));
            kind.len() == 1
                && kind.chars().all(|c| c.is_ascii_uppercase())
                && !number.is_empty()
                && number.chars().all(|c| c.is_ascii_digit())
        })
        .map(str::to_owned)
        .collect()
}

/// Every `.rs` file under `dir`, recursively.
fn rust_files(dir: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    for entry in fs::read_dir(dir).unwrap().map(Result::unwrap) {
        let path = entry.path();
        if path.is_dir() {
            files.extend(rust_files(&path));
        } else if path.extension().is_some_and(|e| e == "rs") {
            files.push(path);
        }
    }
    files
}

/// True if `id` appears in `text` as a whole word (`F-1` but not `F-10`).
fn names(text: &str, id: &str) -> bool {
    text.match_indices(id).any(|(at, _)| {
        let before = text[..at].chars().next_back();
        let after = text[at + id.len()..].chars().next();
        !before.is_some_and(|c| c.is_ascii_alphanumeric() || c == '-')
            && !after.is_some_and(|c| c.is_ascii_alphanumeric())
    })
}

/// (IDs with no test, manual check or deferral; deferred IDs that `code` already names).
fn coverage_gaps(ids: &[String], code: &str, traceability: &str) -> (Vec<String>, Vec<String>) {
    let (manual_part, deferred_part) = traceability
        .split_once("\n## Deferred")
        .unwrap_or((traceability, ""));
    let (manual, deferred) = (table_ids(manual_part), table_ids(deferred_part));
    let missing = ids
        .iter()
        .filter(|id| !names(code, id) && !manual.contains(id) && !deferred.contains(id))
        .cloned()
        .collect();
    let stale = ids
        .iter()
        .filter(|id| names(code, id) && deferred.contains(id))
        .cloned()
        .collect();
    (missing, stale)
}

#[test]
fn every_requirement_has_a_test_or_manual_check() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let requirements = table_ids(&fs::read_to_string(root.join("docs/requirements.md")).unwrap());
    assert!(
        !requirements.is_empty(),
        "no requirement IDs in docs/requirements.md; table format changed?"
    );
    let traceability = fs::read_to_string(root.join("docs/traceability.md")).unwrap();
    let mut sources = rust_files(&root.join("src"));
    sources.extend(rust_files(&root.join("tests")));
    // This file names example IDs in its own tests; it is listed in traceability.md instead.
    sources.retain(|p| p.file_name().is_none_or(|n| n != "trace.rs"));
    let code: String = sources.iter().map(|p| fs::read_to_string(p).unwrap()).collect();
    let (missing, stale) = coverage_gaps(&requirements, &code, &traceability);
    assert!(
        missing.is_empty(),
        "requirements without a test or manual check: {missing:?}"
    );
    assert!(
        stale.is_empty(),
        "tested now, remove from Deferred (docs/traceability.md): {stale:?}"
    );
}

#[test]
fn deferred_requirements_count_as_covered_until_a_test_names_them() {
    let ids: Vec<String> = ["Z-1", "Z-2", "Z-3", "Z-4"].map(String::from).to_vec();
    let trace =
        "| Z-2 | manual |\n\n## Deferred\n\n| ID | Planned for | Why |\n|---|---|---|\n| Z-3 | P2 | x |\n";
    assert_eq!(
        coverage_gaps(&ids, "// Z-1: x", trace),
        (vec!["Z-4".to_owned()], vec![])
    );
    assert_eq!(
        coverage_gaps(&ids, "// Z-1, Z-3, Z-4", trace),
        (vec![], vec!["Z-3".to_owned()])
    );
}

#[test]
fn table_ids_and_names_match_whole_ids_only() {
    assert_eq!(
        table_ids("| F-1 | a |\n| ID | b |\n|---|\n| Q-12 | c |\n| FF-1 | d |"),
        ["F-1", "Q-12"]
    );
    assert!(names("// F-1: x", "F-1"));
    assert!(!names("// F-10", "F-1"));
    assert!(!names("XF-1", "F-1"));
}
