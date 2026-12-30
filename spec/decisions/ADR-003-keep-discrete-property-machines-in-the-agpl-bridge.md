---
id: ADR-003
title: "Bind Apache TL property machines in the AGPL bridge"
type: ADR
relationships:
  - target: ix://agent-ix/filament-mltl/ADR-001
    type: relates_to
  - target: ix://agent-ix/filament-spec-language/FR-1097
    type: depends_on
  - target: ix://agent-ix/filament-mltl/FR-007
    type: realizes_requirement
---
# ADR-003: Bind Apache TL property machines in the AGPL bridge

## Status

This record specifies the [TL-459](https://linear.app/agent-ix/issue/TL-459)
host boundary. It retains the AGPL host integration selected in TL-460 and
assigns executable discrete semantics to the Apache-licensed TL layer.
The bridge integrates TL temporal state with the shared C5 product contract;
the contract defines the common product identity and ordered emission boundary.

## Context

Several FSL consumers interpret the same discrete property operators over
different subjects. A property machine needs admitted formula structure and
ordered Boolean observations with a count rule. It does not need package
authority, a model successor function or a certificate. Sharing an immutable
machine avoids building it for each binding. Each binding still needs its
own valuation, captures and product state.

## Decision

Apache TL owns the property-machine descriptions and the shared reduction
for carrying and advancing supported property classes. TL determines the
ordered atom reads, temporal state and distance operations, obligations,
acceptance and unknown propagation. QSL owns the non-default `automata` feature in the AGPL
bridge. It binds the original prepared property and host inputs to the
released TL interface specified by the upstream work for TL-459. The
equations in [FR-007](../requirements/FR-007-compile-discrete-property-machines.md)
remain the compatibility reference for the bridge.

The bridge obtains one immutable machine description from TL for compatible bindings
and exposes the corresponding initial state, ordered successors,
acceptance marks and structural views. Dynamic state belongs to one
bound use. Equivalent subformula sharing needs admitted equivalence
information. A local reached-state number is an enumeration index
scoped to its owner. TL depends on no bridge or Filament types. The
implementation derives from the requirements and independent reference
observations. This decision authorizes no source or fixture transfer.

FSL supplies exact predicate rows, activation and capture vectors, counted
edge markers and admitted end handling. It also owns canonical model and
property keys, enabled and taken operations, transition fairness, product
search and settlement. The bridge lends TL's temporal recurrence marks.
FSL derives the separate TP-4 `on each` activation set from the active
phase and maps signed property occurrences to canonical evidence indices.
The independent checker reconstructs the subject, applicable premises,
successors and both acceptance contributions from original checked inputs
and rechecks the original evidence.

## Consequences

The opt-in feature follows [FR-006](../requirements/FR-006-expose-the-isolated-temporal-execution-surface.md).
An automata-only execution consumer compiles without Observation assessment
or progression. The existing default assessment behavior remains intact.
Any required TL public-port change releases before the bridge can consume
it. The bridge releases before an FSL consumer switches. Qualification uses
the unchanged canonical evidence and independently reconstructs it.
QSL-5085 owns compact fair product exploration. QSL-5066 owns production
adoption, generated-source behavior, disconnected-provider controls and
retirement of replaced code. Generated backends use the supported TL
property-machine operations. They may specialize layout and vector width
while retaining TL temporal semantics.

## Alternatives Considered

- Put Filament binding, scheduling and projection in upstream TL. Those
  responsibilities need the original host authority and remain in the
  bridge or FSL.
- Move FSL product search into the bridge. That would transfer subject,
  scheduling and evidence authority beyond the property-machine boundary.
- Maintain a production machine per consumer. That would require each
  consumer to reproduce the same equations, limits and ordering.
