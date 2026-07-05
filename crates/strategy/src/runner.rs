use crate::{
    LiveInput, MarketDataPacket, StrategyEngine, StrategyEngineCycle, StrategyEngineOrderEventCycle,
};
use algo_mm_config::StrategyConfig;
use algo_mm_core::{
    GasBalanceUpdate, InstrumentId, PositionSnapshot, Reconciliation, ReferencePriceTick,
    Timestamp, VenueHealthEvent,
};
use algo_mm_execution::{
    ExecutionError, ExecutionVenue, OrderEvent, OrderManagerError, OrderRequest,
};
use algo_mm_feed::{BookUpdate, TradeUpdate};
use algo_mm_post_trade::{ActionRecord, PostTradeSink};

pub struct StrategyRunner<V, S> {
    pub engine: StrategyEngine,
    pub venue: V,
    pub post_trade_sink: S,
}

#[derive(Debug)]
pub enum StrategyRunnerError<SinkError> {
    Strategy(OrderManagerError),
    Venue(ExecutionError),
    PostTrade(SinkError),
}

impl<SinkError> From<OrderManagerError> for StrategyRunnerError<SinkError> {
    fn from(error: OrderManagerError) -> Self {
        Self::Strategy(error)
    }
}

impl<SinkError> From<ExecutionError> for StrategyRunnerError<SinkError> {
    fn from(error: ExecutionError) -> Self {
        Self::Venue(error)
    }
}

