//! Deterministic Kuru-only backtest harness for `algo-trading`.
//!
//! The migration plan's first-milestone gate: drive the same `StrategyEngine`
//! the live bot will eventually run, from historical Avro fixtures, through a
//! `SimulatedVenue` whose `MatchingEngine` produces deterministic order events.
//!
//! This crate's surface:
//! - `MatchingEngine` trait + `PriceTimePriorityEngine` impl (book-crossing
//!   fill semantics; queue priority and trade-driven fills are Phase 6).
//! - `SimulatedVenue<M>` implementing `VenueExecutionAdapter`.
//! - `BacktestHarness<S>` driving a `StrategyRunner<VenueRouter, S>` from a
//!   `LiveInput` iterator.
//! - `strategy_backtest` operator-runnable binary (`src/bin/`).

pub mod harness;
pub mod matching_engine;
pub mod replay;
pub mod simulated_venue;

pub use harness::{BacktestHarness, BacktestSummary};
pub use matching_engine::{MatchingEngine, PriceTimePriorityEngine};
pub use replay::load_replay_inputs;
pub use simulated_venue::SimulatedVenue;
