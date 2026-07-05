mod error;
mod event;
mod manager;
mod order;
mod request;
mod transitions;
mod venue;
pub mod venue_router;

pub use algo_mm_core::{Reconciliation, VenueHealth, VenueHealthEvent, VenueOrderSnapshot};
pub use error::{ExecutionError, OrderManagerError};
pub use event::OrderEvent;
pub use manager::OrderManager;
pub use order::{LiveOrder, OrderStatus};
pub use request::{
    CancelOrderRequest, GenericCancel, GenericModify, GenericOrder, ModifyOrderRequest,
    OrderRequest, SubmitOrderRequest,
};
pub use venue::{ExecutionVenue, Gateway, RecordingExecutionVenue, VenueExecutionAdapter};
pub use venue_router::{VenueRouter, VenueRouterError};

#[cfg(test)]
mod tests;
