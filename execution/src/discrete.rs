//! Bridge-owned execution facade. Prepared properties are opaque here so the
//! default feature set cannot call TL's residual-machine methods.

pub use tl_mltl::discrete::{
    AdvanceInput, AdvanceResult, AtomCell, AtomCellIdentity, AtomCellKey, CarriedPosition,
    DiscreteEvaluation, DiscreteEvaluationBatch, DiscreteEvaluationError, DiscreteEvaluationLimits,
    DiscreteEvaluationPossibilities, DiscreteEvaluationReason, DiscreteEvaluationStop,
    DiscreteEvaluationStopLimit, DistanceMode, ExecutionBindingIdentity, ExecutionCarryHeader,
    ExecutionCarryInput, ExecutionCloseError, ExecutionClosure, ExecutionEnd, ExecutionError,
    ExecutionHost, ExecutionLimits, ExecutionRegistryIdentity, ExecutionRestoreError,
    ExecutionRestoreHost, ExecutionRollbackError, ExecutionStream, ExecutionUndo, ExecutionUsage,
    ExecutionUsageDelta, HostStop, PlanPreparationError, PreparationError, PreparationLimits,
    PreparedCapabilities, PreparedPlanSummary, PreparedPropertyKey, StorageReservation,
    TemporalReach, UsageError,
};

use tl_mltl::discrete as upstream;

/// Opaque prepared plan which creates bridge-scoped property handles.
#[derive(Debug)]
pub struct PreparedPlan<'a>(upstream::PreparedPlan<'a>);

impl<'a> PreparedPlan<'a> {
    /// Validates a graph and derives its reusable plan.
    pub fn prepare<H: ExecutionHost>(
        input: tl_syntax::formula::discrete::DiscreteGraphInput<'a>,
        registry: ExecutionRegistryIdentity,
        limits: PreparationLimits,
        host: &mut H,
    ) -> Result<Self, PlanPreparationError<H::Payload>> {
        upstream::PreparedPlan::prepare(input, registry, limits, host).map(Self)
    }

    /// Prepares the property root together with additional roots.
    pub fn prepare_with_roots<H: ExecutionHost>(
        input: tl_syntax::formula::discrete::DiscreteGraphInput<'a>,
        registry: ExecutionRegistryIdentity,
        roots: &[u64],
        limits: PreparationLimits,
        host: &mut H,
    ) -> Result<Self, PlanPreparationError<H::Payload>> {
        upstream::PreparedPlan::prepare_with_roots(input, registry, roots, limits, host).map(Self)
    }

    /// Returns the identity-bearing bridge property handle.
    pub fn property(&self) -> PreparedProperty<'_, 'a> {
        PreparedProperty(self.0.property())
    }

    /// Returns the prepared plan summary.
    pub fn summary(&self) -> PreparedPlanSummary {
        self.0.summary()
    }

    /// Returns the validated source graph view.
    pub fn graph(&self) -> tl_syntax::formula::discrete::DiscreteGraphView<'a> {
        self.0.graph()
    }

    /// Returns atom slots in deterministic read order.
    pub fn atom_read_order(&self) -> &[u64] {
        self.0.atom_read_order()
    }
}

/// Opaque property handle; raw TL residual methods are not part of this type.
#[derive(Clone, Copy, Debug)]
pub struct PreparedProperty<'plan, 'graph>(pub(crate) upstream::PreparedProperty<'plan, 'graph>);

impl<'plan, 'graph> PreparedProperty<'plan, 'graph> {
    /// Returns the registry-scoped property key.
    pub fn key(self) -> PreparedPropertyKey {
        self.0.key()
    }

    /// Returns the caller-owned formula identity.
    pub fn formula_identity(self) -> tl_syntax::formula::discrete::PreparedFormulaIdentity {
        self.0.formula_identity()
    }

    /// Returns the source subformula identity at an occurrence row.
    pub fn subformula(
        self,
        occurrence: u64,
    ) -> Option<tl_syntax::formula::discrete::PreparedSubformulaIdentity> {
        self.0.subformula(occurrence)
    }
}

/// Binding-local carried execution state over an opaque property handle.
#[derive(Debug)]
pub struct ExecutionState<'plan, 'graph>(upstream::ExecutionState<'plan, 'graph>);

impl<'plan, 'graph> ExecutionState<'plan, 'graph> {
    /// Creates an isolated state after checking its carry bound.
    pub fn new<H: ExecutionHost>(
        property: PreparedProperty<'plan, 'graph>,
        binding: ExecutionBindingIdentity,
        stream: ExecutionStream,
        limits: ExecutionLimits,
        host: &mut H,
    ) -> Result<Self, ExecutionError<H::Payload>> {
        upstream::ExecutionState::new(property.0, binding, stream, limits, host).map(Self)
    }

    /// Advances one owner position after checking property ownership.
    pub fn advance<H: ExecutionHost>(
        &mut self,
        property: PreparedProperty<'plan, 'graph>,
        input: AdvanceInput,
        host: &mut H,
    ) -> Result<AdvanceResult, ExecutionError<H::Payload>> {
        self.0.advance(property.0, input, host)
    }

    /// Advances one position reversibly and returns its undo handle.
    pub fn advance_reversible<H: ExecutionHost>(
        &mut self,
        property: PreparedProperty<'plan, 'graph>,
        input: AdvanceInput,
        host: &mut H,
    ) -> Result<(AdvanceResult, Option<ExecutionUndo>), ExecutionError<H::Payload>> {
        self.0.advance_reversible(property.0, input, host)
    }

    /// Returns this state's binding identity.
    pub fn binding(&self) -> ExecutionBindingIdentity {
        self.0.binding()
    }
    /// Returns this binding's stream shape.
    pub fn stream(&self) -> ExecutionStream {
        self.0.stream()
    }
    /// Returns this state's property key.
    pub fn property_key(&self) -> PreparedPropertyKey {
        self.0.property_key()
    }
    /// Returns cumulative execution usage.
    pub fn usage(&self) -> ExecutionUsage {
        self.0.usage()
    }
    /// Returns the number of carried positions.
    pub fn carried_len(&self) -> usize {
        self.0.carried_len()
    }
    /// Returns retained position metadata.
    pub fn carried_position(&self, offset: usize) -> Option<CarriedPosition> {
        self.0.carried_position(offset)
    }
    /// Returns a retained atom cell by read-order index.
    pub fn cell_by_read_order(&self, position: u64, slot: u64) -> Option<AtomCell> {
        self.0.cell_by_read_order(position, slot)
    }
    /// Returns the retained atom-cell identity.
    pub fn cell_key_by_read_order(&self, position: u64, read_order: u64) -> Option<AtomCellKey> {
        self.0.cell_key_by_read_order(position, read_order)
    }
    /// Adds exact host-reported usage.
    pub fn record_usage(&mut self, delta: ExecutionUsageDelta) -> Result<(), UsageError> {
        self.0.record_usage(delta)
    }
}
