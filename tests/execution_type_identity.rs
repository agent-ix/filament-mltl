use core::any::TypeId;

use filament_mltl::{syntax, tl};
use filament_mltl_execution::{discrete, graph};
use ix_trace_rs::trace;

#[trace("FR-006-AC-4", "FR-006-AC-6")]
#[test]
fn mixed_consumer_uses_the_same_upstream_tl_types() {
    assert_eq!(
        TypeId::of::<discrete::PreparedProperty<'static, 'static>>(),
        TypeId::of::<tl::PreparedProperty<'static, 'static>>()
    );
    assert_eq!(
        TypeId::of::<discrete::ExecutionState<'static, 'static>>(),
        TypeId::of::<tl::ExecutionState<'static, 'static>>()
    );
    assert_eq!(
        TypeId::of::<discrete::PreparedPlan<'static>>(),
        TypeId::of::<tl::PreparedPlan<'static>>()
    );
    assert_eq!(
        TypeId::of::<graph::DiscreteGraphInput<'static>>(),
        TypeId::of::<syntax::formula::discrete::DiscreteGraphInput<'static>>()
    );
}
