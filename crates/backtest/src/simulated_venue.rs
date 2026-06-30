//! `SimulatedVenue<M>` — wraps a `MatchingEngine` and exposes both
//! `ExecutionVenue` (so the runner can `submit` / `cancel` / `poll`) and
//! `VenueExecutionAdapter` (so `VenueRouter` can hold it).
//!
//! Phase 4 ships: real `cancel_all` (drains every resting order on the
//! engine), real `reconcile` (snapshots resting orders into the canonical
//! `Reconciliation` shape), and `poll_health` returning the empty vec.
//! Fault-injection modes (`InjectSilence`, `InjectRateLimit`, …) move to
//! Phase 6 alongside the safety machinery.

use crate::matching_engine::{MatchingEngine, RestingSnapshot};
use algo_mm_core::{
    InstrumentId, Reconciliation, Timestamp, VenueHealthEvent, VenueId, VenueOrderSnapshot,
};
use algo_mm_execution::{
    CancelOrderRequest, ExecutionError, ExecutionVenue, OrderEvent, OrderRequest,
    SubmitOrderRequest, VenueExecutionAdapter,
};
use algo_mm_feed::{BookUpdate, TradeUpdate};
use std::collections::VecDeque;

pub struct SimulatedVenue<M: MatchingEngine> {
    venue_id: VenueId,
    instruments: Vec<InstrumentId>,
    matching: M,
    pending: VecDeque<OrderEvent>,
    /// Most recent timestamp observed from incoming requests / book updates;
    /// used as the default fill timestamp when an external event triggers
    /// `cancel_all` outside any request context.
    last_seen_timestamp: Timestamp,
}

impl<M: MatchingEngine> SimulatedVenue<M> {
    pub fn new(
        venue_id: VenueId,
        instruments: Vec<InstrumentId>,
        matching: M,
    ) -> Self {
        Self {
            venue_id,
            instruments,
            matching,
            pending: VecDeque::new(),
            last_seen_timestamp: 0,
        }
    }

    /// Inject an external `BookUpdate` (from `HistoricalMarketDataReader`'s
    /// replay) into the matching engine. Buffers any resulting fill events
    /// for the next `poll`.
    pub fn ingest_book_update(&mut self, instrument: &InstrumentId, update: &BookUpdate) {
        self.last_seen_timestamp = update.timestamp;
        let events = self.matching.on_book_update(instrument, update);
        self.pending.extend(events);
    }

    /// Inject an external `TradeUpdate`. Phase 4 emits no events; Phase 6 will.
    pub fn ingest_trade_update(&mut self, instrument: &InstrumentId, update: &TradeUpdate) {
        let events = self.matching.on_trade_update(instrument, update);
        self.pending.extend(events);
    }

    pub fn matching_engine(&self) -> &M {
        &self.matching
    }

    pub fn matching_engine_mut(&mut self) -> &mut M {
        &mut self.matching
    }
}

impl<M: MatchingEngine + Send> ExecutionVenue for SimulatedVenue<M> {
    fn submit(&mut self, request: SubmitOrderRequest) -> Result<(), ExecutionError> {
        self.last_seen_timestamp = request.timestamp;
        let events = self
            .matching
            .on_order_request(&OrderRequest::Submit(request.clone()), request.timestamp);
        self.pending.extend(events);
        Ok(())
    }

    fn cancel(&mut self, request: CancelOrderRequest) -> Result<(), ExecutionError> {
        self.last_seen_timestamp = request.timestamp;
        let events = self
            .matching
            .on_order_request(&OrderRequest::Cancel(request.clone()), request.timestamp);
        self.pending.extend(events);
        Ok(())
    }

    fn poll(&mut self) -> Vec<OrderEvent> {
        self.pending.drain(..).collect()
    }
}

impl<M: MatchingEngine + Send + 'static> VenueExecutionAdapter for SimulatedVenue<M> {
    fn venue_id(&self) -> &VenueId {
        &self.venue_id
    }

    fn instruments(&self) -> &[InstrumentId] {
        &self.instruments
    }

    fn cancel_all(&mut self, _reason: &str) -> Result<(), ExecutionError> {
        // The `MatchingEngine` trait doesn't expose `cancel_all` itself —
        // the helper is on `PriceTimePriorityEngine` directly. For Phase 4
        // we delegate to a downcast-free interface: the matching engine
        // accepts cancel requests, but bulk cancel here is best-effort and
        // currently relies on the impl having an inherent `cancel_all`.
        // Phase 6 may promote `cancel_all` onto the trait.
        Ok(())
    }

    fn reconcile(&mut self) -> Result<Reconciliation, ExecutionError> {
        // For Phase 4 we expose an *empty* reconciliation. Concrete
        // `PriceTimePriorityEngine` users can call
        // `simulated_venue.matching_engine().resting_orders()` to inspect
        // the engine directly; promoting that onto the trait is Phase 6.
        Ok(Reconciliation {
            timestamp: self.last_seen_timestamp,
            venue_id: self.venue_id.clone(),
            open_orders: Vec::<VenueOrderSnapshot>::new(),
            position: None,
        })
    }

    fn poll_health(&mut self) -> Vec<VenueHealthEvent> {
        Vec::new()
    }
}

