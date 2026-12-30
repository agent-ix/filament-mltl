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
use filament_mltl_execution::property_machine::{
    self, ActivationMode, BindingClass, SelectionError,
};
use ix_trace_rs::trace;
#[cfg(feature = "automata")]
use tl_mltl::discrete::ResidualInstruction;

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
fn bridge_selects_only_tl_admitted_residual_properties() {
    let atom_slots = [DiscreteAtomSlot::new(AtomSlotIdentity::new(5))];
    let extent = DiscreteExtent::Open { origin: 0 };
    let future_nodes = [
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
    ];
    let mut host = Host {
        cancelled: false,
        value: true,
        reads: 0,
    };
    let plan = PreparedPlan::prepare(
        DiscreteGraphInput {
            edition: DISCRETE_GRAPH_V1,
            profile: DiscreteProfile::OnlinePrefixV1.as_str(),
            extent,
            root: 1,
            prepared_formula: PreparedFormulaIdentity::new(20),
            nodes: &future_nodes,
            atom_slots: &atom_slots,
        },
        ExecutionRegistryIdentity::new(20),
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
    let positional_origin = BindingClass {
        distance: filament_mltl_execution::discrete::DistanceMode::Position,
        activation: ActivationMode::Origin,
    };
    let program = property_machine::select(property, positional_origin).unwrap();

    assert_eq!(program.property_key(), property.key());
    assert_eq!(
        program.instruction(),
        ResidualInstruction::ExistsOverPositions {
            atom: AtomSlotIdentity::new(5),
            start: 1,
            end: 2,
        }
    );
    assert_eq!(host.reads, 0);

    let compound_nodes = [
        future_nodes[0],
        DiscreteNode {
            occurrence_index: 1,
            subformula: PreparedSubformulaIdentity::new(22),
            kind: DiscreteNodeKind::Not { operand: 0 },
        },
        DiscreteNode {
            occurrence_index: 2,
            subformula: PreparedSubformulaIdentity::new(23),
            kind: DiscreteNodeKind::Future {
                interval: DiscreteInterval {
                    start: 1,
                    end: Some(2),
                },
                operand: 1,
            },
        },
    ];
    let unsupported_plan = PreparedPlan::prepare(
        DiscreteGraphInput {
            edition: DISCRETE_GRAPH_V1,
            profile: DiscreteProfile::OnlinePrefixV1.as_str(),
            extent,
            root: 2,
            prepared_formula: PreparedFormulaIdentity::new(24),
            nodes: &compound_nodes,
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

    assert!(matches!(
        property_machine::select(unsupported_plan.property(), positional_origin),
        Err(SelectionError::UnsupportedClass)
    ));

    assert!(matches!(
        property_machine::select(
            property,
            BindingClass {
                distance: filament_mltl_execution::discrete::DistanceMode::Counted,
                activation: ActivationMode::Origin,
            }
        ),
        Err(SelectionError::UnsupportedClass)
    ));
    assert!(matches!(
        property_machine::select(
            property,
            BindingClass {
                distance: filament_mltl_execution::discrete::DistanceMode::Position,
                activation: ActivationMode::Each,
            }
        ),
        Err(SelectionError::UnsupportedClass)
    ));
    assert_eq!(host.reads, 0);
}

#[cfg(all(feature = "automata", feature = "infinite-trace"))]
#[trace("FR-007-AC-1")]
#[test]
fn bridge_selects_admitted_open_safety_property() {
    let atom_slots = [DiscreteAtomSlot::new(AtomSlotIdentity::new(5))];
    let nodes = [
        DiscreteNode {
            occurrence_index: 0,
            subformula: PreparedSubformulaIdentity::new(30),
            kind: DiscreteNodeKind::Atom { slot: 0 },
        },
        DiscreteNode {
            occurrence_index: 1,
            subformula: PreparedSubformulaIdentity::new(31),
            kind: DiscreteNodeKind::Globally {
                interval: DiscreteInterval {
                    start: 0,
                    end: None,
                },
                operand: 0,
            },
        },
    ];
    let mut host = Host {
        cancelled: false,
        value: true,
        reads: 0,
    };
    let plan = PreparedPlan::prepare(
        DiscreteGraphInput {
            edition: DISCRETE_GRAPH_V1,
            profile: DiscreteProfile::InfiniteTraceV1.as_str(),
            extent: DiscreteExtent::Open { origin: 0 },
            root: 1,
            prepared_formula: PreparedFormulaIdentity::new(31),
            nodes: &nodes,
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

    let program = property_machine::select(
        plan.property(),
        BindingClass {
            distance: filament_mltl_execution::discrete::DistanceMode::Position,
            activation: ActivationMode::Origin,
        },
    )
    .unwrap();
    assert_eq!(
        program.instruction(),
        ResidualInstruction::ForAllOpenPositions {
            atom: AtomSlotIdentity::new(5)
        }
    );
    assert_eq!(host.reads, 0);
}
