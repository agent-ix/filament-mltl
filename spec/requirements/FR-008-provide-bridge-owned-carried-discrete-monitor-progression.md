---
id: FR-008
title: "Provide bridge-owned carried discrete monitor progression"
type: FR
relationships:
  - target: ix://agent-ix/filament-mltl/MRS-001
    type: implements
  - target: ix://agent-ix/tl-mltl/FR-043
    type: depends_on
  - target: ix://agent-ix/tl-mltl/FR-044
    type: depends_on
  - target: ix://agent-ix/filament-mltl/FR-006
    type: depends_on
  - target: ix://agent-ix/filament-mltl/FR-007
    type: references
  - target: ix://agent-ix/filament-spec-language/FR-643
    type: depends_on
  - target: ix://agent-ix/filament-spec-language/FR-504
    type: depends_on
  - target: ix://agent-ix/filament-spec-language/FR-326
    type: depends_on
  - target: ix://agent-ix/filament-spec-language/FR-523
    type: depends_on
  - target: ix://agent-ix/filament-spec-language/FR-932
    type: depends_on
---

# FR-008: Provide bridge-owned carried discrete monitor progression

## Description

When a Filament consumer selects the non-default `progression` feature,
`filament-mltl` SHALL expose and implement `start`, `advance`, `progress`, and
`finish` operations for carried discrete monitor progression. The bridge SHALL
use TL FR-043's prepared-property/per-binding execution-state ports and FR-044's
batch semantics. FSL FR-643 SHALL remain authoritative for session admission,
captures, progress and closure authority, correction, transactions, checkpoints,
resume and settlement; `filament-mltl` SHALL NOT add a second temporal
evaluator, transaction journal or checkpoint format.

## Inputs

- A validated graph and caller-owned prepared formula/subformula identities
  admitted by TL FR-043.
- An admitted FSL monitor operation, its binding and activation identities,
  captured values, progress authority, and one new position or an explicit
  progress/closure event.
- The current carried monitor state and the host-declared work and storage
  policies.

## Outputs

- The `start`, `advance`, `progress`, or `finish` result containing ordered
  per-activation outcomes, exact TL usage delta, the next carried state, or the
  original typed TL host stop.
- The FSL-owned session/journal outcome for the same admitted operation,
  including any clause settlement, session refusal, checkpoint or resume
  result.

## Behavior

- The `progression` feature SHALL be non-default. When a consumer explicitly
  selects it, `filament-mltl` SHALL expose the `start`, `advance`, `progress`,
  and `finish` operations; the default assessment feature set SHALL NOT select
  this feature implicitly.
- `start` SHALL initialize carried state from the validated prepared property,
  one admitted binding, the host-supplied origin and activation records, and
  host-declared execution/storage policies. It SHALL NOT create an origin
  position or activation that the host did not admit.
- `advance` SHALL consume exactly the next host-admitted position and its
  ordered activation records once. The bridge SHALL update the admitted-position
  cursor and carried state together only after the position transition commits.
  It SHALL NOT rescan or reread discarded prefix positions.
- `progress` SHALL consume only an explicit host-authorized progress
  assertion; it SHALL NOT append a real observation or invent an activation.
  When FSL authorizes a fixed-sample watermark, the bridge SHALL advance the
  position cursor and progress state atomically through the silent ticks the
  watermark covers. For event-position progress without a row, the bridge SHALL
  leave the cursor unchanged. On a refused or cancelled progress transition,
  the bridge SHALL leave the previous cursor and progress state unchanged.
- `finish` SHALL consume the host's explicit admitted closure and return final
  carried outcomes without changing the host's closure authority. On successful
  finish, the bridge's in-memory handle SHALL enter a terminal finished state;
  later `advance` or `progress` calls on that handle SHALL return the existing
  typed host refusal without changing that state or its final reports. This
  terminal handle state is not an FSL checkpoint or resumable session.
- When FSL FR-643 opens or resumes a session, the bridge SHALL initialize or
  restore the carried state from the host-admitted checkpoint state and SHALL
  continue at the exact next admitted operation without replaying discarded
  positions.
- The bridge SHALL reuse an immutable prepared property only when TL FR-043's
  registry, prepared identity and profile rules admit that reuse. Each binding
  and monitor SHALL retain its own execution state. Activation, occurrence,
  binding, capture and source revision identities SHALL remain distinct even
  when temporal residual work is shared.
