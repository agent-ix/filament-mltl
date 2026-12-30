---
id: TC-001
title: "Qualify discrete property-machine transitions and acceptance"
type: TC
relationships:
  - target: ix://agent-ix/filament-mltl/FR-007
    type: verifies
---
# TC-001: Qualify discrete property-machine transitions and acceptance

## Description

Compare the bridge binding of the TL property machine against independent profile
equations, then compare the complete host product against independent
enumeration before any consumer switches. The independent check uses the
original checked subjects as its authority.
[TL FR-114](ix://agent-ix/tl-mltl/FR-114) specifies the first supported
fragment. The wider behavior and product controls apply only when TL and
bridge admission both support the class.

## Test Procedure

First run the admission gate. Select the origin-anchored positional unary
bounded-future and open-safety cases admitted by TL FR-114. In this first
fragment, try the counted, lasso, each, past and compound selectors
separately. Require a typed unsupported-selector result before host reads
or publication. Run the broader cases in steps 1–4 only for classes
admitted by both TL and the bridge. Run independent semantic comparisons
explicitly for qualification rather than enabling checking by default.

1. Enumerate short total words and nonempty stem/loop decompositions in
   the admitted profiles. Include zero lower bounds, nonzero lower guards,
   both interval endpoints, bounded and open-upper ranges, past transients,
   repeated occurrences, and finite closure versus an open end. Check
   every prefix and the shortest rejecting prefix. At origin compare
   bounded `once[1,1] not p` with an open-ended search for real past
   positions. At distance one compare `p until[1,1] q` with false `p`
   at the anchor and true `q` at the next position. Check the distinct
   machine refusal for past-over-future and the refusal when a checked
   class is offered under an incompatible profile. Use 63, 64 and 65 atoms,
   plus the admitted endpoint widths and overflow. A reference mutation that
   clips the origin or starts an until guard before its lower bound must
   fail. On an origin-bound `F[1,1] p` use three visits with (p) false, true,
   false and edge count markers zero then one. Positional distance selects
   the middle visit and succeeds. Once counted mode is admitted, its distance
   one selects the last visit and concludes false when that window closes.
   Test both original modes and retain their respective decisive results.
2. Enumerate complete independent small model and protocol products,
   combining original model states, property states and binding identities.
   Include distinct disjuncts, inactive guards, overlapping guards,
   intended terminal closure, undesired deadlock and infinite terminal
   stutter. Compare counted with uncounted visits, including a loop
   closing edge. In a zero-count protocol cycle with a counted exit, keep
   the cycle candidate and test an unmet least-fixed-point demand and its
   universal dual. Compare the allowed zero-count lasso with an observed
   lasso, an ordinary model lasso, and a protocol lasso whose only counted
   edge closes the loop. Supply the generic eligibility from original
   protocol admission and verify that the same all-zero loop without
   matching eligibility still refuses. Compare the bridge successor and
   signed property-mark streams directly with TL output before FSL
   maps marks to canonical evidence. For fairness, give a loop with an action enabled
   throughout and never taken, a loop on which an action enabled only
   sometimes and never taken satisfies weak fairness but fails strong
   fairness, and two binding instances whose whole and each results differ.
   Remove enabledness from a required premise. Preserve scheduler
   constraints on bounded protocol lassos. For guarded TP-4 `on each`,
   run a lasso whose guard is always false. All states stay waiting and
   the independent checker requires a missing-acceptance witness for
   set 0, even when no property recurrence is carried. Repeat with a true
   activation, then with unguarded `on each`, and verify that only active
   states enter set 0. Include an active case with two distinct signed
   least-fixed-point occurrences, one recurrent and one starved. Verify
   their separate canonical indices and the precise missing set. In a
   guarded `on each` case place an undefined condition and an undefined
   clause atom at the same real position, with an otherwise passing prefix.
   Require the first result to identify `UndefinedEvaluation` at the
   activation and observe that the atom callback did not run. Repeat with a
   typed stop from the condition and retain its original payload and locus.
   On a bounded terminal case with an existing activation and a constant
   true guard, instrument false extension to verify that it advances
   only that activation without reading the condition or starting another.
   In the infinite terminal-stutter case follow the waiting branch and
   observe an eligible active successor when the real last state's
   condition reads true at a stutter position.
3. Bind one original prepared property and its TL machine to two
   independently admitted use contexts.
   Supply different captures with equal Boolean prefixes, different
   activation positions and distinct original product identities. Exercise
   repeated lookup and disjoint local numbering. Substitute a machine
   compiled from a separately admitted, structurally equal property, a
   foreign state handle and an unsupported selector in separate
   attempts. Check the typed refusals and observe zero host reads and
   state publications for those attempts.
   Run each applicable limit just below, at and above exact fit. Inject
   cancellation during guarded expansion and while inserting a new state.
   Observe first cause, counters, last committed state and published
   transitions. Mutate acceptance membership in both directions,
   including a waiting state added to the activation set. Swap the
   two recurrence identities in the active case or replace its missing
   set index with the other occurrence's index. Verify the independent
   checker catches the misordered mapping through its witness check or
   the canonical evidence comparison. Remove an enabled successor and
   add an inactive successor. Require independent checks to reject
   those successor mutations.
4. Run the model, protocol, refinement, hyper, statistical and probability
   consumers on their admitted discrete cases and corresponding refusal
   controls. Compare ordered results, first witness, canonical evidence bytes
   and independent replay with the existing route. Preserve all replay
   premises, including product coverage and actual fair recurrence. Obtain
   QSL-5066 qualification for actual use of the TL property transitions.
   Disable the TL provider and require the route's
   disconnected-provider control to fail without publishing a replacement
   result. On both
   the existing and candidate routes, use the same admitted subjects and
   bindings. Exercise each route's own real capacity limits separately.
   Record paired machine construction size and
   time separately from model size, combined product size and checking
   cost. Count model expansions across bindings as a separate field. Record
   all paired fields for the fair return ring fixture. Any newly duplicated
   model expansion per property binding requires a semantic reason and a
   measured disposition.
5. Build outside consumers of the default surface, automata only,
   progression only and both features. Exercise the named upstream
   infinite-trace opt-in separately and with automata. Inspect resolved
   package identities and feature dependencies, including development
   inputs. Verify that upstream TL still builds independently with its
   existing licence choice and no Filament dependencies or fixtures.

## Expected Results

The bound TL machine agrees with direct evaluation and independent small-product
enumeration. First rejection and profile refusals agree. Resource stops
retain their route-local typed causes without producing a verdict.
Independent checks reject all acceptance and successor
mutations. Distinct owners and captures remain distinct even when their
immutable structure is shared. Each consumer preserves canonical
evidence and independent replay, with machine and product measurements
reported separately. The candidate routes demonstrate actual TL property
transitions. Feature isolation holds. A timeout, fallback or
weaker result supplies no parity evidence.
