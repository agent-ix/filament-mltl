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
---
# FR-007: Compile and advance discrete property machines

## Description

Where the `automata` feature is selected, `filament-mltl` SHALL expose a
property-machine producer for the admitted discrete prepared property. The
producer SHALL implement its transition and acceptance semantics from the
admitted profile equations. The producer SHALL leave model transitions,
product search, evidence and verdict settlement with the caller.

## Inputs

- The original registry-scoped `PreparedProperty`, including its checked
  profile, root, ordered occurrences, atom equivalence and typed extent.
- An eligible machine class and binding with its original activation,
  count rule and end mode. Dynamic predicate and capture values belong to
  the host's bound use.
- An ordered valuation of the current position and the original count
  marker for each advance. Origin, cutoff, closure and loop-closing edges
  are explicit inputs.
- Caller-owned work, cancellation and fallible storage limits.

## Outputs

- Immutable machine structure from `compile` and distinct bound machine
  state from `initial`.
- Deterministically ordered `successors` with typed structural state views
  and transition marks under one machine owner.
- `acceptance` with the original notion of first rejecting prefix for
  safety, or ordered generalized Büchi membership for liveness.
- The original typed refusal or host stop when the proposed work cannot be
  completed.

## Behavior

### Ownership and order

The producer SHALL compile the prepared property once for eligible bound
uses with the same admitted machine semantics. Each use SHALL retain its
own state, activation, position, residual obligations, past memory, and
numbering. Immutable structure may be shared. Distinct occurrences,
bindings and captures SHALL preserve their original identities where
they affect a read, a state, a witness or accounting.

The producer SHALL expose the structural state components needed by the
host's canonical state encoding, including signed checked occurrence
obligations, shifts, counters and offsets, safety subsets, Büchi membership
and past state. It SHALL number reached states locally in deterministic
first-reach order. It SHALL use the admitted occurrence and operand order
to construct stable transition and mark order. FSL SHALL retain its
canonical model-successor order, parent selection and evidence order.
Changing materialization order SHALL leave the host's structural state
identity unchanged.

### Profile equations

Let a position be a visit in the admitted sequence. Its distance from an
anchor is the sum of count markers on the intervening edges. Count the
closing edge when traversing a loop. The producer SHALL read every required
position, including when its distance is unchanged. At a closed synthetic
position its atom is false and no host predicate is invoked. An open end or
history cutoff gains no false cells. The host SHALL read every required
atom in original clause order, even when a guard could decide earlier.
Typed refusal, undefinedness and missing premises SHALL retain their
original order.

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
A lower shift advances the remaining lower distance on counted edges
only. A finite upper endpoint advances the remaining upper distance
under the same rule. Positions at the upper distance remain eligible
through uncounted advances. A counted advance beyond the upper distance
closes the window. For once, historically, since and triggered, take
the eligible past positions in reverse visit order and apply the same
existential, universal, guarded-witness and dual equations, respectively.
Past state SHALL update in chronological visit order at every letter.
Age and distance buckets shift only on counted edges. Closed bounded
past uses the profile's pre-origin interpretation. Open-ended past uses
real history up to the authoritative origin.

### Guarded transitions and acceptance

For each reached signed obligation set, derive guarded alternatives lazily.
A disjunction offers either branch. A conjunction combines compatible
guards and their continuation obligations. A contradictory Boolean
conjunction offers no alternative. A guard is a disjunction of ordered
conjunctions of signed atom tests with the original 64-atom machine
ceiling. Guard expansion and combination SHALL remain subject to the
caller's bounds. An inactive alternative SHALL contribute no successor.
Overlapping active guards SHALL contribute every distinct valid
continuation and mark combination in stable order. Sharing requires the
same typed continuation, marks and relevant source and accounting facts.

For an existential future obligation, once the lower distance is reached,
offer immediate satisfaction by the right operand or carry subject to its
guard and remaining window. Before the lower distance, carry the shift.
Apply the universal dual to release and always. An infinite carry of an
unmet least-fixed-point obligation SHALL fail acceptance even if an
uncounted cycle freezes a finite counter. Greatest-fixed-point obligations
retain their dual interpretation on that cycle.

