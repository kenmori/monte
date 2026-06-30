//! `LiveInput` — the unified input shape every harness (Live and Backtest)
//! consumes. Each variant corresponds to one of `StrategyEngine`'s entry points;
//! `StrategyRunner::on_input` (in `runner.rs`) match-dispatches a `LiveInput`
//! to the appropriate `on_*` method.
//!
//! The migration plan originally placed this type under `crates/live`, but
//! Phase 4's `BacktestHarness` consumes it and lands before `crates/live`
//! exists. Placing the enum in `crates/strategy` lets both harness crates
//! (`crates/backtest`, future `crates/live`) import a common type with the
//! smallest blast radius, since strategy already owns every dispatch target.

use crate::MarketDataPacket;
use algo_mm_config::StrategyConfig;
use algo_mm_core::{
    GasBalanceUpdate, PositionSnapshot, Reconciliation, ReferencePriceTick, Timestamp,
    VenueHealthEvent,
};
use algo_mm_execution::OrderEvent;

#[derive(Clone, Debug)]
pub enum LiveInput {
    MarketData(MarketDataPacket),
    OrderEvent(OrderEvent),
    PositionSnapshot(PositionSnapshot),
    ReferencePrice(ReferencePriceTick),
    GasBalance(GasBalanceUpdate),
    ConfigUpdate(StrategyConfig),
    Tick(Timestamp),
    VenueHealth(VenueHealthEvent),
    Reconciliation(Reconciliation),
}
