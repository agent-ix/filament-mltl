---
id: SR-804
title: "Evidence review of FR-008"
type: SpecReview
analysis: evidence
scope: "FR-008-AC-1 through FR-008-AC-13"
review_set: all
---

## Summary

Each of FR-008's thirteen acceptance criteria identifies a directly observable
feature-isolation/API, parity, stop, identity, resource, clock-progress,
checkpoint, or scaling case.

### Review selection

- Scope: large (seven new criteria across carried state, host reports and checkpoint behavior)
- Methods: base, ears-conformance, integrity, dependency, evidence, risk-complexity, scope-boundary, failure-domain
- Reason: check that each new criterion can be evidenced without relying on unowned evaluator or session implementation.
- Skipped: security analysis (no trust or authorization policy change); criterion-strength (criteria specify concrete inputs and results); direct object review (no new object)

The listed matrix cases include progression-only/automata-only/both feature
builds, exact-fit/one-over resume, silent-watermark cursor atomicity, terminal
finish, and a hand-calculated captured A/B vector compared at every prefix by
production and an independent reference, plus the FR-643-AC-25 multi-breach
observed-position-root vector with checkpoint/resume after its first breach.
Terminal refusal is scoped to the bridge's in-memory handle after `finish`;
FSL checkpoint/resume applies to live pre-finish sessions. Scale evidence
varies prefix length separately from active/settled populations, measures
advance/progress/closure latency, and checks discarded-input rereads, bounded
carry, and typed metered-growth stops. These are planned specification cases;
this review claims no implementation test has run.

## Findings

| ID | Severity | Summary | Refs |
|---|---|---|---|
| FND-001 | low | No issues found | FR-008 |