For a qualified safety machine, advance the viable subset of property
alternatives under each prefix. A remaining alternative is viable if it
admits an accepting continuation under the profile, independent of any
particular host model. The first prefix with no viable alternative is the
first rejecting prefix. A bounded finite monitor applies the profile's
closure rule when the host ends the word. For negated liveness, expose a
generalized Büchi mark for each required recurrence in stable occurrence
order. Along an infinite run
each required mark must occur infinitely often. A mark records that its
least-fixed-point demand is absent or discharged, never that time merely
passed. FSL owns the search for a repeatable accepting run and applies
transition fairness separately. A finite syntactic bound alone SHALL NOT
discard non-progress acceptance on an admitted uncounted loop.

### Admission, bounds and host authority

The producer SHALL preserve the machine's existing `PastOverFuture`
refusal, even where the direct word evaluator admits the formula. The
bounded-lasso rule remains a refusal except for the existing checked
protocol lasso whose whole loop, including the closing edge, has zero
count. This exception preserves host scheduler fairness and the original
non-progress result. The producer SHALL leave observed lassos and
ordinary model lassos under a bounded profile refused.

The host SHALL select terminal completion. An ordinary bounded terminal
execution follows finite closure. An infinite execution follows its
admitted terminal-stutter rule, with the host's original count and
fairness treatment. The host SHALL preserve separate deadlock-freedom
evidence and shall not synthesize a terminal transition to repair a
refusal. For a host transition-fairness target, weak fairness requires
taken somewhere or disabled somewhere on the loop, and strong fairness
requires taken somewhere or never enabled on the loop. Whole applies
that rule once to the target, each applies it to the admitted individual
targets. A missing enabledness premise SHALL retain its typed refusal.
These predicates are separate from temporal recurrence marks.

Before growth or insertion, the producer SHALL poll and account under
the original limits, including formula work, guard expansion, storage
and newly reached machine states. A duplicate state SHALL keep its
previous number. A denied operation SHALL retain the original first
cause and committed usage, with no new state, transition or mark
published by the refused insertion. The machine SHALL NOT add hidden
default limits or convert stops into deadlock, rejection or incomplete
successors.

## Acceptance Criteria

| ID | Criteria | Verification |
| --- | --- | --- |
| FR-007-AC-1 | A consumer compiles one admitted property and advances it across two bindings with different captures and values. Their state views, occurrence mappings and acceptance remain exact, and foreign state handles are refused. | Test |
| FR-007-AC-2 | The accepted languages and shortest rejecting prefixes agree with independent direct profile equations on the finite, lasso, past and counted controls. The profile-specific refusals and 64-atom boundary remain exact. | Test |
| FR-007-AC-3 | Stable ordered successors and acceptance equal the independent small-product enumeration for all prescribed guard, stutter, non-progress, missing-premise and weak/strong whole/each controls. Changed acceptance and omitted or extra successors are detected. | Test |
| FR-007-AC-4 | With each applicable bound below, at and above exact fit, and cancellation at a named visit, the first stop, typed fields, committed usage and visible prefix equal the original route. | Test |
| FR-007-AC-5 | The model, protocol, refinement, hyper, statistical and probability client controls agree with the original route on result, first witness, canonical evidence bytes and independent replay. Reports distinguish construction time and size, model states, product states and checking cost. | Test |
| FR-007-AC-6 | An outside consumer verifies default, automata-only, progression-only and combined isolation, with upstream infinite-trace independently selectable. The dependency graph retains one package identity per TL crate and no implicit solver, runtime, reverse dependency or assessment dependency in an execution-only build. | Test |

## Dependencies

[ADR-003](../decisions/ADR-003-keep-discrete-property-machines-in-the-agpl-bridge.md)
records placement. The matched qualification is
[TC-001](../test-cases/TC-001-qualify-discrete-property-machines.md).