impl<V, S> StrategyRunner<V, S>
where
    V: ExecutionVenue,
    S: PostTradeSink,
{
    pub fn new(engine: StrategyEngine, venue: V, post_trade_sink: S) -> Self {
        Self {
            engine,
            venue,
            post_trade_sink,
        }
    }

    pub fn on_book_update(
        &mut self,
        instrument: impl Into<InstrumentId>,
        update: BookUpdate,
    ) -> Result<StrategyEngineCycle, StrategyRunnerError<S::Error>> {
        let cycle = self.engine.on_book_update(instrument, update)?;
        self.handle_market_data_cycle_outputs(&cycle)?;
        Ok(cycle)
    }

    pub fn on_trade_update(
        &mut self,
        instrument: impl Into<InstrumentId>,
        update: TradeUpdate,
    ) -> Result<StrategyEngineCycle, StrategyRunnerError<S::Error>> {
        let cycle = self.engine.on_trade_update(instrument, update)?;
        self.handle_market_data_cycle_outputs(&cycle)?;
        Ok(cycle)
    }

    pub fn on_market_data_packet(
        &mut self,
        packet: MarketDataPacket,
    ) -> Result<StrategyEngineCycle, StrategyRunnerError<S::Error>> {
        let cycle = self.engine.on_market_data_packet(packet)?;
        self.handle_market_data_cycle_outputs(&cycle)?;
        Ok(cycle)
    }

    pub fn on_market_data_packet_with_start_time(
        &mut self,
        packet: MarketDataPacket,
        start_ns: Timestamp,
    ) -> Result<StrategyEngineCycle, StrategyRunnerError<S::Error>> {
        let cycle = self
            .engine
            .on_market_data_packet_with_start_time(packet, start_ns)?;
        self.handle_market_data_cycle_outputs(&cycle)?;
        Ok(cycle)
    }

    pub fn on_time_clock(
        &mut self,
        timestamp: Timestamp,
    ) -> Result<StrategyEngineCycle, StrategyRunnerError<S::Error>> {
        let cycle = self.engine.on_time_clock(timestamp)?;
        self.handle_market_data_cycle_outputs(&cycle)?;
        Ok(cycle)
    }

    pub fn on_time_clock_with_start_time(
        &mut self,
        timestamp: Timestamp,
        start_ns: Timestamp,
    ) -> Result<StrategyEngineCycle, StrategyRunnerError<S::Error>> {
        let cycle = self
            .engine
            .on_time_clock_with_start_time(timestamp, start_ns)?;
        self.handle_market_data_cycle_outputs(&cycle)?;
        Ok(cycle)
    }

    pub fn on_order_event(
        &mut self,
        event: OrderEvent,
    ) -> Result<StrategyEngineOrderEventCycle, StrategyRunnerError<S::Error>> {
        let cycle = self.engine.on_order_event(event)?;
        self.handle_order_event_cycle_outputs(&cycle)?;
        Ok(cycle)
    }

    pub fn poll_venue(
        &mut self,
    ) -> Result<Vec<StrategyEngineOrderEventCycle>, StrategyRunnerError<S::Error>> {
        let mut cycles = Vec::new();
        for event in self.venue.poll() {
            cycles.push(self.on_order_event(event)?);
        }
        Ok(cycles)
    }

    pub fn on_position_snapshot(
        &mut self,
        snapshot: PositionSnapshot,
    ) -> Result<StrategyEngineCycle, StrategyRunnerError<S::Error>> {
        let cycle = self.engine.on_position_snapshot(snapshot)?;
        self.handle_market_data_cycle_outputs(&cycle)?;
        Ok(cycle)
    }

    pub fn on_reference_price(
        &mut self,
        tick: ReferencePriceTick,
    ) -> Result<StrategyEngineCycle, StrategyRunnerError<S::Error>> {
        let cycle = self.engine.on_reference_price(tick)?;
        self.handle_market_data_cycle_outputs(&cycle)?;
        Ok(cycle)
    }

    pub fn on_tick(
        &mut self,
        timestamp: Timestamp,
    ) -> Result<StrategyEngineCycle, StrategyRunnerError<S::Error>> {
        let cycle = self.engine.on_tick(timestamp)?;
        self.handle_market_data_cycle_outputs(&cycle)?;
        Ok(cycle)
    }

    pub fn on_venue_health(
        &mut self,
        event: VenueHealthEvent,
    ) -> Result<StrategyEngineCycle, StrategyRunnerError<S::Error>> {
        let cycle = self.engine.on_venue_health(event)?;
        self.handle_market_data_cycle_outputs(&cycle)?;
        Ok(cycle)
    }

    pub fn on_reconciliation(
        &mut self,
        reconciliation: Reconciliation,
    ) -> Result<StrategyEngineCycle, StrategyRunnerError<S::Error>> {
        let cycle = self.engine.on_reconciliation(reconciliation)?;
        self.handle_market_data_cycle_outputs(&cycle)?;
        Ok(cycle)
    }

    pub fn on_config_update(
        &mut self,
        config: StrategyConfig,
    ) -> Result<StrategyEngineCycle, StrategyRunnerError<S::Error>> {
        let cycle = self.engine.on_config_update(config)?;
        self.handle_market_data_cycle_outputs(&cycle)?;
        Ok(cycle)
    }

    pub fn on_gas_balance(
        &mut self,
        update: GasBalanceUpdate,
    ) -> Result<StrategyEngineCycle, StrategyRunnerError<S::Error>> {
        let cycle = self.engine.on_gas_balance(update)?;
        self.handle_market_data_cycle_outputs(&cycle)?;
        Ok(cycle)
    }

    /// Dispatch a `LiveInput` to the appropriate `on_*` method. Used by both
    /// `BacktestHarness` (Phase 4) and `LiveHarness` (Phase 5). Returns `()`
    /// because cycle outputs (`order_requests`, `action_records`, `fill_record`)
    /// are already routed to the venue / post-trade sink inside the wrapped
    /// `on_*` methods.
    pub fn on_input(&mut self, input: LiveInput) -> Result<(), StrategyRunnerError<S::Error>> {
        match input {
            LiveInput::MarketData(packet) => {
                self.on_market_data_packet(packet)?;
            }
            LiveInput::OrderEvent(event) => {
                self.on_order_event(event)?;
            }
            LiveInput::PositionSnapshot(snap) => {
                self.on_position_snapshot(snap)?;
            }
            LiveInput::ReferencePrice(tick) => {
                self.on_reference_price(tick)?;
            }
            LiveInput::GasBalance(update) => {
                self.on_gas_balance(update)?;
            }
            LiveInput::ConfigUpdate(cfg) => {
                self.on_config_update(cfg)?;
            }
            LiveInput::Tick(ts) => {
                self.on_tick(ts)?;
            }
            LiveInput::VenueHealth(event) => {
                self.on_venue_health(event)?;
            }
            LiveInput::Reconciliation(reconciliation) => {
                self.on_reconciliation(reconciliation)?;
            }
        }
        Ok(())
    }

    fn handle_market_data_cycle_outputs(
        &mut self,
        cycle: &StrategyEngineCycle,
    ) -> Result<(), StrategyRunnerError<S::Error>> {
        self.send_requests(&cycle.order_requests)?;
        self.write_action_records(&cycle.action_records)?;
        Ok(())
    }

    fn handle_order_event_cycle_outputs(
        &mut self,
        cycle: &StrategyEngineOrderEventCycle,
    ) -> Result<(), StrategyRunnerError<S::Error>> {
        if let Some(fill_record) = &cycle.fill_record {
            self.post_trade_sink
                .write_fill(fill_record.clone())
                .map_err(StrategyRunnerError::PostTrade)?;
        }
        self.send_requests(&cycle.order_requests)?;
        self.write_action_records(&cycle.action_records)?;
        Ok(())
    }

    fn send_requests(
        &mut self,
        requests: &[OrderRequest],
    ) -> Result<(), StrategyRunnerError<S::Error>> {
        for request in requests {
            self.venue.send(request.clone())?;
        }
        Ok(())
    }

    fn write_action_records(
        &mut self,
        records: &[ActionRecord],
    ) -> Result<(), StrategyRunnerError<S::Error>> {
        for record in records {
            self.post_trade_sink
                .write_action(record.clone())
                .map_err(StrategyRunnerError::PostTrade)?;
        }
        Ok(())
    }
}
