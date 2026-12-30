use filament_mltl_execution::discrete::{
    AdvanceInput, AdvanceResult, AtomCell, ExecutionBindingIdentity, ExecutionError, ExecutionHost,
    ExecutionLimits, ExecutionRegistryIdentity, ExecutionState, ExecutionStream, ExecutionUsage,
    HostStop, PreparationLimits, PreparedPlan, StorageReservation,
};
use filament_mltl_execution::graph::{
    AtomSlotIdentity, DiscreteAtomSlot, DiscreteExtent, DiscreteGraphInput, DiscreteGraphLimits,
    DiscreteNode, DiscreteNodeKind, PreparedFormulaIdentity, PreparedSubformulaIdentity,
    DISCRETE_GRAPH_V1,
};
#[cfg(feature = "automata")]
use filament_mltl_execution::graph::{DiscreteInterval, DiscreteProfile};
#[cfg(feature = "automata")]
use filament_mltl_execution::property_machine;
use ix_trace_rs::trace;

struct Host {
    cancelled: bool,
    value: bool,
    reads: usize,
}

impl ExecutionHost for Host {
    type Payload = &'static str;

    fn poll_cancel(&mut self) -> Result<(), HostStop<Self::Payload>> {
        if self.cancelled {
            return Err(HostStop::Cancelled("original cancellation"));
        }
        Ok(())
    }

    fn charge_work(&mut self, _units: u64) -> Result<(), HostStop<Self::Payload>> {
        Ok(())
    }

    fn reserve_storage(
        &mut self,
        bytes: u64,
    ) -> Result<StorageReservation, HostStop<Self::Payload>> {
        Ok(StorageReservation::new(bytes, |_| {}))
    }

    fn position_available(&mut self, _position: u64) -> Result<bool, HostStop<Self::Payload>> {
        Ok(true)
    }

    fn read_atom(
        &mut self,
        _position: u64,
        _slot: AtomSlotIdentity,
    ) -> Result<AtomCell, HostStop<Self::Payload>> {
        self.reads += 1;
        Ok(AtomCell::Known(self.value))
    }
}

#[cfg(feature = "automata")]
struct ExactZeroCountLoopAdmission {
    property: filament_mltl_execution::discrete::PreparedPropertyKey,
    root: u64,
    binding: property_machine::TemporalBindingIdentity,
    context: property_machine::TemporalBindingContext,
    target: property_machine::TemporalState,
    allow: bool,
    calls: std::sync::atomic::AtomicUsize,
}

#[cfg(feature = "automata")]
impl property_machine::TemporalLoopAdmission for ExactZeroCountLoopAdmission {
    fn admits(&self, scope: &property_machine::TemporalLoopScope<'_>) -> bool {
        self.calls.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        self.allow
            && scope.property() == self.property
            && scope.root() == self.root
            && scope.binding() == self.binding
            && scope.context() == self.context
            && scope.target() == &self.target
            && scope.target_position() == 0
            && scope.closing_position() == 1
            && matches!(
                scope.closing_observation().closure,
                property_machine::TemporalClosure::Loop { .. }
            )
    }
}

