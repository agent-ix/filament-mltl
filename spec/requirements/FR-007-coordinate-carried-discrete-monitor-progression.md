---
id: FR-007
title: "Coordinate carried discrete monitor progression across the bridge"
type: FR
relationships:
  - target: ix://agent-ix/filament-mltl/MRS-001
    type: implements
  - target: ix://agent-ix/tl-mltl/FR-043
    type: depends_on
  - target: ix://agent-ix/tl-mltl/FR-044
    type: depends_on
  - target: ix://agent-ix/filament-spec-language/FR-643
    type: depends_on
  - target: ix://agent-ix/filament-spec-language/FR-326
    type: depends_on
  - target: ix://agent-ix/filament-spec-language/FR-523
    type: depends_on
  - target: ix://agent-ix/filament-spec-language/FR-932
    type: depends_on
---

# FR-007: Coordinate carried discrete monitor progression across the bridge

## Description

When a Filament host advances an admitted discrete monitor through
`filament-mltl`, the bridge SHALL coordinate the existing TL prepared-property
and per-binding execution-state ports with the host-owned session authority.
The bridge SHALL preserve TL FR-043/FR-044 evaluation and FSL FR-643 session,
capture, progress, correction, transaction, checkpoint, and settlement
semantics. It SHALL NOT implement a second temporal evaluator or take ownership
of FSL session state or wire formats.

## Inputs

- A validated graph and caller-owned prepared formula/subformula identities
  admitted by TL FR-043.
- An admitted FSL monitor operation, its binding and activation identities,
  captured values, progress authority, and one new position or an explicit
  progress/closure event.
- The current TL execution state and the host-declared work and storage
  policies.

## Outputs

- The ordered per-activation outcomes, exact TL usage delta, next execution
  state, or original typed TL host stop.
- The FSL-owned session/journal outcome for the same admitted operation,
  including any clause settlement, session refusal, checkpoint or resume
  result.

## Behavior

- The bridge SHALL reuse an immutable prepared property only when TL FR-043's
  registry, prepared identity and profile rules admit that reuse. Each binding
  and monitor SHALL retain its own execution state. Activation, occurrence,
  binding, capture and source revision identities SHALL remain distinct even
  when temporal residual work is shared.
- An accepted fixed-sample silent sample SHALL advance one admitted position
  and its position-counted evaluation state; it SHALL NOT create an `on each`
  activation unless FSL supplies one. A progress-only operation or silence
  without an admitted sample SHALL add no position or activation.
- When a host supplies an admitted position or progress-only event, the bridge SHALL preserve that distinction for TL.
- The bridge SHALL NOT synthesize a row or infer progress.
- The special fold is available only for the FSL-admitted capture-free `Record`
  clause on origin whose root is bare `always` directly applied to `holds(p)`,
  with the configured event-position clock and no interval or horizon, as
  constrained by FSL FR-326-AC-8. Any other root, operand, activation, subject,
  clock or profile SHALL retain its owner's existing admission or refusal
  behavior; the bridge SHALL NOT broaden the fold's eligibility.
- For each accepted operation, carried outcomes SHALL match TL FR-044's batch
  result on the same admitted prefix and activations.
- The bridge SHALL return a pending session report matching the current prefix
  result `B(k)`.
- When FSL FR-643 settles a clause at prefix `s`, the bridge SHALL retain that
  clause's settled report `B(s)` and settlement at later prefixes while
  delivering later breaches through the existing FSL report contract. For
  example, `Never` over `0, 1, 2, 1` retains the three-position report `B(3)`
  after the fourth sample; its category and truth agree with `B(4)` as FSL
  FR-643-AC-6 requires.
- The bridge SHALL preserve the scope and cause of each stop. A clause-local
  resource limit may settle that clause with the owner's typed incomplete
  outcome while other clauses continue, as specified by FSL FR-523 and
  FR-643. A session-wide refusal or cancellation SHALL leave the FSL session,
  journal, TL execution state, reports and counters unchanged. Deterministic
  cancellation replay SHALL identify the same operation step, original cause
  and location, and whether the stop applies to a declaration or one instance;
  it SHALL remain distinguishable from an evidence-counter ceiling or a
  clause-local incomplete result.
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
| FR-007-AC-1 | With one validated property and two bindings, the bridge reuses only the eligible immutable TL prepared property, advances separate execution states, and preserves distinct activation, occurrence, capture and revision identities; equal residual text with unequal captures or trigger identity never aliases. | Test |
| FR-007-AC-2 | Compare a fixed-sample stream containing an observed sample, a silent admitted sample and progress with no row: the silent sample advances one position without an `on each` activation; progress without a row advances no position; no bridge path invents a row or activation. | Test |
| FR-007-AC-3 | The bridge selects the special fold only for a capture-free `Record` on origin with root bare `always holds(p)`, configured event-position clock and no interval/horizon under FR-326-AC-8; changing any one of subject, activation, root/direct operand, clock or profile retains the exact existing owner admission/refusal outcome. | Test |
| FR-007-AC-4 | After every accepted position, progress, finish, interruption and resume, pending outcomes equal TL FR-044 batch results on that exact prefix; a settled `Never` over values `0, 1, 2, 1` retains its three-position `B(3)` report at step 4 while matching FR-643-AC-6's category/truth relationship to `B(4)`, and later breaches remain separately delivered. | Test |
| FR-007-AC-5 | In a multi-clause session, a clause-local resource stop produces only that clause's typed incomplete settlement and permits unaffected clauses to continue; a session-wide refusal or cancellation changes no journal, TL state, prior report or counter. Deterministic replay reproduces the exact operation step, original cause/location and declaration-versus-instance scope, separately from FR-523 evidence ceilings. | Test |
| FR-007-AC-6 | FSL checkpoint/resume preserves the bridge's TL state and settled reports while FSL retains `/5` emission, supported `/4` reading, invalid package/clause-list fork refusal and changed-helper/formula refusal under FR-643-AC-4/17; no second bridge-owned checkpoint or transaction journal is emitted. | Test |
| FR-007-AC-7 | Existing window and timed controls, tied-stamp cases, missing/conflicting values and authenticated correction chains retain their FSL outcomes and atomic rollback behavior when the bridge carries discrete execution state. | Test |

## Dependencies

The bridge consumes TL's prepared property, per-binding `ExecutionState`,
typed host stop and usage contract in [FR-043](ix://agent-ix/tl-mltl/FR-043),
and its single-anchor/batch parity contract in
[FR-044](ix://agent-ix/tl-mltl/FR-044). FSL retains monitor admission,
progression authority, transaction, checkpoint/resume and settlement in
[FR-643](ix://agent-ix/filament-spec-language/FR-643); profile eligibility,
resource accounting and cross-evaluator parity remain governed by
[FR-326](ix://agent-ix/filament-spec-language/FR-326),
[FR-523](ix://agent-ix/filament-spec-language/FR-523) and
[FR-932](ix://agent-ix/filament-spec-language/FR-932).
