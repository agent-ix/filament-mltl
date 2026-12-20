//! Outside-consumer contract for the public request input (FR-001-AC-10).
//!
//! A generated crate declares the git tl-syntax, tl-mltl and
//! filament-observation dependencies itself and hands their types to
//! `filament_mltl::request`. It only compiles when those dependencies resolve to
//! the same packages filament-mltl uses.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use ix_trace_rs::trace;

const CONSUMER_MAIN: &str = r#"use filament_mltl::request::{ObservationInputs, RequestInput, TemporalInput};
use filament_observation::authority::{availability, clock, closure, completeness, progress};
use tl_mltl::past::history::ValidatedPositionHistory;
use tl_mltl::wire::ValidatedTrace;
use tl_syntax::{FormulaDocument, PropositionMapDocument};

pub fn observations<'a>(
    progress_view: &'a progress::View,
    closure_view: &'a closure::View,
    completeness_view: &'a completeness::View,
    availability_view: &'a availability::View,
) -> ObservationInputs<'a> {
    ObservationInputs {
        decision_scope_progress: progress_view,
        decision_scope_closure: closure_view,
        surrounding_execution_progress: progress_view,
        surrounding_execution_closure: closure_view,
        completeness: completeness_view,
        availability: availability_view,
    }
}

pub fn request<'a>(
    formula: &'a FormulaDocument,
    proposition_map: &'a PropositionMapDocument,
    temporal_input: TemporalInput<'a>,
    clock_view: &'a clock::View,
    observations: ObservationInputs<'a>,
) -> RequestInput<'a> {
    RequestInput {
        formula,
        proposition_map,
        input: temporal_input,
        clock: clock_view,
        subject_identity: "subject",
        correspondence_identity: "correspondence",
        anchor: 0,
        observations,
    }
}

pub fn future(trace: &ValidatedTrace) -> TemporalInput<'_> {
    TemporalInput::Future(trace)
}

pub fn past(history: &ValidatedPositionHistory) -> TemporalInput<'_> {
    TemporalInput::Past(history)
}
"#;

/// The consumer's git dependency lines, taken from filament-mltl's own manifest
/// so that the two always name the same packages.
fn git_dependencies(filament_mltl: &Path) -> String {
    let manifest = fs::read_to_string(filament_mltl.join("Cargo.toml")).expect("read manifest");
    ["tl-mltl", "filament-observation", "tl-syntax"]
        .map(|name| {
            manifest
                .lines()
                .find(|line| line.starts_with(&format!("{name} = ")))
                .unwrap_or_else(|| panic!("filament-mltl declares {name} on one line"))
        })
        .join("\n")
}

/// Whether a dependency line names a tag, a full 40-hex commit `rev` or a branch,
/// so that a consumer can name the same source.
fn names_a_source(line: &str) -> bool {
    let full_rev = line
        .split_once("rev = \"")
        .and_then(|(_, rest)| rest.split_once('"'))
        .is_some_and(|(rev, _)| rev.len() == 40 && rev.bytes().all(|b| b.is_ascii_hexdigit()));
    full_rev || line.contains("tag = \"") || line.contains("branch = \"")
}

fn consumer_manifest(filament_mltl: &Path, git_dependencies: &str) -> String {
    format!(
        r#"[package]
name = "outside-consumer"
version = "0.0.0"
edition = "2021"
publish = false

[workspace]

[lib]
path = "src/lib.rs"

[dependencies]
filament-mltl = {{ path = {path:?} }}
{git_dependencies}
"#,
        path = filament_mltl.display().to_string(),
    )
}

#[trace("FR-001-AC-10")]
#[test]
fn outside_consumer_passes_declared_revision_types_into_request_input() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let dependencies = git_dependencies(&root);
    for line in dependencies.lines() {
        assert!(
            names_a_source(line),
            "owner dependency is not declared by a tag, full commit rev or branch: {line}"
        );
    }
    let target_dir = std::env::var_os("CARGO_TARGET_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| root.join("target"));
    let consumer = target_dir.join("outside-consumer");
    fs::create_dir_all(consumer.join("src")).expect("create consumer src dir");
    fs::write(
        consumer.join("Cargo.toml"),
        consumer_manifest(&root, &dependencies),
    )
    .expect("write manifest");
    fs::write(consumer.join("src/lib.rs"), CONSUMER_MAIN).expect("write consumer source");
    // Resolve the consumer's git dependencies to the commits filament-mltl locked,
    // replacing any lock left by an earlier run.
    fs::copy(root.join("Cargo.lock"), consumer.join("Cargo.lock")).expect("copy Cargo.lock");

    let output = Command::new(env!("CARGO"))
        .args(["check", "--offline", "-j1", "--manifest-path"])
        .arg(consumer.join("Cargo.toml"))
        .env("CARGO_TARGET_DIR", consumer.join("target"))
        .output()
        .expect("spawn nested cargo");

    assert!(
        output.status.success(),
        "outside consumer failed to compile against RequestInput:\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
}