#[trace("FR-006-AC-1", "FR-006-AC-5")]
#[test]
fn one_prepared_property_advances_and_retries_independent_bindings() {
    let subformula = PreparedSubformulaIdentity::new(7);
    let formula = PreparedFormulaIdentity::new(12);
    let registry = ExecutionRegistryIdentity::new(9);
    let nodes = [DiscreteNode {
        occurrence_index: 0,
        subformula,
        kind: DiscreteNodeKind::Atom { slot: 0 },
    }];
    let atom_slots = [DiscreteAtomSlot::new(AtomSlotIdentity::new(5))];
    let extent = DiscreteExtent::Closed { last: 1 };
    let mut host = Host {
        cancelled: false,
        value: true,
        reads: 0,
    };
    let plan = PreparedPlan::prepare(
        DiscreteGraphInput {
            edition: DISCRETE_GRAPH_V1,
            profile: "mltl.closed-trace/v1",
            extent,
            root: 0,
            prepared_formula: formula,
            nodes: &nodes,
            atom_slots: &atom_slots,
        },
        registry,
        PreparationLimits {
            graph: DiscreteGraphLimits {
                max_nodes: 1,
                max_atom_slots: 1,
                max_work: 64,
            },
            max_work: 64,
            max_plan_bytes: 4096,
        },
        &mut host,
    )
    .unwrap();
    let property = plan.property();
    assert_eq!(property.key().registry, registry);
    assert_eq!(property.formula_identity(), formula);
    assert_eq!(property.subformula(0), Some(subformula));
    let stream = ExecutionStream {
        extent,
        origin: 0,
        cutoff: None,
        active: true,
    };
    let limits = ExecutionLimits {
        max_carried_positions: 2,
        max_storage_bytes: 4096,
    };
    let left_binding = ExecutionBindingIdentity::new(1);
    let right_binding = ExecutionBindingIdentity::new(2);
    let mut left = ExecutionState::new(property, left_binding, stream, limits, &mut host).unwrap();
    let mut right =
        ExecutionState::new(property, right_binding, stream, limits, &mut host).unwrap();
    let foreign_plan = PreparedPlan::prepare(
        DiscreteGraphInput {
            edition: DISCRETE_GRAPH_V1,
            profile: "mltl.closed-trace/v1",
            extent,
            root: 0,
            prepared_formula: formula,
            nodes: &nodes,
            atom_slots: &atom_slots,
        },
        ExecutionRegistryIdentity::new(10),
        PreparationLimits {
            graph: DiscreteGraphLimits {
                max_nodes: 1,
                max_atom_slots: 1,
                max_work: 64,
            },
            max_work: 64,
            max_plan_bytes: 4096,
        },
        &mut host,
    )
    .unwrap();
    let reads_before_foreign_use = host.reads;
    assert_eq!(
        left.advance(
            foreign_plan.property(),
            AdvanceInput {
                cursor: 0,
                position: 0,
                progressed: true,
                counted_edge: true,
                active: true,
                #[cfg(feature = "infinite-trace")]
                closes_loop: false,
                #[cfg(feature = "infinite-trace")]
                loop_start: None,
            },
            &mut host
        ),
        Err(ExecutionError::PropertyMismatch)
    );
    assert_eq!(host.reads, reads_before_foreign_use);
    let first = AdvanceInput {
        cursor: 0,
        position: 0,
        progressed: true,
        counted_edge: true,
        active: true,
        #[cfg(feature = "infinite-trace")]
        closes_loop: false,
        #[cfg(feature = "infinite-trace")]
        loop_start: None,
    };
    assert_eq!(
        left.advance(property, first, &mut host),
        Ok(AdvanceResult::Observed)
    );

    let next = AdvanceInput {
        cursor: 1,
        position: 1,
        ..first
    };
    let before: ExecutionUsage = left.usage();
    host.cancelled = true;
    assert_eq!(
        left.advance(property, next, &mut host),
        Err(ExecutionError::Host(HostStop::Cancelled(
            "original cancellation"
        )))
    );
    assert_eq!(left.usage(), before);
    assert_eq!(right.usage().positions, 0);
    host.cancelled = false;
    host.value = false;
    assert_eq!(
        right.advance(property, first, &mut host),
        Ok(AdvanceResult::Observed)
    );
    assert_eq!(
        left.advance(property, next, &mut host),
        Ok(AdvanceResult::Observed)
    );
    assert_eq!(left.binding(), left_binding);
    assert_eq!(right.binding(), right_binding);
    assert_eq!(left.property_key(), right.property_key());
    assert_eq!(left.cell_by_read_order(0, 0), Some(AtomCell::Known(true)));
    assert_eq!(right.cell_by_read_order(0, 0), Some(AtomCell::Known(false)));
    assert_eq!(left.usage().positions, 2);
    assert_eq!(right.usage().positions, 1);
}

