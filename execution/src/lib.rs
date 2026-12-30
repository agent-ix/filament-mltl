//! Execution-only imports for Filament's shared TL dependency cohort.
//!
//! The public graph and execution types are the upstream TL types. The
//! Observation assessment bridge remains a separate package.

#![warn(missing_docs)]

/// Prepared properties, binding-local carried state, and host operations.
pub mod discrete;
/// Original graph and occurrence identities for preparing a discrete property.
pub use tl_syntax::formula::discrete as graph;

/// Typed bridge selection for the currently admitted discrete property-machine fragment.
#[cfg(feature = "automata")]
pub mod property_machine {
    use crate::discrete::{DistanceMode, PreparedProperty};
    use ix_trace_rs::implements;
    use tl_mltl::discrete::ResidualProgram;

    /// A property that the current TL residual machine does not admit.
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub enum SelectionError {
        /// The prepared property is outside the admitted unary residual fragment.
        UnsupportedClass,
    }

    /// Host binding semantics declared before a residual machine is selected.
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub struct BindingClass {
        /// Distance interpretation used by the host binding.
        pub distance: DistanceMode,
        /// Whether the binding is the single origin or creates per-position activations.
        pub activation: ActivationMode,
    }

    /// Activation behavior admitted by the bridge selector.
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub enum ActivationMode {
        /// One binding anchored at the original property origin.
        Origin,
        /// A host-created activation at each matching position.
        Each,
    }

    /// Selects TL's residual program for an admitted prepared property.
    ///
    /// The returned program remains bound to the original property identity.
    /// Selection performs no host reads or state publication.
    #[implements("FR-007-AC-1")]
    pub fn select<'plan, 'graph>(
        property: PreparedProperty<'plan, 'graph>,
        binding: BindingClass,
    ) -> Result<ResidualProgram<'plan, 'graph>, SelectionError> {
        if binding.distance != DistanceMode::Position
            || binding.activation != ActivationMode::Origin
        {
            return Err(SelectionError::UnsupportedClass);
        }
        property
            .inner
            .residual_program()
            .ok_or(SelectionError::UnsupportedClass)
    }
}

/// Upstream infinite-trace operations, selected explicitly by the consumer.
#[cfg(feature = "infinite-trace")]
pub use tl_mltl::infinite;
