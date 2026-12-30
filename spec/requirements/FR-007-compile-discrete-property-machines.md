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
  - target: ix://agent-ix/tl-mltl/FR-114
    type: depends_on
---
# FR-007: Compile and advance discrete property machines

## Description

Where the `automata` feature is selected, `filament-mltl` SHALL bind the
admitted discrete prepared property to Apache TL's property-machine
interface. The bridge SHALL use TL operations for the supported classes'
temporal transitions and property acceptance. The caller retains model
transitions, product search, evidence and verdict settlement.

The bridge SHALL select only a class admitted by both TL and bridge binding.
For the first [TL FR-114](ix://agent-ix/tl-mltl/FR-114) fragment, this means
positional, origin-anchored bounded unary future and the admitted open unary
safety class. Counted and lasso modes, each activation, and past or compound
formulas SHALL return a typed unsupported selector before any host read or
publication. The wider equations, transitions and qualification below apply
only after the corresponding class has both admissions.

## Inputs

- The original registry-scoped `PreparedProperty`, including its checked
  profile, root, ordered occurrences, atom equivalence and typed extent.
- The TL machine description and the original prepared property to which
  that description belongs.
- An eligible machine class and binding with its original activation,
  positional or counted distance mode and end mode. Dynamic predicate and capture values belong to
  the host's bound use.
- An ordered valuation of the current position and the original count
  marker for each advance. Origin, cutoff, closure and loop-closing edges
  are explicit inputs.
- Caller-owned work, cancellation and fallible storage limits.

## Outputs

- The immutable TL machine description and its structural view from `compile`, and
  distinct bound machine state from `initial`.
- Deterministically ordered `successors` with typed structural state views
  and transition marks under one machine owner.
- `acceptance` with the original notion of first rejecting prefix for
  safety, or ordered generalized Büchi membership for liveness.
- The original typed refusal or host stop when the proposed work cannot be
  completed.

## Behavior

### Ownership and order

The bridge SHALL obtain compilation from TL once for eligible bound uses
with the same admitted machine semantics. Before binding or executing,
the bridge SHALL check the original property, its owner and the supported
class through the TL interface. A foreign machine or unsupported class
SHALL retain its typed refusal before any atom read or state publication.
Each use SHALL retain its own state, activation, position, residual
obligations, past memory, and numbering. Immutable structure may be
shared. Distinct occurrences, bindings and captures SHALL preserve their
original identities where they affect a read, a state, a witness or
accounting.

TL SHALL derive signed occurrences and the ordered semantic successors
and property marks. The bridge SHALL preserve that order and expose TL's
structural state components, including shifts, counters and offsets,
safety subsets, Büchi membership and past state. The bridge may map a
reached state to its binding-local ordinal in first-reach order. FSL SHALL
retain canonical model-successor order, parent selection and evidence
order. Translating TL-issued identities to canonical evidence changes
neither the semantic successor stream nor TL's mark order. Changing
materialization order SHALL leave structural state identity unchanged.

### Profile compatibility

The equations and transition rules below constrain observable behavior
through the bridge. TL owns their execution, including ordered atom reads,
clock and state operations, obligations, property marks and keyed unknowns.
Bridge bindings carry the original identities and host inputs to those
operations. Generated consumers use the same TL authority.

Let a position be a visit in the admitted sequence. In positional mode,
distance increments on every adjacent visit. In counted mode, distance
advances by each edge's original count bit. Both modes include the closing
edge when traversing a loop. The TL machine SHALL read every required
position, including when its distance is unchanged. At a closed synthetic
position its atom is false and no host predicate is invoked. An open end or
history cutoff gains no false cells. For guarded `on each` in any checked
class, the host SHALL read the original activation condition for the
binding before the clause's atoms at every real activation position it
reads. If the condition is undefined, retain `UndefinedEvaluation` at the
activation locus. If the condition read stops or refuses, retain that
original cause before any clause-atom outcome at the same position. After
a defined condition, the host SHALL read every required atom in original
clause order, even when a guard could decide earlier. An infinite-trace
terminal stutter is a real activation position and reads the condition and
atoms on the last model state's letter. Bounded terminal false extension
reads no condition, creates no activation, and only advances existing
obligations, including when the original guard is constant true.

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
same typed continuation, marks and relevant source facts.

For an existential future obligation, once the lower distance is reached,
offer immediate satisfaction by the right operand or carry subject to its
guard and remaining window. Before the lower distance, carry the shift.
Apply the universal dual to release and always. An infinite carry of an
unmet least-fixed-point obligation SHALL fail acceptance even if an
uncounted cycle freezes a finite counter. Greatest-fixed-point obligations
retain their dual interpretation on that cycle.

Select the machine from the checked class and profile. TP-1, TP-3 and the
derived deadlock-freedom property use the viable-subset safety machine of
the property itself. TP-2 uses the deterministic bounded finite monitor
and its admitted terminal closure rule. TP-4 uses the generalized Büchi
machine for the negated property under infinite-trace. An incompatible
checked class and profile SHALL receive its original typed refusal.

The safety machine advances its viable subset under each prefix. A
remaining alternative is viable if it admits an accepting continuation
under the profile, independent of any particular host model. The first
prefix with no viable alternative is the first rejecting prefix.

For negated liveness, the bridge SHALL expose TL's property recurrence
identities, one per signed least-fixed-point occurrence admitted by the profile.
An unbounded `F` or `U` or a signed dual that normalizes to one
contributes a recurrence in the admitted liveness machine. An open-upper
ordinary `F` or `U` begins contributing membership once its lower shift
completes.
An ordinary bounded deadline owes no recurrence. A protocol finite
least-fixed-point obligation retains its recurrence even before its
lower shift, preserving non-progress detection on uncounted loops.
Greatest-fixed-point obligations owe no such set. The field for each
admitted occurrence identifies it by its signed checked path and
describes membership: an absent or discharged demand qualifies, and
undischarged carry does not. A pending ordinary lower shift supplies
no membership for that occurrence.

For guarded and unguarded TP-4 `on each`, FSL SHALL maintain the
waiting or active phase in the bound product context. On an eligible
activation, it SHALL retain the waiting continuation and allow active
continuations that select the violating activation and use its original
past and capture context. An unguarded activation uses the true guard.
An active continuation advances only the selected activation. FSL SHALL
derive a separate acceptance set `["activation"]` from exactly the active
states, with canonical index 0. FSL SHALL map the remaining signed
occurrence identities to acceptance indices in ascending order of their
complete canonical bytes, as in
[FSL FR-338](ix://agent-ix/filament-spec-language/FR-338). Local
machine or mark numbers SHALL NOT be used as evidence indices. An
origin TP-4 property uses its admitted recurrence sets, without an
`on each` activation set. The host evaluates generalized Büchi acceptance
over all required sets on a repeatable run. An infinitely waiting run
cannot satisfy the activation set. Transition fairness remains a
separate host condition.

### Admission, bounds and host authority

The bridge SHALL preserve the machine's existing `PastOverFuture`
refusal, even where the direct word evaluator admits the formula. The
bounded-lasso rule remains a refusal except for the existing checked
protocol lasso whose whole loop, including the closing edge, has zero
count. FSL supplies the generic eligibility from its original checked
admission under [FR-329](ix://agent-ix/filament-spec-language/FR-329).
The bridge lends it to TL with the bound property and loop, retaining
counted mode. TL checks that every loop edge contributes zero. The bridge
cannot infer eligibility from edge counts. This exception preserves host scheduler fairness and the original
non-progress result. The bridge SHALL leave observed lassos and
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

Each owner SHALL enforce its applicable route-local ceilings on growth and
insertion before publishing the affected state, transition or mark. A
duplicate state SHALL keep its previous number. A denied or interrupted
operation SHALL preserve the previous committed state and return its typed
cause. The machine SHALL NOT add hidden default limits or convert stops
into deadlock, rejection or incomplete successors.

## Acceptance Criteria

| ID | Criteria | Verification |
| --- | --- | --- |
| FR-007-AC-1 | One original admitted property yields one TL machine description for two compatible bindings with different captures and values. Each binding advances with its original state views, occurrences and acceptance. A separately admitted equal-property machine, foreign state handle or unsupported class produces the original typed refusal before a host read or state publication. | Test |
| FR-007-AC-2 | The checked class selects its prescribed safety, bounded or negated liveness machine. Languages and shortest rejecting prefixes agree with independent direct equations. The incompatible-profile refusals, activation-before-atom diagnostics, terminal activation boundary and 64-atom limit remain exact. | Test |
| FR-007-AC-3 | Stable ordered successors and acceptance equal the independent small-product enumeration. Guarded and unguarded TP-4 `on each` derive active-state-only membership at canonical index 0, and remaining sets retain signed occurrence identity and evidence order. Changed membership, reordered sets and omitted or extra successors are detected. | Test |
| FR-007-AC-4 | For the candidate route, exercise each applicable bound below, at and above exact fit, and inject cancellation. A refused or interrupted insertion retains its typed cause and committed state, publishes no new transition or mark, and never appears as a verdict. | Test |
| FR-007-AC-5 | The model, protocol, refinement, hyper, statistical and probability client controls agree with the original route on result, first witness, canonical evidence bytes and independent replay. Each candidate route's qualification identifies actual use of TL property transitions. Reports distinguish construction time and size, model states, product states and checking cost. Any new duplicate model expansion per property binding requires a semantic reason and a measured disposition. | Test |
| FR-007-AC-6 | An outside consumer verifies default, automata-only, progression-only and combined isolation, with upstream infinite-trace independently selectable. The dependency graph retains one package identity per TL crate and no implicit solver, runtime, reverse dependency or assessment dependency in an execution-only build. | Test |

## Dependencies

[ADR-003](../decisions/ADR-003-keep-discrete-property-machines-in-the-agpl-bridge.md)
records placement. [TL FR-114](ix://agent-ix/tl-mltl/FR-114) specifies the
first supported fragment on [TL FR-043](ix://agent-ix/tl-mltl/FR-043).
The remaining classes require upstream support and their own semantic
qualification before a bridge consumer can select them. Adoption evidence and production
route enforcement belong to QSL-5066. The matched qualification is
[TC-001](../test-cases/TC-001-qualify-discrete-property-machines.md).
