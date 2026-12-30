//! Execution-only imports for Filament's shared TL dependency cohort.
//!
//! The public graph and execution types are the upstream TL types. The
//! Observation assessment bridge remains a separate package.

#![warn(missing_docs)]

/// Prepared properties, binding-local carried state, and host operations.
pub mod discrete;
/// Original graph and occurrence identities for preparing a discrete property.
pub use tl_syntax::formula::discrete as graph;

/// The temporal machine requires the `automata` feature.
///
/// ```compile_fail
/// use filament_mltl_execution::discrete::TemporalProgram;
/// ```
#[cfg(not(feature = "automata"))]
pub mod automata_feature_isolation {}

/// General feature-gated facade for TL-owned C5 temporal products.
#[cfg(feature = "automata")]
pub mod property_machine {
    use crate::discrete::PreparedProperty;
    use ix_trace_rs::implements;
    pub use tl_mltl::discrete::{
        TemporalAcceptanceObligation, TemporalActivationMode, TemporalBindingContext,
        TemporalBindingIdentity, TemporalCancellation, TemporalClosure, TemporalCompileError,
        TemporalError, TemporalFormulaKind, TemporalFormulaRow, TemporalLimits,
        TemporalLoopAdmission, TemporalLoopScope, TemporalMark, TemporalObservation,
        TemporalProgram, TemporalState, TemporalTransition,
    };

    /// Compiles the complete prepared property into TL's general semantic machine.
    ///
    /// Compilation performs no host reads. Binding and observation are supplied
    /// separately through the re-exported TL-owned API.
    #[implements("FR-007-AC-1")]
    pub fn compile(
        property: PreparedProperty<'_, '_>,
    ) -> Result<TemporalProgram, TemporalCompileError> {
        TemporalProgram::compile(property)
    }
}

/// Upstream infinite-trace operations, selected explicitly by the consumer.
#[cfg(feature = "infinite-trace")]
pub use tl_mltl::infinite;
