---
id: TC-001
title: "Qualify the general TL temporal bridge"
type: TC
relationships:
  - target: ix://agent-ix/filament-mltl/FR-007
    type: verifies
---
# TC-001: Qualify the general TL temporal bridge

## Description

Qualify the bridge boundary around TL's general temporal component. The bridge
compiles a complete prepared property, exposes TL's binding and observation
types, and preserves ordered transitions and marks. TL's FR-114 tests own the
independent temporal-equation oracle. The downstream C5 adapter tests own
row-plus-property identity and product enumeration. This case checks that the
bridge connects those owners without retaining a family-specific machine.

## Test Procedure

1. Compile Boolean and temporal prepared-property examples through the
   `automata` feature. Include nested Boolean, future and past structure; check
   that the result is TL's complete `TemporalProgram`, preserves the original
   property key, and performs zero host reads. Confirm production bridge code
   does not call or expose a residual selector.
2. Construct separate TL binding contexts and observations through the public
   facade. Check ordered states, marks and typed refusals against TL directly.
   Include positional and counted distance, open/finite/loop closure, foreign
   property/state rejection, and a refused transition that leaves the prior
   state reusable. The exhaustive short-word oracle matrix is owned by FR-114
   in `tl-mltl`.
3. In the downstream C5 adapter, independently enumerate short row/property
   products and compare ordered emissions, product identity and acceptance
   evaluation with the TL transition stream. Keep model rows, product search,
   fairness scheduling, witness ownership and evidence in the FSL consumer.
   The bridge must not expose a product cursor or translate TL marks into
   evidence indices.
4. Build outside consumers with default features and with `automata`. Check
   that the default surface cannot call the machine API and that dependency
   resolution retains one TL package identity without a solver, runtime,
   reverse dependency or assessment dependency.

## Expected Results

The bridge exposes the general TL machine without host reads, preserves its
ordered transition and mark stream, and keeps the default surface isolated.
FR-114 supplies the independent temporal oracle; the C5 adapter supplies
independent product enumeration. The bridge contains no family-specific
residual machine or product semantics.
