---
id: SR-027
title: "Dependency evidence for the TL-459 bridge qualification revision"
type: SpecReview
analysis: dependency
scope: "Cargo.toml, Cargo.lock, execution/src/discrete.rs, execution/src/lib.rs, execution/tests/prepared_property.rs"
review_set: subset
---

## Revision comparison

The bridge base resolves `tl-mltl` 0.4.1 from `9531e270` (the base
manifest's selected revision). Draft qualification selects `tl-mltl` 0.4.2
from `8bc5e025fd0d244a93735ffa6c51ea206be9247e`. This pin is for draft
qualification only; merging waits for the reviewed and released TL revision.

The upstream comparison changes 106 paths. Relevant bridge-facing additions
are in `src/discrete/temporal.rs`: `TemporalProgram`, `TemporalState`, and the
temporal binding, observation, transition, acceptance, mark, and typed error
types; general `initial`/`advance` operations; and root-specific initial and
acceptance methods. `TemporalState::same_repeatable_identity` is also exposed
for general past-free loop recurrence. Existing `PreparedPlan`,
`PreparedProperty`, and `ExecutionState` remain the exact upstream identities.
The bridge re-exports these identities and does not implement another machine.

The bridge references those items in `execution/src/discrete.rs`,
`execution/src/lib.rs`, and `execution/tests/prepared_property.rs`. Focused
bridge tests passed through central Linux ix-build on the selected revision:
`prepared_property` (2 passed) and `execution_type_identity` (1 passed),
request `ccd01757ed37944680bb26062b7034e4:r7184`; the execution and assessment
cohort tests passed (3 passed), request
`96ee786c91ffdc39b3e496eefd0397aa:r4255`; and the execution crate's all-target
automata compile check passed, request `ccd01757ed37944680bb26062b7034e4:r7185`.
The exhaustive temporal-equation tests remain owned by TL FR-114.

## Review status

Independent review and Quoin validation remain pending. This record does not
claim producer admission, C5 row/product composition, or product enumeration;
those remain with the FSL/QSL-5066 consumer.