#[cfg(feature = "infinite-trace")]
#[trace("FR-006-AC-7")]
#[test]
fn infinite_trace_selection_exposes_the_upstream_provider() {
    assert_eq!(filament_mltl_execution::infinite::FEATURE, "infinite-trace");
    let _: filament_mltl_execution::infinite::EvaluationLimit =
        tl_mltl::infinite::EvaluationLimit::default();
}

#[cfg(feature = "automata")]
#[trace("FR-007-AC-1")]
#[test]
fn bridge_compiles_general_tl_temporal_program_without_host_reads() {
    let _: filament_mltl_execution::discrete::TemporalProgram;
    let atom_slots = [DiscreteAtomSlot::new(AtomSlotIdentity::new(5))];
    let extent = DiscreteExtent::Open { origin: 0 };
    let nodes = [
        DiscreteNode {
            occurrence_index: 0,
            subformula: PreparedSubformulaIdentity::new(20),
            kind: DiscreteNodeKind::Atom { slot: 0 },
        },
        DiscreteNode {
            occurrence_index: 1,
            subformula: PreparedSubformulaIdentity::new(21),
            kind: DiscreteNodeKind::Future {
                interval: DiscreteInterval {
                    start: 1,
                    end: Some(2),
                },
                operand: 0,
            },
        },
        DiscreteNode {
            occurrence_index: 2,
            subformula: PreparedSubformulaIdentity::new(22),
            kind: DiscreteNodeKind::And { left: 0, right: 1 },
        },
    ];
    let mut host = Host {
        cancelled: false,
        value: true,
        reads: 0,
    };
    let plan = PreparedPlan::prepare_with_roots(
        DiscreteGraphInput {
            edition: DISCRETE_GRAPH_V1,
            profile: DiscreteProfile::OnlinePrefixV1.as_str(),
            extent,
            root: 2,
            prepared_formula: PreparedFormulaIdentity::new(20),
            nodes: &nodes,
            atom_slots: &atom_slots,
        },
        ExecutionRegistryIdentity::new(20),
        &[0],
        PreparationLimits {
            graph: DiscreteGraphLimits {
                max_nodes: 3,
                max_atom_slots: 1,
                max_work: 64,
            },
            max_work: 64,
            max_plan_bytes: 4096,
        },
        &mut host,
    )
    .unwrap();
    let property = plan.property();
    let program = property_machine::compile(property).unwrap();

    assert_eq!(program.property_key(), property.key());
    assert!(program.rows().len() >= 6);
    assert_eq!(
        program.acceptance_obligations().len(),
        1,
        "bounded future recurrence is available to the C5 consumer"
    );
    assert_eq!(host.reads, 0);

    let binding = property_machine::TemporalBindingContext {
        stream: filament_mltl_execution::discrete::ExecutionStream {
            extent,
            origin: 0,
            cutoff: None,
            active: true,
        },
        distance: filament_mltl_execution::discrete::DistanceMode::Position,
        activation: property_machine::TemporalActivationMode::Origin,
    };
    let temporal_limits = property_machine::TemporalLimits {
        max_states: 8,
        max_marks: 16,
        max_work: 64,
        max_past_positions: 4,
    };
    let initial = program
        .initial(
            binding,
            property_machine::TemporalObservation {
                position: 0,
                progressed: true,
                counted_edge: false,
                active: true,
                closure: property_machine::TemporalClosure::Open,
                atoms: &[AtomCell::Known(true)],
            },
            temporal_limits,
        )
        .unwrap();
    assert_eq!(initial.len(), 1);
    let independent_binding = property_machine::TemporalBindingContext {
        activation: property_machine::TemporalActivationMode::Each,
        ..binding
    };
    let independent = program
        .initial(
            independent_binding,
            property_machine::TemporalObservation {
                position: 0,
                progressed: true,
                counted_edge: false,
                active: true,
                closure: property_machine::TemporalClosure::Open,
                atoms: &[AtomCell::Known(true)],
            },
            temporal_limits,
        )
        .unwrap();
    assert_ne!(initial[0].state, independent[0].state);
    let independent_state = independent[0].state.clone();
    let next_observation = property_machine::TemporalObservation {
        position: 1,
        progressed: true,
        counted_edge: true,
        active: false,
        closure: property_machine::TemporalClosure::Open,
        atoms: &[AtomCell::Known(true)],
    };
    let next = program
        .advance(&initial[0].state, next_observation, temporal_limits)
        .unwrap();
    assert_eq!(next.len(), 2);
    assert_eq!(
        next,
        program
            .advance(&initial[0].state, next_observation, temporal_limits)
            .unwrap()
    );
    assert_eq!(independent[0].state, independent_state);

    let uncertain_observation = property_machine::TemporalObservation {
        atoms: &[AtomCell::Missing(
            filament_mltl_execution::discrete::AtomCellIdentity::new(71),
        )],
        ..next_observation
    };
    let uncertain = program
        .advance(&initial[0].state, uncertain_observation, temporal_limits)
        .unwrap();
    assert_eq!(
        uncertain
            .iter()
            .map(|transition| transition.marks.clone())
            .collect::<Vec<_>>(),
        vec![
            vec![
                property_machine::TemporalMark::Acceptance {
                    obligation: 0,
                    accepting: true,
                },
                property_machine::TemporalMark::CellResolution {
                    slot: 0,
                    identity: 71,
                    missing: true,
                    value: true,
                },
            ],
            vec![property_machine::TemporalMark::Acceptance {
                obligation: 0,
                accepting: false,
            }],
        ],
        "typed missing-cell resolutions and ordered recurrence marks are preserved"
    );
    let each_activation_observation = property_machine::TemporalObservation {
        active: true,
        ..next_observation
    };
    let independent_next = program
        .advance(
            &independent[0].state,
            each_activation_observation,
            temporal_limits,
        )
        .unwrap();
    assert!(!independent_next.is_empty());
    assert_eq!(
        program.advance(
            &initial[0].state,
            each_activation_observation,
            temporal_limits
        ),
        Err(property_machine::TemporalError::InvalidActivation),
        "an Each activation is distinct from the Origin lane"
    );

    let refused_limits = property_machine::TemporalLimits {
        max_states: 0,
        ..temporal_limits
    };
    assert_eq!(
        program.advance(&initial[0].state, next_observation, refused_limits),
        Err(property_machine::TemporalError::StateLimit)
    );
    assert_eq!(
        program
            .advance(&initial[0].state, next_observation, temporal_limits)
            .unwrap(),
        next
    );

    let counted_binding = property_machine::TemporalBindingContext {
        distance: filament_mltl_execution::discrete::DistanceMode::Counted,
        ..binding
    };
    let counted_initial = program
        .initial(
            counted_binding,
            property_machine::TemporalObservation {
                position: 0,
                progressed: true,
                counted_edge: false,
                active: true,
                closure: property_machine::TemporalClosure::Open,
                atoms: &[AtomCell::Known(true)],
            },
            temporal_limits,
        )
        .unwrap();
    let counted_unprogressed_edge = property_machine::TemporalObservation {
        position: 1,
        progressed: true,
        counted_edge: false,
        active: false,
        closure: property_machine::TemporalClosure::Open,
        atoms: &[AtomCell::Known(true)],
    };
    let counted_state = program
        .advance(
            &counted_initial[0].state,
            counted_unprogressed_edge,
            temporal_limits,
        )
        .unwrap();
    assert!(!counted_state.is_empty());
    let counted_edge = property_machine::TemporalObservation {
        position: 2,
        counted_edge: true,
        ..counted_unprogressed_edge
    };
    let counted_next = program
        .advance(&counted_state[0].state, counted_edge, temporal_limits)
        .unwrap();
    assert!(!counted_next.is_empty());
    let loop_nodes = [DiscreteNode {
        occurrence_index: 0,
        subformula: PreparedSubformulaIdentity::new(40),
        kind: DiscreteNodeKind::True,
    }];
    let loop_plan = PreparedPlan::prepare(
        DiscreteGraphInput {
            edition: DISCRETE_GRAPH_V1,
            profile: DiscreteProfile::InfiniteTraceV1.as_str(),
            extent,
            root: 0,
            prepared_formula: PreparedFormulaIdentity::new(40),
            nodes: &loop_nodes,
            atom_slots: &[],
        },
        ExecutionRegistryIdentity::new(40),
        PreparationLimits {
            graph: DiscreteGraphLimits {
                max_nodes: 1,
                max_atom_slots: 0,
                max_work: 64,
            },
            max_work: 64,
            max_plan_bytes: 4096,
        },
        &mut host,
    )
    .unwrap();
    let loop_program = property_machine::compile(loop_plan.property()).unwrap();
    let loop_binding = property_machine::TemporalBindingContext {
        stream: filament_mltl_execution::discrete::ExecutionStream {
            extent,
            origin: 0,
            cutoff: None,
            active: true,
        },
        distance: filament_mltl_execution::discrete::DistanceMode::Position,
        activation: property_machine::TemporalActivationMode::Origin,
    };
    let loop_initial = loop_program
        .initial(
            loop_binding,
            property_machine::TemporalObservation {
                position: 0,
                progressed: true,
                counted_edge: false,
                active: true,
                closure: property_machine::TemporalClosure::Open,
                atoms: &[],
            },
            temporal_limits,
        )
        .unwrap();
    let loop_next = loop_program
        .advance(
            &loop_initial[0].state,
            property_machine::TemporalObservation {
                position: 1,
                progressed: true,
                counted_edge: true,
                active: false,
                closure: property_machine::TemporalClosure::Loop {
                    target: &loop_initial[0].state,
                },
                atoms: &[],
            },
            temporal_limits,
        )
        .unwrap();
    assert!(!loop_next.is_empty());

    let negative = program
        .initial_with_root(
            5,
            binding,
            property_machine::TemporalObservation {
                position: 0,
                progressed: true,
                counted_edge: false,
                active: true,
                closure: property_machine::TemporalClosure::Open,
                atoms: &[AtomCell::Known(false)],
            },
            temporal_limits,
        )
        .unwrap();
    assert_ne!(initial[0].state, negative[0].state);

    let foreign_plan = PreparedPlan::prepare(
        DiscreteGraphInput {
            edition: DISCRETE_GRAPH_V1,
            profile: DiscreteProfile::OnlinePrefixV1.as_str(),
            extent,
            root: 2,
            prepared_formula: PreparedFormulaIdentity::new(21),
            nodes: &nodes,
            atom_slots: &atom_slots,
        },
        ExecutionRegistryIdentity::new(21),
        PreparationLimits {
            graph: DiscreteGraphLimits {
                max_nodes: 3,
                max_atom_slots: 1,
                max_work: 64,
            },
            max_work: 64,
            max_plan_bytes: 4096,
        },
        &mut host,
    )
    .unwrap();
    let foreign_program = property_machine::compile(foreign_plan.property()).unwrap();
    let foreign_state = foreign_program
        .initial(
            binding,
            property_machine::TemporalObservation {
                position: 0,
                progressed: true,
                counted_edge: false,
                active: true,
                closure: property_machine::TemporalClosure::Open,
                atoms: &[AtomCell::Known(true)],
            },
            temporal_limits,
        )
        .unwrap();
    assert_eq!(
        program.advance(&foreign_state[0].state, next_observation, temporal_limits),
        Err(property_machine::TemporalError::PropertyMismatch)
    );
    let incompatible_context = property_machine::TemporalBindingContext {
        stream: filament_mltl_execution::discrete::ExecutionStream {
            extent: DiscreteExtent::Closed { last: 1 },
            origin: 0,
            cutoff: None,
            active: true,
        },
        ..binding
    };
    assert_eq!(
        program.initial(
            incompatible_context,
            property_machine::TemporalObservation {
                position: 0,
                progressed: true,
                counted_edge: false,
                active: true,
                closure: property_machine::TemporalClosure::Open,
                atoms: &[AtomCell::Known(true)],
            },
            temporal_limits,
        ),
        Err(property_machine::TemporalError::StreamExtentMismatch)
    );

    let past_nodes = [
        DiscreteNode {
            occurrence_index: 0,
            subformula: PreparedSubformulaIdentity::new(30),
            kind: DiscreteNodeKind::Atom { slot: 0 },
        },
        DiscreteNode {
            occurrence_index: 1,
            subformula: PreparedSubformulaIdentity::new(31),
            kind: DiscreteNodeKind::Once {
                interval: DiscreteInterval {
                    start: 0,
                    end: Some(1),
                },
                operand: 0,
            },
        },
    ];
    let past_extent = DiscreteExtent::Closed { last: 1 };
    let past_plan = PreparedPlan::prepare(
        DiscreteGraphInput {
            edition: DISCRETE_GRAPH_V1,
            profile: DiscreteProfile::MixedFiniteV1.as_str(),
            extent: past_extent,
            root: 1,
            prepared_formula: PreparedFormulaIdentity::new(30),
            nodes: &past_nodes,
            atom_slots: &atom_slots,
        },
        ExecutionRegistryIdentity::new(30),
        PreparationLimits {
            graph: DiscreteGraphLimits {
                max_nodes: 2,
                max_atom_slots: 1,
                max_work: 64,
            },
            max_work: 64,
            max_plan_bytes: 4096,
        },
        &mut host,
    )
    .unwrap();
    let past_program = property_machine::compile(past_plan.property()).unwrap();
    let past_binding = property_machine::TemporalBindingContext {
        stream: filament_mltl_execution::discrete::ExecutionStream {
            extent: past_extent,
            origin: 0,
            cutoff: None,
            active: true,
        },
        distance: filament_mltl_execution::discrete::DistanceMode::Position,
        activation: property_machine::TemporalActivationMode::Origin,
    };
    let past_true = past_program
        .initial(
            past_binding,
            property_machine::TemporalObservation {
                position: 0,
                progressed: true,
                counted_edge: false,
                active: true,
                closure: property_machine::TemporalClosure::Open,
                atoms: &[AtomCell::Known(true)],
            },
            temporal_limits,
        )
        .unwrap();
    assert_eq!(past_true.len(), 1);
    let past_next = property_machine::TemporalObservation {
        position: 1,
        progressed: true,
        counted_edge: true,
        active: false,
        closure: property_machine::TemporalClosure::Finite,
        atoms: &[AtomCell::Known(true)],
    };
    let past_true_next = past_program
        .advance(&past_true[0].state, past_next, temporal_limits)
        .unwrap();
    assert_eq!(past_true_next.len(), 1);
    assert_ne!(past_true[0].state, past_true_next[0].state);
}

