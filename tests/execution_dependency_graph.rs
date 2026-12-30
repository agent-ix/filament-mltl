use std::collections::BTreeSet;
use std::process::Command;

use ix_trace_rs::trace;

fn dependency_tree(selection: &[&str]) -> String {
    let output = Command::new(env!("CARGO"))
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .args([
            "tree",
            "--offline",
            "--locked",
            "--target",
            "all",
            "--edges",
            "normal,build,dev",
            "--prefix",
            "none",
            "--no-dedupe",
            "--format",
            "{p}|{f}",
        ])
        .args(selection)
        .output()
        .expect("run cargo tree");
    assert!(
        output.status.success(),
        "cargo tree failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).expect("cargo tree output is UTF-8")
}

fn packages<'tree>(tree: &'tree str, name: &str) -> BTreeSet<&'tree str> {
    tree.lines()
        .filter_map(|line| line.split_once('|'))
        .filter_map(|(description, _)| {
            (description.split_whitespace().next() == Some(name)).then_some(description)
        })
        .collect()
}

fn assert_one_tl_identity_each(tree: &str) {
    for name in ["tl-mltl", "tl-syntax"] {
        let identities = packages(tree, name);
        assert_eq!(identities.len(), 1, "expected one {name}: {identities:?}");
    }
}

fn infinite_trace_selected(tree: &str) -> bool {
    tree.lines()
        .filter_map(|line| line.split_once('|'))
        .any(|(description, features)| {
            description.split_whitespace().next() == Some("tl-mltl")
                && features
                    .split(',')
                    .any(|feature| feature == "infinite-trace")
        })
}

fn automata_selected(tree: &str) -> bool {
    tree.lines()
        .filter_map(|line| line.split_once('|'))
        .any(|(description, features)| {
            description.split_whitespace().next() == Some("filament-mltl-execution")
                && features.split(',').any(|feature| feature == "automata")
        })
}

#[trace("FR-006-AC-2", "FR-006-AC-4", "FR-006-AC-7")]
#[test]
fn isolated_execution_includes_only_one_tl_cohort_and_no_assessment() {
    for (features, automata, infinite) in [
        (&[][..], false, false),
        (&["--features", "infinite-trace"][..], false, true),
        (&["--features", "automata"][..], true, false),
        (&["--features", "automata,infinite-trace"][..], true, true),
    ] {
        let mut selection = vec!["-p", "filament-mltl-execution"];
        selection.extend_from_slice(features);
        let tree = dependency_tree(&selection);
        assert_one_tl_identity_each(&tree);
        for name in [
            "filament-mltl",
            "filament-observation",
            "filament-contract-ir",
        ] {
            assert!(
                packages(&tree, name).is_empty(),
                "execution included {name}"
            );
        }
        assert_eq!(infinite_trace_selected(&tree), infinite);
        assert_eq!(automata_selected(&tree), automata);
    }
}

#[trace("FR-006-AC-4", "FR-006-AC-6")]
#[test]
fn mixed_consumer_preserves_default_assessment_and_one_tl_cohort() {
    // The assessment package's dev-dependency makes this a mixed consumer.
    let tree = dependency_tree(&["-p", "filament-mltl"]);
    assert_eq!(packages(&tree, "filament-mltl-execution").len(), 1);
    assert_eq!(packages(&tree, "filament-observation").len(), 1);
    assert_one_tl_identity_each(&tree);
    assert!(!infinite_trace_selected(&tree));
}

#[test]
fn default_workspace_checks_cover_assessment_and_execution() {
    let tree = dependency_tree(&["--depth", "0"]);
    assert_eq!(packages(&tree, "filament-mltl").len(), 1);
    assert_eq!(packages(&tree, "filament-mltl-execution").len(), 1);
}
