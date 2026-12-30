use filament_mltl_execution::{discrete, graph};
use ix_trace_rs::trace;

struct ConsumerHost {
    binding: discrete::ExecutionBindingIdentity,
}

impl discrete::ExecutionHost for ConsumerHost {
    type Payload = &'static str;

    fn poll_cancel(&mut self) -> Result<(), discrete::HostStop<Self::Payload>> {
        Ok(())
    }

    fn charge_work(&mut self, _units: u64) -> Result<(), discrete::HostStop<Self::Payload>> {
        Ok(())
    }

    fn reserve_storage(
        &mut self,
        bytes: u64,
    ) -> Result<discrete::StorageReservation, discrete::HostStop<Self::Payload>> {
        Ok(discrete::StorageReservation::new(bytes, |_| {}))
    }

    fn position_available(
        &mut self,
        _position: u64,
    ) -> Result<bool, discrete::HostStop<Self::Payload>> {
        Ok(true)
    }

    fn read_atom(
        &mut self,
        _position: u64,
        _slot: graph::AtomSlotIdentity,
    ) -> Result<discrete::AtomCell, discrete::HostStop<Self::Payload>> {
        Ok(discrete::AtomCell::Known(true))
    }
}

impl discrete::ExecutionRestoreHost for ConsumerHost {
    fn authenticate_carry(
        &mut self,
        property: discrete::PreparedProperty<'_, '_>,
        binding: discrete::ExecutionBindingIdentity,
        carry: &discrete::ExecutionCarryInput<'_>,
    ) -> Result<(), discrete::HostStop<Self::Payload>> {
        assert_eq!(binding, self.binding);
        assert_eq!(carry.header.formula, property.formula_identity());
        assert_eq!(carry.header.profile, property.key().profile);
        Ok(())
    }
}

#[trace("FR-006-AC-5", "FR-007-AC-5")]
#[test]
fn outside_consumer_evaluates_fairness_and_restores_exact_execution_types() {
    let extent = graph::DiscreteExtent::Closed { last: 1 };
    let nodes = [graph::DiscreteNode {
        occurrence_index: 0,
        subformula: graph::PreparedSubformulaIdentity::new(101),
        kind: graph::DiscreteNodeKind::True,
    }];
    let binding = discrete::ExecutionBindingIdentity::new(101);
    let mut host = ConsumerHost { binding };
    let plan = discrete::PreparedPlan::prepare(
        graph::DiscreteGraphInput {
            edition: graph::DISCRETE_GRAPH_V1,
            profile: graph::DiscreteProfile::MixedFiniteV1.as_str(),
            extent,
            root: 0,
            prepared_formula: graph::PreparedFormulaIdentity::new(101),
            nodes: &nodes,
            atom_slots: &[],
        },
        discrete::ExecutionRegistryIdentity::new(101),
        discrete::PreparationLimits {
            graph: graph::DiscreteGraphLimits {
                max_nodes: 1,
                max_atom_slots: 0,
                max_work: 16,
            },
            max_work: 16,
            max_plan_bytes: 2048,
        },
        &mut host,
    )
    .unwrap();
    let property = plan.property();
    let stream = discrete::ExecutionStream {
        extent,
        origin: 0,
        cutoff: None,
        active: true,
    };
    let limits = discrete::ExecutionLimits {
        max_carried_positions: 2,
        max_storage_bytes: 4096,
    };
    let mut state =
        discrete::ExecutionState::new(property, binding, stream, limits, &mut host).unwrap();
    for (cursor, position, counted_edge, active) in [(0, 0, false, true), (1, 1, true, false)] {
        state
            .advance(
                property,
                discrete::AdvanceInput {
                    cursor,
                    position,
                    progressed: true,
                    counted_edge,
                    active,
                    #[cfg(feature = "infinite-trace")]
                    closes_loop: false,
                    #[cfg(feature = "infinite-trace")]
                    loop_start: None,
                },
                &mut host,
            )
            .unwrap();
    }
    let first = state.carry_row(0).unwrap().0;
    let second = state.carry_row(1).unwrap().0;
    let rows = [first, second];
    let restored = discrete::ExecutionState::restore(
        property,
        binding,
        stream,
        limits,
        discrete::ExecutionCarryInput {
            header: state.carry_header(),
            rows: &rows,
            cells: &[],
        },
        &mut host,
    )
    .unwrap();
    let limits = discrete::DiscreteEvaluationLimits {
        max_diagnostic_polls: 1,
        max_work: 128,
        max_completions: 8,
        max_scratch_bytes: 4096,
    };
    let ordinary = discrete::evaluate_at(
        property,
        &restored,
        0,
        discrete::DistanceMode::Position,
        limits,
        &mut host,
    )
    .unwrap();
    let fair = discrete::evaluate_at_with_fairness(
        property,
        &restored,
        0,
        &[],
        discrete::DistanceMode::Position,
        limits,
        &mut host,
    )
    .unwrap();
    for evaluation in [ordinary, fair] {
        assert_eq!(evaluation.completed.len(), 1);
        assert_eq!(
            evaluation.completed[0].possibilities,
            discrete::DiscreteEvaluationPossibilities::True
        );
    }
}
