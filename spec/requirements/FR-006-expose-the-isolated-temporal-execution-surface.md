---
id: FR-006
title: "Expose the isolated temporal execution surface"
type: FR
relationships:
  - target: ix://agent-ix/filament-mltl/MRS-001
    type: implements
  - target: ix://agent-ix/tl-mltl/FR-043
    type: depends_on
---

# FR-006: Expose the isolated temporal execution surface

## Description

When an execution-only consumer depends on `filament-mltl`, the bridge SHALL
expose the selected `tl-syntax` graph and `tl-mltl` plan types through one
consistent dependency set without requiring or enabling Observation assessment,
report, correspondence, or Contract-IR mapping APIs.

## Inputs

- A consumer feature selection and the resolved `tl-syntax`/`tl-mltl`
  dependency cohort.
- Existing default-feature consumers of the assessment and correspondence
  APIs.

## Outputs

- One execution-only import surface exposing the upstream TL graph,
  prepared formula/subformula identities, immutable prepared plan,
  registry-scoped `PreparedProperty`, and per-binding carried execution-state
  types through a bridge-owned facade that preserves TL identities while
  hiding opt-in property-machine operations from the default feature set.
- Existing assessment, report, dispatch, and mapping APIs under their current
  default and feature behavior.

## Behavior

The execution-only surface SHALL expose one coherent bridge-owned facade over
the original TL types so consumers do not compile distinct TL identities with
the same public name. The facade SHALL preserve one registry-scoped immutable `PreparedProperty`
and its identity mappings across eligible FSL bindings, while exposing each
binding's `ExecutionState` separately. The bridge SHALL not collapse FSL
occurrence/provenance identities into TL equivalence labels. It SHALL not add a
dependency from a TL crate to Filament, FSL, or `filament-mltl`. Existing
Observation assessment and correspondence modules remain separately selectable
and their default behavior remains intact.

When Cargo feature unification causes an execution-only consumer to activate the
Observation assessment graph, the bridge SHALL isolate the execution surface in
a small package within this repository so the consumer can compile without
those assessment dependencies. The package SHALL not copy
TL or Observation source and SHALL leave the existing bridge as the single
Filament/TL pairing.

The execution-only package SHALL depend on the upstream TL crates with default
features disabled and SHALL forward only the features required by its selected
surface. Its default feature set SHALL NOT enable `tl-mltl/infinite-trace`.

A named `infinite-trace` feature SHALL forward that existing upstream opt-in
when a consumer explicitly selects it. Selecting it SHALL expose the original
upstream infinite-execution types and operations while leaving assessment
dependencies absent from the execution-only package. When a consumer includes
both the existing assessment bridge and the execution-only package, Cargo SHALL
resolve exactly one package identity per TL crate. The assessment bridge SHALL
NOT silently enable the execution-only package's infinite-trace feature.

## Acceptance Criteria

| ID | Criteria | Verification |
|---|---|---|
| FR-006-AC-1 | A minimal consumer compiles the execution-only surface and invokes the exact re-exported upstream prepare, advance, and resume operations using the original graph, identity, prepared property, execution-state, host-callback, `HostStop`, and `ExecutionUsage` types without importing an Observation assessment module. | Test |
| FR-006-AC-2 | The execution-only dependency graph does not enable Observation assessment, report, correspondence, or Contract-IR mapping dependencies through feature unification. | Test |
| FR-006-AC-3 | Existing default-feature assessment and correspondence consumers compile and retain their current public behavior. | Test |
| FR-006-AC-4 | The resolved consuming dependency graph contains exactly one Cargo package identity (name, version, and source) for each of `tl-syntax` and `tl-mltl`, including development dependencies. | Test |
| FR-006-AC-5 | An outside consumer can retain one registry-scoped immutable prepared property across multiple binding states, advance/resume each state independently, and preserve the original prepared identity mappings through the exact upstream reexports. | Test |
| FR-006-AC-6 | A mixed consumer using both the default assessment bridge and the execution-only package resolves exactly one Cargo package identity per TL crate, and use of the assessment bridge does not enable `tl-mltl/infinite-trace` on the execution-only package. | Test |
| FR-006-AC-7 | The execution-only package's default graph excludes assessment dependencies and `tl-mltl/infinite-trace`; selecting its named `infinite-trace` feature exposes the original upstream infinite-execution types and operations while still excluding assessment dependencies. | Test |

## Dependencies

The execution surface re-exports the prepared plan in
[`tl-mltl` FR-043](ix://agent-ix/tl-mltl/FR-043) and the graph in
[`tl-syntax` FR-292](ix://agent-ix/tl-syntax/FR-292). The default assessment
contracts remain [FR-001](./FR-001-admit-temporal-assessment-requests-and-results.md)
and [NFR-001](./NFR-001-governance-boundary.md).
