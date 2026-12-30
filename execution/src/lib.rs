//! Execution-only imports for Filament's shared TL dependency cohort.
//!
//! The public graph and execution types are the upstream TL types. The
//! Observation assessment bridge remains a separate package.

#![warn(missing_docs)]

/// Prepared properties, binding-local carried state, and host operations.
pub use tl_mltl::discrete;
/// Original graph and occurrence identities for preparing a discrete property.
pub use tl_syntax::formula::discrete as graph;

/// Typed bridge selection for the currently admitted discrete property-machine fragment.
#[cfg(feature = "automata")]
pub mod property_machine {
    use crate::discrete::{PreparedProperty, ResidualProgram};
    use ix_trace_rs::implements;

    /// A property that the current TL residual machine does not admit.
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub enum SelectionError {
        /// The prepared property is outside the admitted unary residual fragment.
        UnsupportedClass,
    }

    /// Selects TL's residual program for an admitted prepared property.
    ///
    /// The returned program remains bound to the original property identity.
    /// Selection performs no host reads or state publication.
    #[implements("FR-007-AC-1")]
    pub fn select<'plan, 'graph>(
        property: PreparedProperty<'plan, 'graph>,
    ) -> Result<ResidualProgram<'plan, 'graph>, SelectionError> {
        property
            .residual_program()
            .ok_or(SelectionError::UnsupportedClass)
    }
}

/// Upstream infinite-trace operations, selected explicitly by the consumer.
#[cfg(feature = "infinite-trace")]
pub use tl_mltl::infinite;
