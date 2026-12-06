//! Bridges tl-mltl's TL-owned evaluation types to filament-observation's
//! owner-assertion views. The one deliberate exception to tl-mltl's
//! independence from the Filament ecosystem.
//!
//! This crate ports `tl-mltl`'s `wire::request`, `wire::observation` (as
//! [`dispatch`]), `wire::report`, and `mapping::contract_ir` modules
//! (TL-178/TL-175). See `spec/spec.md` (MRS-001) and FR-001..FR-003 for the
//! governing requirements.

#![warn(missing_docs)]

pub mod census;
pub mod contract_ir;
pub mod dispatch;
pub mod owner_error;
pub mod report;
pub mod request;

pub use owner_error::{OwnerReadError, OwnerReadErrorCode};

/// Observation authority types accepted by the request API.
pub use filament_observation::authority as observation_authority;
/// Temporal evaluator and trace types selected by this crate.
pub use tl_mltl as tl;
/// Formula and proposition-map types accepted by the request API.
pub use tl_syntax as syntax;
