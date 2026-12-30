---
id: FR-007
title: "Compile and advance discrete property machines"
type: FR
relationships:
  - target: ix://agent-ix/filament-mltl/MRS-001
    type: implements
  - target: ix://agent-ix/filament-mltl/FR-006
    type: depends_on
  - target: ix://agent-ix/tl-mltl/FR-043
    type: depends_on
  - target: ix://agent-ix/filament-spec-language/FR-1097
    type: depends_on
---
# FR-007: Compile and advance discrete property machines

## Description

Where the `automata` feature is selected, `filament-mltl` SHALL bind the
admitted discrete prepared property to the shared C5 temporal product
mechanism. TL SHALL supply temporal product state, ordered transition
semantics and property acceptance through its owner surface; the bridge SHALL
compose that state with the shared product row and preserve ordered initial
and successor emission. The caller retains model transitions, product search,
evidence and verdict settlement.

The bridge SHALL admit each property class, distance mode, activation mode,
end mode and binding only when both TL and the shared C5 product contract
define their complete state identity and transition behavior. A missing or
unsupported admission SHALL return a typed refusal before host reads or
publication. The equations and test vectors below define the semantic
qualification set; they are examples for the general product mechanism, not a
separate unary selector path.

## Inputs

- The original registry-scoped `PreparedProperty`, including its checked
  profile, root, ordered occurrences, atom equivalence and typed extent.
- The immutable compiled `TemporalProgram` and TL-owned
  `TemporalBindingContext`, containing origin, extent, cutoff, activation
  context and temporal distance mode. Binding/capture identity remains with
  the product consumer.
- A complete TL `TemporalObservation` for one position, including progress,
  count marker, activity, ordered atom cells, and explicit closure or loop
  edge semantics. It carries no FSL model-row or product identity.
- Caller-owned work, cancellation and fallible storage limits.

## Outputs

- An immutable compiled `TemporalProgram` with distinct semantic state
  values for each binding.
- Ordered zero-or-more initial states and successor states with deterministic
  transition marks, produced by `initial` and `advance` respectively.
- `acceptance` obligations and marks for safety and generalized Büchi
  consumers; TL does not search products, schedule fairness, or own witnesses.
- The original typed refusal or host stop when the proposed work cannot be
  completed.

## Behavior

### Ownership and order

The bridge SHALL compile one immutable TL program from the complete admitted
prepared property. It SHALL share that program across compatible bindings and
expose TL's semantic `initial` and `advance` operations behind the
`automata` feature. Each call SHALL receive one complete TL binding context
and observation. Each returned state belongs to one binding and activation
lane; product and activation identity remain with the consumer.

TL SHALL return ordered zero-or-more semantic states and deterministic marks.
The bridge SHALL preserve this order and expose the opaque TL state without
reconstructing shifts, counters, safety subsets, Büchi membership or past
memory. Distinct property, binding and activation identities SHALL remain
distinct where they affect state or reads. C5 SHALL own row-plus-property
product identity, successor composition and emission; this bridge SHALL not
select a model row, infer a product cursor or assign a product identity.

### Profile compatibility

TL owns temporal equations and transition rules, including clock/state
operations, obligations, property marks and typed unknown-cell distinctions.
The bridge carries the original prepared property and exposes the TL API;
consumers construct the complete semantic observation from already admitted
inputs. Generated consumers use the same TL authority.

Let a position be a visit in the admitted sequence. In positional mode,
distance increments on every adjacent visit. In counted mode, distance
advances by each edge's original count bit. Both modes include the closing
edge when traversing a loop. The TL machine SHALL read every required
position, including when counted distance does not advance. Every observation
preserves unknown/conflicting atom cells without Boolean coercion. The
producer owns activation reads and synthetic terminal semantics and resolves
them before constructing the observation; the bridge performs no host reads.