#[cfg(feature = "automata")]
#[trace("FR-007-AC-1", "FR-007-AC-2")]
#[test]
fn bridge_preserves_distinguishable_past_samples_for_a_later_anchor() {
    let atom_slots = [DiscreteAtomSlot::new(AtomSlotIdentity::new(92))];
    let extent = DiscreteExtent::Closed { last: 1 };
    let nodes = [
        DiscreteNode {
            occurrence_index: 0,
            subformula: PreparedSubformulaIdentity::new(92),
            kind: DiscreteNodeKind::Atom { slot: 0 },
        },
        DiscreteNode {
            occurrence_index: 1,
            subformula: PreparedSubformulaIdentity::new(93),
            kind: DiscreteNodeKind::Once {
                interval: DiscreteInterval {
                    start: 0,
                    end: Some(1),
                },
                operand: 0,
            },
        },
        DiscreteNode {
            occurrence_index: 2,
            subformula: PreparedSubformulaIdentity::new(94),
            kind: DiscreteNodeKind::Future {
                interval: DiscreteInterval {
                    start: 1,
                    end: Some(1),
                },
                operand: 1,
            },
        },
    ];
    let mut host = Host {
        cancelled: false,
        value: false,
        reads: 0,
    };
    let plan = PreparedPlan::prepare(
        DiscreteGraphInput {
            edition: DISCRETE_GRAPH_V1,
            profile: DiscreteProfile::MixedFiniteV1.as_str(),
            extent,
            root: 2,
            prepared_formula: PreparedFormulaIdentity::new(92),
            nodes: &nodes,
            atom_slots: &atom_slots,
        },
        ExecutionRegistryIdentity::new(92),
        PreparationLimits {
            graph: DiscreteGraphLimits {
                max_nodes: 3,
                max_atom_slots: 1,
                max_work: 64,
            },
            max_work: 64,
            max_plan_bytes: 4096,
        },
        &mut host,
    )
    .unwrap();
    let program = property_machine::compile(plan.property()).unwrap();
    let context = property_machine::TemporalBindingContext {
        stream: ExecutionStream {
            extent,
            origin: 0,
            cutoff: None,
            active: true,
        },
        distance: filament_mltl_execution::discrete::DistanceMode::Position,
        activation: property_machine::TemporalActivationMode::Origin,
    };
    let limits = property_machine::TemporalLimits {
        max_states: 8,
        max_marks: 16,
        max_work: 64,
        max_past_positions: 4,
    };
    for (binding, previous, expected_successors) in [(92, true, 1_usize), (93, false, 0_usize)] {
        let binding = property_machine::TemporalBindingIdentity::new(binding);
        let initial = program
            .initial_for_binding(
                program.positive_root(),
                binding,
                context,
                property_machine::TemporalObservation {
                    position: 0,
                    progressed: true,
                    counted_edge: false,
                    active: true,
                    closure: property_machine::TemporalClosure::Open,
                    atoms: &[AtomCell::Known(previous)],
                },
                limits,
            )
            .unwrap();
        assert_eq!(initial.len(), 1, "the future demand is pending at origin");
        let anchored = program
            .advance_for_binding(
                binding,
                &initial[0].state,
                property_machine::TemporalObservation {
                    position: 1,
                    progressed: true,
                    counted_edge: true,
                    active: false,
                    closure: property_machine::TemporalClosure::Finite,
                    atoms: &[AtomCell::Known(false)],
                },
                limits,
            )
            .unwrap();
        assert_eq!(
            anchored.len(),
            expected_successors,
            "Once[0,1] p at row 1 is true iff the retained row 0 sample is true"
        );
    }
}

