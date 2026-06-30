//! `BacktestHarness` — the operator-runnable Phase 4 driver.
//!
//! Pumps a `LiveInput` stream into a `StrategyRunner<VenueRouter, S>`, with
//! one extra step: for `LiveInput::MarketData` packets, the embedded book
//! updates are also forwarded to the configured `SimulatedVenue`'s internal
//! external-book tracker BEFORE the input is dispatched into the runner.
//! That side-channel is how the matching engine learns about external prices
//! so it can fire fills when the recorded book crosses a strategy resting
//! order.
//!
//! Phase 4 supports a single primary venue (the typical Kuru-only setup).
//! Multi-venue backtests can be added in Phase 8/9 by extending the
//! forward-book-updates loop to dispatch by instrument → venue.

use crate::matching_engine::PriceTimePriorityEngine;
use crate::simulated_venue::SimulatedVenue;
use algo_mm_core::VenueId;
use algo_mm_execution::VenueRouter;
use algo_mm_post_trade::PostTradeSink;
use algo_mm_strategy::{LiveInput, StrategyRunner, StrategyRunnerError};
use anyhow::{Context, Result, anyhow};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct BacktestSummary {
    pub inputs_consumed: usize,
    pub market_data_packets_seen: usize,
    pub fills_observed: usize,
}

pub struct BacktestHarness<S: PostTradeSink> {
    runner: StrategyRunner<VenueRouter, S>,
    primary_venue_id: VenueId,
}

impl<S: PostTradeSink> BacktestHarness<S>
where
    S::Error: std::fmt::Debug,
{
    pub fn new(runner: StrategyRunner<VenueRouter, S>, primary_venue_id: VenueId) -> Self {
        Self {
            runner,
            primary_venue_id,
        }
    }

    pub fn runner(&self) -> &StrategyRunner<VenueRouter, S> {
        &self.runner
    }

    pub fn into_runner(self) -> StrategyRunner<VenueRouter, S> {
        self.runner
    }

    /// Step one `LiveInput`. For `MarketData` inputs the sequence is:
    /// 1. Forward embedded book/trade updates to the simulated venue's
    ///    external book — this may produce `Filled` events from book-crossing.
    /// 2. **Drain those fills first** so the engine learns about them before
    ///    the actors react to the new book. Without this, the actor's
    ///    quote-refresh intents (Cancel + new Submit) collide with the
    ///    in-flight Filled events at the `OrderManager`'s state machine.
    /// 3. Dispatch the input into the runner so the engine processes the
    ///    packet through the signal DAG, runs actors, and routes new
    ///    `OrderRequest`s to the venue.
    /// 4. Drain any further venue events (Accepteds, CancelAccepteds, plus
    ///    any submit-time fills from crossing IOCs) back into the engine.
    pub fn step(&mut self, input: LiveInput, summary: &mut BacktestSummary) -> Result<()> {
        if let LiveInput::MarketData(packet) = &input {
            summary.market_data_packets_seen += 1;
            let venue = self
                .runner
                .venue
                .adapter_mut::<SimulatedVenue<PriceTimePriorityEngine>>(&self.primary_venue_id)
                .ok_or_else(|| {
                    anyhow!(
                        "BacktestHarness: no SimulatedVenue<PriceTimePriorityEngine> registered \
                         under venue_id {}",
                        self.primary_venue_id
                    )
                })?;
            for update in packet.updates() {
                if let Some(book_update) = update.as_book_update() {
                    venue.ingest_book_update(update.instrument(), book_update);
                }
                if let Some(trade_update) = update.as_trade_update() {
                    venue.ingest_trade_update(update.instrument(), trade_update);
                }
            }

            // Drain book-crossing fills BEFORE the actors react to the new book.
            let cycles = self
                .runner
                .poll_venue()
                .map_err(runner_error_to_anyhow)
                .context("poll_venue (pre-input fills)")?;
            summary.fills_observed += cycles.iter().filter(|c| c.fill_record.is_some()).count();
        }

        self.runner
            .on_input(input)
            .map_err(runner_error_to_anyhow)
            .context("on_input")?;

        let cycles = self
            .runner
            .poll_venue()
            .map_err(runner_error_to_anyhow)
            .context("poll_venue (post-input)")?;
        summary.fills_observed += cycles.iter().filter(|c| c.fill_record.is_some()).count();

        summary.inputs_consumed += 1;
        Ok(())
    }

    pub fn run<I>(mut self, inputs: I) -> Result<BacktestSummary>
    where
        I: IntoIterator<Item = LiveInput>,
    {
        let mut summary = BacktestSummary::default();
        for input in inputs {
            self.step(input, &mut summary)?;
        }
        Ok(summary)
    }
}

fn runner_error_to_anyhow<E: std::fmt::Debug>(err: StrategyRunnerError<E>) -> anyhow::Error {
    anyhow!("StrategyRunnerError: {err:?}")
}