Normalize to atoms and their negations through Boolean and temporal
duality. Preserve signed occurrence identity through normalization.
For anchor `i`, let `E` be its ordered future positions whose distance
lies in `[a,b]`. Use these equations, where `p(j)` is the checked operand
truth at position `j`.

| Operator | Truth at the anchor |
| --- | --- |
| `F[a,b] p` | Some `j` in `E` satisfies `p(j)`. |
| `G[a,b] p` | Every `j` in `E` satisfies `p(j)`. |
| `p U[a,b] q` | Some `j` in `E` satisfies `q(j)`, and every `k` in `E` before `j` satisfies `p(k)`. |
| `p R[a,b] q` | The negation of `(not p) U[a,b] (not q)`. |

An open upper endpoint omits the upper comparison.
A lower shift and finite upper endpoint advance remaining distances
under the original distance mode. In counted mode, positions at the upper
distance remain eligible through uncounted advances. An advance beyond the
upper distance closes the window. For once, historically, since and triggered, take
the eligible past positions in reverse visit order and apply the same
existential, universal, guarded-witness and dual equations, respectively.
Past state SHALL update in chronological visit order at every letter.
Age and distance buckets shift under the same original mode. Closed bounded
past uses the profile's pre-origin interpretation. Open-ended past uses
real history up to the authoritative origin.

### Progression and acceptance

The bridge SHALL expose the full general TL machine, not an operator-family
selector or a second residual implementation. `initial` and `advance` SHALL
return ordered zero-or-more semantic transitions, preserving every distinct
valid continuation and its deterministic marks. Each transition carries an
opaque binding-local TL state. Acceptance obligations and marks describe
property acceptance only; they SHALL NOT choose product runs, schedule
fairness or own witnesses. The downstream C5 consumer composes states with
rows, performs product search and evaluates acceptance over the resulting
product run.

### Admission, bounds and host authority

The bridge SHALL compile only an admitted prepared property. A missing or
unsupported producer binding SHALL receive a typed refusal before host reads
or state publication. The bridge SHALL pass through TL's typed position,
closure, property/state, mark, work and memory refusals without translating
them into rejection or incomplete successors. Caller-supplied limits govern
every transition; refusal SHALL leave the previous semantic state usable and
publish no partial transition.

## Acceptance Criteria

| ID | Criteria | Verification |
| --- | --- | --- |
| FR-007-AC-1 | One prepared property compiles to one immutable TL program that can be used with multiple independent binding contexts. Each binding progresses only its supplied state, and a foreign property/state or incompatible context produces TL's typed refusal before publication. | Test |
| FR-007-AC-2 | The feature-gated bridge exposes complete general TL initial/advance semantics for Boolean and temporal formulas, positional and counted distance, and explicit open, finite and loop closure without selecting an operator-family-specific machine. | Test |
| FR-007-AC-3 | The bridge preserves TL's complete ordered zero-or-more transition and mark sequence, including replay determinism and acceptance obligations, without assigning product-row identity or performing product search or fairness scheduling. | Test |
| FR-007-AC-4 | TL typed state, mark, work, memory, position and allocation refusals pass through the facade without partial publication; the previous state remains reusable. | Test |
| FR-007-AC-5 | An outside consumer verifies default and automata-feature isolation. The dependency graph retains one package identity per TL crate and has no implicit solver, runtime, reverse dependency or assessment dependency in an execution-only build. | Test |

## Dependencies

[ADR-003](../decisions/ADR-003-keep-discrete-property-machines-in-the-agpl-bridge.md)
records placement. The shared C5 product visitor contract in
[FSL FR-1097](ix://agent-ix/filament-spec-language/FR-1097) supplies ordered
product positions and emissions. TL FR-043 and FR-044 supply prepared
properties and anchor evaluation. Adoption evidence and production
route enforcement belong to QSL-5066. The matched qualification is
[TC-001](../test-cases/TC-001-qualify-discrete-property-machines.md).
