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

1. Build outside consumers that type-check the existing evaluation,
   fairness, preparation, advance and resume operations against the exact TL
   types. Confirm `automata` is the only new bridge surface and production
   bridge code has no residual selector or nominal wrapper types.
2. Compile a general Boolean/temporal property through the `automata` facade.
   Exercise two roots and independent binding contexts in one program,
   including past-state recurrence, and verify that a state from a foreign
   program or incompatible context receives TL's typed refusal. The exhaustive
   short-word oracle matrix is owned by FR-114 in `tl-mltl`.
3. Qualify producer admission and row-plus-property product composition in
   the FSL/QSL-5066 consumer against the shared C5 contract. Keep row reads,
   product identity, search, fairness scheduling, witness ownership and
   evidence in that layer. This bridge test does not duplicate those checks.
4. Build an outside consumer with default features and confirm an import of
   `discrete::TemporalProgram` fails to compile. Build an outside consumer with
   `automata` and confirm the same import succeeds. In both modes, verify the
   existing execution operations retain exact TL type identities and
   dependency resolution retains one TL package identity without a solver,
   runtime, reverse dependency or assessment dependency.

## Expected Results

The bridge exposes the general TL machine without host reads, preserves its
ordered transition and mark stream, and keeps the default surface isolated.
FR-114 supplies the independent temporal oracle; the C5 adapter supplies
independent product enumeration. The bridge contains no family-specific
residual machine or product semantics.