- The bridge SHALL own residual progression and activation equivalence classes
  over the public TL `PreparedProperty`, `ExecutionState`, `ExecutionUsage`,
  and `HostStop` ports; it SHALL NOT copy or fork TL formula evaluation
  semantics. For equivalent active residuals, the bridge SHALL choose the
  earliest activation as the shared-work representative while retaining every
  activation's identity, capture, support, settled result and later breach.
- The bridge SHALL share residual work only when prepared subformula identity,
  remaining interval/count state, position and required history, binding,
  capture values, occurrence semantics and source revision all match.
- When activations share an admitted position or timestamp, the bridge SHALL
  process them in the original FSL host order; it SHALL NOT reorder ties by
  residual class, representative, or identifier.
- The bridge SHALL carry only finite past buffers required by active residuals
  and SHALL use exact accumulators for unbounded summaries. It SHALL apply the
  host-declared FR-043 finite live-carry bound or the explicitly allowed,
  metered dynamic-growth policy; total prefix length alone SHALL NOT force
  retention of discarded history.
- The bridge SHALL account separately for TL FR-043 `ExecutionUsage`, FSL
  FR-523 evidence counters, and bridge progression storage. Bridge progression
  storage SHALL report active and settled activation counts, residual-class
  count, retained past-buffer positions, and peak merge-scratch bytes without
  folding one owner's counters into another owner's totals.
- An accepted fixed-sample silent sample SHALL advance one admitted position
  and its position-counted evaluation state; it SHALL NOT create an `on each`
  activation unless FSL supplies one. A progress-only operation or silence
  without an admitted sample SHALL add no position or activation.
- When FSL authorizes a fixed-sample watermark through silent positions, the
  bridge SHALL carry eligible bounded clauses through those positions.
- At the admitted horizon, the bridge SHALL permit an eligible bounded clause
  to settle without another real observation, under FSL FR-504.
- When a host supplies an admitted position or progress-only event, the bridge SHALL preserve that distinction for TL.
- The bridge SHALL NOT synthesize a row or infer progress.
- When FSL admits the capture-free `Record` clause on origin whose root is bare
  `always` directly applied to `holds(p)`, with the configured event-position
  clock and no interval or horizon, the bridge SHALL use the special fold
  constrained by FSL FR-326-AC-8. Any other root, operand, activation, subject,
  clock or profile SHALL retain its owner's existing admission or refusal
  behavior; the bridge SHALL NOT broaden the fold's eligibility.
- For each accepted operation, the bridge SHALL match TL FR-044 batch outcomes
  on the same admitted prefix and activations for each active clause that has
  not reached an FSL clause-local resource limit. The bridge SHALL return a
  pending session report matching the current prefix result `B(k)`. For a
  clause already settled with a verdict at prefix `s`, the bridge SHALL compare
  its category and truth with later batch prefixes while retaining its settled
  report `B(s)` and settlement.
- When an FSL clause-local limit settles a clause incomplete, the bridge SHALL
  preserve that incomplete result and SHALL continue unaffected clauses under
  FR-643; this clause-local settlement is the explicit exception to matching a
  final batch verdict for that clause. It SHALL NOT convert the limit result to
  a verdict or stop the whole session solely because that clause reached its
  limit.
- When a clause settles a violation at prefix `s`, the bridge SHALL preserve
  its violation report `B(s)` and settlement at later prefixes. If breach
  tracking later reaches a clause-local limit, the bridge SHALL report the
  final limit status separately without replacing that original `B(s)` report
  or settlement. For example, `Never` over `0, 1, 2, 1` retains the
  three-position report `B(3)` at step 4 while its category and truth agree
  with `B(4)`, as FSL FR-643-AC-6 requires.
- The bridge SHALL preserve the scope and cause of each stop. A clause-local
  resource limit may settle that clause with the owner's typed incomplete
  outcome while other clauses continue, as specified by FSL FR-523 and
  FR-643. A session-wide refusal or cancellation SHALL leave the FSL session,
  journal, TL execution state, reports and counters unchanged. Deterministic
  cancellation replay SHALL identify the same operation step, original cause
  and location, and whether the stop applies to a declaration or one instance;
  it SHALL remain distinguishable from an evidence-counter ceiling or a
  clause-local incomplete result.
- When the bridge reaches a TL FR-043 or FSL FR-523 semantic checkpoint, the
  bridge SHALL poll cancellation, reserve required scratch and check/charge the
  associated work before the corresponding allocation or evaluator operation.
- The bridge SHALL publish results and carried-state changes only after that
  checkpoint admits the operation.
- If a poll, reservation or charge denies a visit, the bridge SHALL write no
  result or state.
