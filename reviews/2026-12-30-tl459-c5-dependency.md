---
id: SR-920
title: "Dependency review of TL-459 C5 temporal product scope"
type: SpecReview
analysis: dependency
scope: "ADR-003, FR-006, FR-007, TC-001; TL FR-043/044; FSL FR-1097"
review_set: all
---

## Summary

Checked new dependency edges and runtime direction. FR-007 depends on the
FSL-owned FR-1097 contract while TL remains the temporal semantic owner. The
concrete adapter crate and dependency route are not yet stated.

### Review selection

- Scope: large (3 requirements touched, 1 ADR and 1 test case; shared cross-repository product boundary)
- Methods: base, failure-domain, integrity, dependency, evidence, risk-complexity, scope-boundary, ears-conformance, object review
- Reason: a new general temporal product integration boundary spans TL, the bridge, C5 and FSL consumers.
- Skipped: security analysis (no security policy changed); criterion-strength (concrete product and refusal outcomes remain named)

## Findings

| ID | Severity | Summary | Refs |
|---|---|---|---|
| FND-001 | high | C5 lives in `fsl-engine-kernel`; identify whether the consumer adapter belongs there or in another FSL layer before implementation. | FR-007, FR-1097 |
