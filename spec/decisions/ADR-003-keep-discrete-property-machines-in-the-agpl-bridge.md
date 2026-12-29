---
id: ADR-003
title: "Keep discrete property machines in the AGPL bridge"
type: ADR
relationships:
  - target: ix://agent-ix/filament-mltl/ADR-001
    type: relates_to
  - target: ix://agent-ix/tl-mltl/ADR-004
    type: depends_on
  - target: ix://agent-ix/filament-mltl/FR-007
    type: realizes_requirement
---
# ADR-003: Keep discrete property machines in the AGPL bridge

## Status

The placement is accepted in [TL-460](https://linear.app/agent-ix/issue/TL-460).
This record specifies the design for [TL-459](https://linear.app/agent-ix/issue/TL-459).
The acceptance criteria describe work to qualify before deployment.

## Context

Several FSL consumers interpret the same discrete property operators over
different subjects. A property machine needs admitted formula structure and
ordered Boolean observations with a count rule. It does not need package
authority, a model successor function or a certificate. Sharing an immutable
machine avoids building it for each binding. Each binding still needs its
own valuation, captures and product state.

## Decision

QSL owns the original implementation of the non-default `automata` feature
in the AGPL-3.0-or-later `filament-mltl` package. TL reviews compatibility
with its public execution ports. Derive the machines from the profile
equations in [FR-007](../requirements/FR-007-compile-discrete-property-machines.md).
Use existing requirements and independent reference observations. This
decision authorizes no source or fixture transfer. TL word evaluation stays
in the permissively licensed upstream packages, which take no dependency
on this bridge.

The module compiles once from the admitted prepared property and exposes
initial states, ordered successors, acceptance marks and structural state
views. Formula structure is immutable, and dynamic machine state belongs
to one bound use. Equivalent subformula sharing needs the admitted
equivalence information. A local reached-state number is an enumeration
index, never a semantic identity or a reference across owners.

FSL supplies exact predicate rows, activation and capture vectors, counted
edge markers and admitted end handling. It also owns canonical model and
property keys, enabled and taken operations, transition fairness, product
search and settlement. The bridge supplies temporal recurrence marks only.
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
QSL-5085 owns compact fair product exploration. QSL-5066 owns the production
switch and retirement of replaced code.

## Alternatives Considered

- Put automata in a permissive upstream TL package. The accepted TL-460
  placement keeps this specialist algorithm in the AGPL bridge.
- Move FSL product search into the bridge. That would transfer subject,
  scheduling and evidence authority beyond the property-machine boundary.
- Maintain a production machine per consumer. That would require each
  consumer to reproduce the same equations, limits and ordering.