- The bridge SHALL debit no work and add no semantic usage, position,
  valuation, capture or visit counter for a denied visit.
- The bridge SHALL preserve the original typed stop for the host to commit or
  roll back under FR-643.
- FSL SHALL remain the authority for observation admission, capture lifetime,
  progress and closure, correction/replay, transaction commit or rollback,
  checkpoint bytes, resume admission and breach settlement under FR-643. The
  bridge SHALL carry the exact TL state and typed stop through those existing
  host transitions without a second journal or checkpoint format. FSL's
  `filament.monitor-state/5` emission and supported `/4` read, invalid-fork
  rejection and changed-helper rejection remain governed by FR-643.
- Window and timed adapters SHALL retain their existing FSL semantics. This
  bridge requirement changes no tied-stamp ordering, uncertainty, clock
  authority or timed refusal rule.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-008-AC-1 | The default feature set selects neither `progression` nor `automata`. A progression-only build with `automata` disabled exposes and compiles the bridge-owned `start`, `advance`, `progress`, and `finish` surface; an automata-only build with `progression` disabled compiles its property-machine surface; and selecting both features together compiles both surfaces without either feature enabling the other implicitly. | Test |
| FR-008-AC-2 | With one validated property and two bindings, `start` creates separate carried states, `advance` consumes exactly one admitted position, event-position `progress` without a row leaves the position unchanged, fixed-sample watermark `progress` advances only through authorized silent ticks atomically, and `finish` applies explicit host closure; all operations preserve activation, occurrence, capture and revision identities, and equal residual text with unequal captures or trigger identity never aliases. Residual sharing requires equality of prepared subformula, remaining interval/count state, position/history, binding, capture, occurrence semantics and source revision. For equivalent residuals, the earliest activation is the shared-work representative and later identities/results remain addressable; equal-position or tied-timestamp activations retain FSL host order. | Test |
| FR-008-AC-3 | The bridge carries only finite past buffers needed by active residuals and exact accumulators for unbounded summaries. Under a finite live-carry bound, a long prefix succeeds while live carry stays in bound without rereading discarded input; under explicitly allowed metered growth, each allocation is charged before it occurs and the byte ceiling returns the owner's typed stop without state mutation. Active and settled activation counts, residual-class count, retained past-buffer positions and peak merge-scratch bytes are reported separately from TL FR-043 cumulative/peak usage and FSL FR-523 evidence counters as tracker count and prefix length grow. | Test |
| FR-008-AC-4 | For fixed-sample `eventually[0,3] holds(p)`, observe `p=false` at tick 0 and authorize a complete, closed-scope watermark through tick 3: the watermark may cover silent ticks 1–3, the bounded clause settles false without another real observation, and each silent tick counts as an admitted position without an `on each` activation. Separately, event-position progress without a row advances no position, and silence without a progress assertion advances neither position nor watermark. The bridge invents no row, activation or progress assertion. | Test |
| FR-008-AC-5 | For a capture-free `Record` on origin with root bare `always holds(p)`, configured event-position clock and no interval/horizon, the bridge uses the special fold under FR-326-AC-8; changing subject, activation, root/direct operand, clock or profile retains the exact owner admission/refusal outcome and never selects that fold. | Test |
| FR-008-AC-6 | After each accepted position, progress, finish, interruption and resume, active clauses without a clause-local limit match TL FR-044 batch outcomes on the exact prefix. A settled `Never` over `0, 1, 2, 1` retains report `B(3)` at step 4 while matching FR-643-AC-6's category/truth relationship to `B(4)`; any later breach status and final limit status preserve the clause's original violation report and are delivered separately. | Test |
| FR-008-AC-7 | In a multi-clause session, a clause-local resource stop produces only that clause's typed incomplete settlement and permits unaffected clauses to continue; a session-wide refusal or cancellation changes no journal, TL state, prior report or counter. Deterministic replay reproduces the exact operation step, original cause/location and declaration-versus-instance scope, separately from FR-523 evidence ceilings. | Test |
| FR-008-AC-8 | At each FR-043/FR-523 semantic checkpoint, poll cancellation, scratch reservation and work charge occur before the associated allocation/operation. A visit denied at that checkpoint writes no result or state and adds no work debit or semantic usage: TL cumulative positions, valuations, captures, evaluation steps and visited, bridge activation/residual/past counters, and FSL evidence counters remain at their pre-visit values. An exact-fit bound accepts the visit; a one-over bound refuses it without charging or incrementing semantic counters. Retry/resume preserves the prior committed prefix and each owner's cumulative/peak usage. | Test |
| FR-008-AC-9 | For one event-position stream with `on each` `request = id` capturing `id` and formula `eventually[1,2] holds(ack = id)`: position 0 has request A and no ack, leaving A pending; position 1 has request B and ack B at B's offset zero, leaving A pending and B pending; position 2 has no request and ack A at A's inclusive offset two, settling A success while B remains pending because B's offset two is unobserved; explicit closure with no fourth observation settles B as a breach via false extension without a host read. At each prefix compare the production implementation, hand calculation and an independent reference separately for each activation's settlement order (A succeeds at position 2 before B breaches at closure), ordered first and later breach list, support positions, reason, retained identity and pending status; compare the FSL pending report separately from per-activation settlement. Checkpoint after position 1, resume, then compare the exact position-2-and-closure suffix, activation identities and rollback bytes with uninterrupted execution. Separately run the FR-643-AC-25 observed-position-root vector `true, false, false, refused input, false` in finite and progressed sessions; compare bridge production with the owner reference and require breaches at positions 1, 2, and 3, with progress and end adding no breach. Checkpoint the live session after the first breach and resume; preserve the first report and checkpoint bytes and require later breach positions/order to match uninterrupted execution. A refused/cancelled close rolls back atomically; retrying closure yields the same breach order, reports and retained identities. | Test |
| FR-008-AC-10 | FSL checkpoint/resume preserves the bridge's TL state and settled reports while FSL retains `/5` emission, supported `/4` reading, invalid package/clause-list fork refusal and changed-helper/formula refusal under FR-643-AC-4/17. Exact suffix and rollback parity hold against the previous producer; mismatch blocks promotion and never falls back to the previous producer or a weaker result. | Test |
| FR-008-AC-11 | Existing window and timed controls, tied-stamp cases, missing/conflicting values and authenticated correction chains retain their FSL outcomes and atomic rollback behavior when the bridge carries discrete execution state. | Test |
| FR-008-AC-12 | Scale evidence independently varies admitted prefix length and active/settled activation and residual-class populations, including long prefixes with fixed populations and rising populations at fixed prefix lengths. Measure `advance`, silent-watermark `progress`, closure and finish latency separately, plus preparation, checkpoint, rollback and resume cost; report retained carry, discarded-input reread count, active/settled tracker counts and peak merge scratch separately. Show finite live carry remains bounded as prefix length grows without rereading discarded positions; show explicitly admitted metered growth is charged before allocation and reaches the owner's typed stop at the configured byte ceiling without mutating state. Checkpoint/resume has exact suffix and rollback parity before performance data is compared. | Test |
| FR-008-AC-13 | Position cursor and progress state commit together: a fixed-sample watermark advances through its authorized silent ticks, event-position progress without a row leaves the cursor unchanged, and a refused/cancelled transition changes neither. Successful `finish` leaves the bridge's in-memory handle terminal; later `advance`/`progress` calls on that handle return typed refusal without changing final reports. FSL checkpoint/resume occurs only on a live pre-finish session and preserves its exact cursor. Equivalent residuals use the specified equivalence key and earliest activation representative while retaining all identities; tied positions/timestamps preserve original host order. | Test |

