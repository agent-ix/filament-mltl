//! Exact upstream discrete execution identities and operations.
//!
//! The general temporal machine is available only through the `automata`
//! feature. Existing execution types remain direct upstream re-exports.

pub use tl_mltl::discrete::{
    evaluate_all, evaluate_all_with_fairness, evaluate_at, evaluate_at_with_fairness, AdvanceInput,
    AdvanceResult, AtomCell, AtomCellIdentity, AtomCellKey, CarriedPosition, DiscreteEvaluation,
    DiscreteEvaluationBatch, DiscreteEvaluationError, DiscreteEvaluationLimits,
    DiscreteEvaluationPossibilities, DiscreteEvaluationReason, DiscreteEvaluationStop,
    DiscreteEvaluationStopLimit, DistanceMode, ExecutionBindingIdentity, ExecutionCarryHeader,
    ExecutionCarryInput, ExecutionCloseError, ExecutionClosure, ExecutionEnd, ExecutionError,
    ExecutionHost, ExecutionLimits, ExecutionRegistryIdentity, ExecutionRestoreError,
    ExecutionRestoreHost, ExecutionRollbackError, ExecutionState, ExecutionStream, ExecutionUndo,
    ExecutionUsage, ExecutionUsageDelta, HostStop, PlanPreparationError, PreparationError,
    PreparationLimits, PreparedCapabilities, PreparedPlan, PreparedPlanSummary, PreparedProperty,
    PreparedPropertyKey, StorageReservation, TemporalReach, UsageError, DISCRETE_EXECUTION_V1,
};

#[cfg(feature = "automata")]
pub use tl_mltl::discrete::{
    TemporalAcceptanceObligation, TemporalActivationMode, TemporalBindingContext,
    TemporalBindingIdentity, TemporalCancellation, TemporalClosure, TemporalCompileError,
    TemporalError, TemporalFormulaKind, TemporalFormulaRow, TemporalLimits, TemporalLoopAdmission,
    TemporalLoopScope, TemporalMark, TemporalObservation, TemporalProgram, TemporalState,
    TemporalTransition,
};