#[cfg(feature = "automata")]
#[trace("FR-007-AC-2", "FR-007-AC-3")]
#[test]
fn bridge_exposes_host_authorized_zero_count_loop_without_relaxing_bounded_lassos() {
    let atom_slots = [DiscreteAtomSlot::new(AtomSlotIdentity::new(91))];
    let extent = DiscreteExtent::Open { origin: 0 };
    let nodes = [
        DiscreteNode {
            occurrence_index: 0,
            subformula: PreparedSubformulaIdentity::new(91),
            kind: DiscreteNodeKind::Atom { slot: 0 },
        },
        DiscreteNode {
            occurrence_index: 1,
            subformula: PreparedSubformulaIdentity::new(92),
            kind: DiscreteNodeKind::Future {
                interval: DiscreteInterval {
                    start: 0,
                    end: Some(1),
                },
                operand: 0,
            },
        },
    ];
    let mut host = Host {
        cancelled: false,
        value: false,
        reads: 0,
    };
    let plan = PreparedPlan::prepare(
        DiscreteGraphInput {
            edition: DISCRETE_GRAPH_V1,
            profile: DiscreteProfile::MixedFiniteV1.as_str(),
            extent,
            root: 1,
            prepared_formula: PreparedFormulaIdentity::new(91),
            nodes: &nodes,
            atom_slots: &atom_slots,
        },
        ExecutionRegistryIdentity::new(91),
        PreparationLimits {
            graph: DiscreteGraphLimits {
                max_nodes: 2,
                max_atom_slots: 1,
                max_work: 64,
            },
            max_work: 64,
            max_plan_bytes: 4096,
        },
        &mut host,
    )
    .unwrap();
    let property = plan.property();
    let program = property_machine::compile(property).unwrap();
    let context = property_machine::TemporalBindingContext {
        stream: ExecutionStream {
            extent,
            origin: 0,
            cutoff: None,
            active: true,
        },
        distance: filament_mltl_execution::discrete::DistanceMode::Counted,
        activation: property_machine::TemporalActivationMode::Origin,
    };
    let binding = property_machine::TemporalBindingIdentity::new(91);
    let _: filament_mltl_execution::discrete::TemporalBindingIdentity = binding;
    let limits = property_machine::TemporalLimits {
        max_states: 8,
        max_marks: 16,
        max_work: 64,
        max_past_positions: 4,
    };
    let initial = program
        .initial_for_binding(
            program.positive_root(),
            binding,
            context,
            property_machine::TemporalObservation {
                position: 0,
                progressed: true,
                counted_edge: false,
                active: true,
                closure: property_machine::TemporalClosure::Open,
                atoms: &[AtomCell::Known(false)],
            },
            limits,
        )
        .unwrap();
    let closing = property_machine::TemporalObservation {
        position: 1,
        progressed: true,
        counted_edge: false,
        active: false,
        closure: property_machine::TemporalClosure::Loop {
            target: &initial[0].state,
        },
        atoms: &[AtomCell::Known(false)],
    };
    assert_eq!(
        program.advance_for_binding(binding, &initial[0].state, closing, limits),
        Err(property_machine::TemporalError::InvalidClosure),
        "ordinary bounded lassos remain refused"
    );

    let admission = ExactZeroCountLoopAdmission {
        property: property.key(),
        root: program.positive_root(),
        binding,
        context,
        target: initial[0].state.clone(),
        allow: false,
        calls: std::sync::atomic::AtomicUsize::new(0),
    };
    assert_eq!(
        program.advance_checked_loop(
            binding,
            &initial[0].state,
            closing,
            limits,
            &admission,
            None,
        ),
        Err(property_machine::TemporalError::InvalidClosure),
        "the host admission decision is authoritative"
    );
    let mut admission = admission;
    admission.allow = true;
    let admitted = program
        .advance_checked_loop(
            binding,
            &initial[0].state,
            closing,
            limits,
            &admission,
            None,
        )
        .unwrap();
    assert_eq!(admitted.len(), 1);
    assert_eq!(
        admitted[0].marks,
        vec![property_machine::TemporalMark::Acceptance {
            obligation: 0,
            accepting: false,
        }]
    );
    assert_eq!(admitted[0].loop_target, Some(initial[0].state.clone()));
    let calls_before_positive_edge = admission.calls.load(std::sync::atomic::Ordering::SeqCst);
    assert_eq!(
        program.advance_checked_loop(
            binding,
            &initial[0].state,
            property_machine::TemporalObservation {
                counted_edge: true,
                ..closing
            },
            limits,
            &admission,
            None,
        ),
        Err(property_machine::TemporalError::InvalidClosure),
        "a positively counted closing edge is refused before host admission"
    );
    assert_eq!(
        admission.calls.load(std::sync::atomic::Ordering::SeqCst),
        calls_before_positive_edge,
        "TL refuses a positive-count closing edge without consulting the host"
    );
    let _: Option<&dyn property_machine::TemporalCancellation> = None;
}
