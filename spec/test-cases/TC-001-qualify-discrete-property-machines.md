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

Compare the new machine against independent profile equations, then
compare the complete host product against independent enumeration before
any consumer switches. The independent check uses the original checked
subjects and never uses the producer's plan, guards or marks as authority.

## Test Procedure

1. Enumerate short total words and nonempty stem/loop decompositions in
   the admitted profiles. Include zero lower bounds, nonzero lower guards,
   both interval endpoints, bounded and open-upper ranges, past transients,
   repeated occurrences, and finite closure versus an open end. Check
   every prefix and the shortest rejecting prefix. At origin compare
   bounded `once[1,1] not p` with an open-ended search for real past
   positions. At distance one compare `p until[1,1] q` with false `p`
   at the anchor and true `q` at the next position. Check the distinct
   machine refusal for past-over-future. Use 63, 64 and 65 atoms, plus
   the admitted endpoint widths and overflow. A reference mutation that
   clips the origin or starts an until guard before its lower bound must
   fail.
2. Enumerate complete independent small model and protocol products,
   combining original model states, property states and binding identities.
   Include distinct disjuncts, inactive guards, overlapping guards,
   intended terminal closure, undesired deadlock and infinite terminal
   stutter. Compare counted with uncounted visits, including a loop
   closing edge. In a zero-count protocol cycle with a counted exit, keep
   the cycle candidate and test an unmet least-fixed-point demand and its
   universal dual. Compare the allowed zero-count lasso with an observed
   lasso, an ordinary model lasso, and a protocol lasso whose only counted
   edge closes the loop. For fairness, give a loop with an action enabled
   throughout and never taken, a loop on which an action enabled only
   sometimes and never taken satisfies weak fairness but fails strong
   fairness, and two binding instances whose whole and each results differ.
   Remove enabledness from a required premise. Preserve scheduler
   constraints on bounded protocol lassos.
3. Bind one compiled property to two independently admitted use contexts.
   Supply different captures with equal Boolean prefixes, different
   activation positions and distinct original product identities. Exercise
   repeated lookup, disjoint local numbering and a foreign state handle.
   Run each applicable limit just below, at and above exact fit. Inject
   cancellation during guarded expansion and while inserting a new state.
   Observe first cause, counters, last committed state and published
   transitions. Mutate acceptance membership in both directions, remove
   an enabled successor, and add an inactive successor. Require independent
   checks to reject those mutations.
4. Run the model, protocol, refinement, hyper, statistical and probability
   consumers on their admitted discrete cases and corresponding refusal
   controls. Compare ordered results, first witness, canonical evidence bytes
   and independent replay with the existing route. Preserve all replay
   premises, including product coverage and actual fair recurrence. Measure
   machine construction size and time separately from model and combined
   product size and checking cost. Record the same fields for the fair
   return ring fixture and any model expansion duplicated across bindings.
5. Build outside consumers of the default surface, automata only,
   progression only and both features. Exercise the named upstream
   infinite-trace opt-in separately and with automata. Inspect resolved
   package identities and feature dependencies, including development
   inputs. Verify that upstream TL still builds independently with its
   existing licence choice and no Filament dependencies or fixtures.

## Expected Results

The machine agrees with direct evaluation and independent small-product
enumeration. First rejection, profile refusals and typed resource stops
are preserved. Independent checks reject all acceptance and successor
mutations. Distinct owners and captures remain distinct even when their
immutable structure is shared. Each consumer preserves canonical
evidence and independent replay, with machine and product measurements
reported separately. Feature isolation holds. A timeout, fallback or
weaker result supplies no parity evidence.