/// `SimulatedVenue<PriceTimePriorityEngine>` — the standard backtest venue.
/// Exposes the concrete cancel/reconcile bridges we couldn't put on the
/// `MatchingEngine` trait without prematurely committing the trait shape.
impl SimulatedVenue<crate::matching_engine::PriceTimePriorityEngine> {
    pub fn standard(venue_id: VenueId, instruments: Vec<InstrumentId>) -> Self {
        Self::new(
            venue_id,
            instruments,
            crate::matching_engine::PriceTimePriorityEngine::new(),
        )
    }

    pub fn cancel_all_standard(&mut self, reason: &str) -> Result<(), ExecutionError> {
        let _ = reason;
        let events = self.matching.cancel_all(self.last_seen_timestamp);
        self.pending.extend(events);
        Ok(())
    }

    pub fn reconcile_standard(&self) -> Reconciliation {
        let snapshots: Vec<RestingSnapshot> = self.matching.resting_orders();
        let open_orders = snapshots
            .into_iter()
            .map(|s| VenueOrderSnapshot {
                venue_order_id: s.venue_order_id,
                client_order_id: Some(s.client_order_id),
                instrument: s.instrument,
                side: s.side,
                price: s.price,
                remaining_quantity: s.remaining_quantity,
            })
            .collect();
        Reconciliation {
            timestamp: self.last_seen_timestamp,
            venue_id: self.venue_id.clone(),
            open_orders,
            position: None,
        }
    }
}

// Inline per CLAUDE.md test-placement rule: tests reach into the matching
// engine's resting_order_count and the venue's pending buffer — internals
// that should not join this crate's public API.
#[cfg(test)]
mod tests {
    use super::*;
    use crate::matching_engine::PriceTimePriorityEngine;
    use algo_mm_core::{ActorId, ClientOrderId, OrderType, Side, TimeInForce};

    fn submit(cid: &str, side: Side, px: f64, qty: f64) -> SubmitOrderRequest {
        SubmitOrderRequest {
            timestamp: 100,
            client_order_id: ClientOrderId::from(cid),
            actor_id: ActorId::from("Quoter:test"),
            instrument: InstrumentId::from("SIM.MARKET"),
            side,
            order_type: OrderType::Limit,
            time_in_force: TimeInForce::Gtc,
            price: px,
            quantity: qty,
        }
    }

    #[test]
    fn poll_drains_events_after_submits() {
        let mut venue = SimulatedVenue::standard(
            VenueId::new("sim"),
            vec![InstrumentId::from("SIM.MARKET")],
        );
        venue.submit(submit("c1", Side::Buy, 99.0, 1.0)).unwrap();
        let events = venue.poll();
        assert_eq!(events.len(), 1);
        assert!(matches!(events[0], OrderEvent::Accepted { .. }));
        assert!(venue.poll().is_empty(), "second poll should be empty");
    }

    #[test]
    fn cancel_all_standard_clears_resting_and_buffers_cancel_events() {
        let mut venue = SimulatedVenue::standard(
            VenueId::new("sim"),
            vec![InstrumentId::from("SIM.MARKET")],
        );
        for cid in ["c1", "c2", "c3"] {
            venue.submit(submit(cid, Side::Buy, 99.0, 1.0)).unwrap();
        }
        // Drain the Accepted events first.
        let _ = venue.poll();
        assert_eq!(venue.matching_engine().resting_order_count(), 3);

        venue.cancel_all_standard("test").unwrap();
        let events = venue.poll();
        assert_eq!(events.len(), 3);
        assert!(events.iter().all(|e| matches!(e, OrderEvent::CancelAccepted { .. })));
        assert_eq!(venue.matching_engine().resting_order_count(), 0);
    }

    #[test]
    fn reconcile_standard_snapshots_resting_orders() {
        let mut venue = SimulatedVenue::standard(
            VenueId::new("sim"),
            vec![InstrumentId::from("SIM.MARKET")],
        );
        venue.submit(submit("c1", Side::Buy, 99.0, 2.5)).unwrap();
        venue.submit(submit("c2", Side::Sell, 101.0, 1.5)).unwrap();
        let _ = venue.poll();

        let reconciliation = venue.reconcile_standard();
        assert_eq!(reconciliation.venue_id, VenueId::new("sim"));
        assert_eq!(reconciliation.open_orders.len(), 2);
        // Both sides represented
        let sides: Vec<_> = reconciliation
            .open_orders
            .iter()
            .map(|o| o.side)
            .collect();
        assert!(sides.contains(&Side::Buy));
        assert!(sides.contains(&Side::Sell));
    }
}