## Dependencies

`filament-mltl` owns the progression producer and TL owns the temporal
semantics behind its public ports. The bridge consumes the execution-only type surface in
[FR-006](ix://agent-ix/filament-mltl/FR-006) and builds on TL's prepared
property, per-binding `ExecutionState`, typed host stop and usage
contract in [FR-043](ix://agent-ix/tl-mltl/FR-043), and its single-anchor/batch parity contract in
[FR-044](ix://agent-ix/tl-mltl/FR-044). The first supported property-machine
fragment shares the TL reduction with carry under
[TL FR-114](ix://agent-ix/tl-mltl/FR-114). FSL retains monitor admission,
fixed-sample/event-position progress authority in
[FR-504](ix://agent-ix/filament-spec-language/FR-504), transaction,
checkpoint/resume and settlement in
[FR-643](ix://agent-ix/filament-spec-language/FR-643); profile eligibility,
route-local capacity and semantic agreement remain governed by
[FR-326](ix://agent-ix/filament-spec-language/FR-326),
[FR-523](ix://agent-ix/filament-spec-language/FR-523) and
[FR-932](ix://agent-ix/filament-spec-language/FR-932).

The bridge may coexist with the property-machine producer in
[FR-007](ix://agent-ix/filament-mltl/FR-007), but FR-007 is not a progression
precondition. FR-008-AC-1 requires `progression` and `automata` to build
separately and together.
