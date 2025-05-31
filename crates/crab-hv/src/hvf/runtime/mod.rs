//! HVF runtime execution and VM lifecycle management

pub mod exit_handler;

// Re-export main runtime components
pub use exit_handler::{
    ExitHandler, ExitInfo, 
    HV_EXIT_REASON_CANCELED, HV_EXIT_REASON_EXCEPTION, 
    HV_EXIT_REASON_VTIMER_ACTIVATED, HV_EXIT_REASON_UNKNOWN,
    EC_DATA_ABORT_LOWER_EL, EC_DATA_ABORT_SAME_EL
};