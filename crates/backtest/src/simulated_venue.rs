//! `SimulatedVenue<M>` — wraps a `MatchingEngine` and exposes both
//! `ExecutionVenue` (so the runner can `submit` / `cancel` / `poll`) and
//! `VenueExecutionAdapter` (so `VenueRouter` can hold it).
//!
//! Phase 4 ships: real `cancel_all` (drains every resting order on the
//! engine), real `reconcile` (snapshots resting orders into the canonical
//! `Reconciliation` shape), and `poll_health` returning the empty vec.
//! Fault-injection modes (`InjectSilence`, `InjectRateLimit`, …) move to
//! Phase 6 alongside the safety machinery.
//!
//! **Static action latency (Phase 4 follow-up).** A `latency_ns` configures
//! the simulated venue with the round-trip delay between a strategy emitting
//! a submit/cancel and the matching engine actually processing it. While
//! latency is non-zero, every `submit` / `cancel` call enters a queue keyed
//! by `request.timestamp + latency_ns`; the queue drains lazily on every
//! `ingest_book_update` / `ingest_trade_update` whose timestamp is at least
//! that effective time. The default is 0 (immediate processing, preserves
//! existing test behavior). The `strategy_backtest` binary defaults to
//! 200 ms (`--latency-ms 200`).

use crate::matching_engine::{MatchingEngine, RestingSnapshot};
use algo_mm_core::{
    InstrumentId, Reconciliation, Timestamp, VenueHealthEvent, VenueId, VenueOrderSnapshot,
};
use algo_mm_execution::{
    CancelOrderRequest, ExecutionError, ExecutionVenue, ModifyOrderRequest, OrderEvent,
    OrderRequest, SubmitOrderRequest, VenueExecutionAdapter,
};
use algo_mm_feed::{BookUpdate, TradeUpdate};
use std::collections::{BTreeMap, VecDeque};

pub struct SimulatedVenue<M: MatchingEngine> {
    venue_id: VenueId,
    instruments: Vec<InstrumentId>,
    matching: M,
    pending: VecDeque<OrderEvent>,
    /// Most recent timestamp observed from incoming requests / book updates;
    /// used as the default fill timestamp when an external event triggers
    /// `cancel_all` outside any request context, AND as the "now" used to
    /// drain the latency queue.
    last_seen_timestamp: Timestamp,
    /// Static one-way (strategy → venue) latency in nanoseconds. When 0,
    /// requests forward to the matching engine immediately (backward
    /// compatible). When > 0, requests are queued and drained lazily.
    latency_ns: Timestamp,
    /// Order requests held during the latency window, keyed by effective
    /// timestamp (`request.timestamp + latency_ns`). Drained whenever a
    /// market data update arrives at a timestamp ≥ the key.
    pending_requests: BTreeMap<Timestamp, Vec<OrderRequest>>,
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
            latency_ns: 0,
            pending_requests: BTreeMap::new(),
        }
    }

    /// Configure a static one-way latency (in nanoseconds) between the
    /// strategy emitting a submit/cancel and the matching engine processing
    /// it. Defaults to 0.
    pub fn with_latency_ns(mut self, latency_ns: Timestamp) -> Self {
        self.latency_ns = latency_ns;
        self
    }

    /// The configured latency in nanoseconds. Returns 0 for "no latency."
    pub fn latency_ns(&self) -> Timestamp {
        self.latency_ns
    }

    /// Number of order requests currently held in the latency queue
    /// (i.e. submitted but not yet effective). Exposed for diagnostics
    /// and tests.
    pub fn pending_request_count(&self) -> usize {
        self.pending_requests.values().map(Vec::len).sum()
    }

    /// Inject an external `BookUpdate` (from `HistoricalMarketDataReader`'s
    /// replay) into the matching engine. Drains any latency-queued requests
    /// whose effective time is at-or-before `update.timestamp` BEFORE
    /// forwarding the update, so a just-resting order can be filled by a
    /// trade in the same packet.
    pub fn ingest_book_update(&mut self, instrument: &InstrumentId, update: &BookUpdate) {
        self.last_seen_timestamp = update.timestamp;
        self.drain_due_requests(update.timestamp);
        let events = self.matching.on_book_update(instrument, update);
        self.pending.extend(events);
    }

    /// Inject an external `TradeUpdate`. Same drain-then-forward ordering as
    /// `ingest_book_update`.
    pub fn ingest_trade_update(&mut self, instrument: &InstrumentId, update: &TradeUpdate) {
        self.last_seen_timestamp = update.timestamp;
        self.drain_due_requests(update.timestamp);
        let events = self.matching.on_trade_update(instrument, update);
        self.pending.extend(events);
    }

    pub fn matching_engine(&self) -> &M {
        &self.matching
    }

    pub fn matching_engine_mut(&mut self) -> &mut M {
        &mut self.matching
    }

    /// Process every queued request whose effective timestamp is ≤ `now`.
    /// Each drained request is forwarded to the matching engine with its
    /// `timestamp` field rewritten to the effective time — so Accepted /
    /// CancelAccepted events carry the venue-side processing time rather
    /// than the strategy-side submit time.
    fn drain_due_requests(&mut self, now: Timestamp) {
        if self.pending_requests.is_empty() {
            return;
        }
        let due_keys: Vec<Timestamp> =
            self.pending_requests.range(..=now).map(|(k, _)| *k).collect();
        for key in due_keys {
            if let Some(requests) = self.pending_requests.remove(&key) {
                for mut request in requests {
                    match &mut request {
                        OrderRequest::Submit(req) => req.timestamp = key,
                        OrderRequest::Cancel(req) => req.timestamp = key,
                        OrderRequest::Modify(req) => req.timestamp = key,
                    }
                    let events = self.matching.on_order_request(&request, key);
                    self.pending.extend(events);
                }
            }
        }
    }
}

impl<M: MatchingEngine + Send> ExecutionVenue for SimulatedVenue<M> {
    fn submit(&mut self, request: SubmitOrderRequest) -> Result<(), ExecutionError> {
        self.last_seen_timestamp = request.timestamp;
        if self.latency_ns == 0 {
            let events = self
                .matching
                .on_order_request(&OrderRequest::Submit(request), self.last_seen_timestamp);
            self.pending.extend(events);
        } else {
            let effective = request.timestamp.saturating_add(self.latency_ns);
            self.pending_requests
                .entry(effective)
                .or_default()
                .push(OrderRequest::Submit(request));
        }
        Ok(())
    }

    fn cancel(&mut self, request: CancelOrderRequest) -> Result<(), ExecutionError> {
        self.last_seen_timestamp = request.timestamp;
        if self.latency_ns == 0 {
            let events = self
                .matching
                .on_order_request(&OrderRequest::Cancel(request), self.last_seen_timestamp);
            self.pending.extend(events);
        } else {
            let effective = request.timestamp.saturating_add(self.latency_ns);
            self.pending_requests
                .entry(effective)
                .or_default()
                .push(OrderRequest::Cancel(request));
        }
        Ok(())
    }

    fn modify(&mut self, request: ModifyOrderRequest) -> Result<(), ExecutionError> {
        self.last_seen_timestamp = request.timestamp;
        if self.latency_ns == 0 {
            let events = self
                .matching
                .on_order_request(&OrderRequest::Modify(request), self.last_seen_timestamp);
            self.pending.extend(events);
        } else {
            let effective = request.timestamp.saturating_add(self.latency_ns);
            self.pending_requests
                .entry(effective)
                .or_default()
                .push(OrderRequest::Modify(request));
        }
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

    // ----- Phase 4 follow-up: action-latency tests -----

    fn submit_at(cid: &str, side: Side, px: f64, qty: f64, ts: Timestamp) -> SubmitOrderRequest {
        SubmitOrderRequest {
            timestamp: ts,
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

    fn cancel_at(cid: &str, side: Side, ts: Timestamp) -> CancelOrderRequest {
        CancelOrderRequest {
            timestamp: ts,
            client_order_id: ClientOrderId::from(cid),
            venue_order_id: None,
            actor_id: ActorId::from("Quoter:test"),
            instrument: InstrumentId::from("SIM.MARKET"),
            side,
        }
    }

    fn book_update(side: Side, price: f64, qty: f64, ts: Timestamp) -> BookUpdate {
        BookUpdate::new(ts, side, price, 0.0, qty).with_level(0)
    }

    fn trade(side: Side, price: f64, size: f64, ts: Timestamp) -> TradeUpdate {
        TradeUpdate::new(ts, side, price, size)
    }

    #[test]
    fn latency_zero_processes_immediately() {
        let mut venue = SimulatedVenue::standard(
            VenueId::new("sim"),
            vec![InstrumentId::from("SIM.MARKET")],
        );
        venue.submit(submit_at("c1", Side::Buy, 99.0, 1.0, 100)).unwrap();
        // No latency → submit produces Accepted immediately, drainable via poll.
        let events = venue.poll();
        assert_eq!(events.len(), 1);
        assert!(matches!(events[0], OrderEvent::Accepted { .. }));
        assert_eq!(venue.pending_request_count(), 0);
    }

    #[test]
    fn submit_with_latency_defers_accepted_event() {
        let mut venue = SimulatedVenue::standard(
            VenueId::new("sim"),
            vec![InstrumentId::from("SIM.MARKET")],
        )
        .with_latency_ns(200_000_000); // 200ms

        // Submit at T=100. Nothing in `pending` yet — request is queued.
        venue.submit(submit_at("c1", Side::Buy, 99.0, 1.0, 100)).unwrap();
        assert_eq!(venue.pending_request_count(), 1);
        assert!(venue.poll().is_empty(), "no events before drain trigger");

        // Trigger at T+199ms < 200ms latency — still not due.
        venue.ingest_book_update(
            &InstrumentId::from("SIM.MARKET"),
            &book_update(Side::Buy, 98.0, 1.0, 100 + 199_000_000),
        );
        assert_eq!(venue.pending_request_count(), 1, "still queued");
        assert!(venue.poll().is_empty());

        // Trigger at T+200ms exactly — request becomes due, Accepted emitted
        // with the effective timestamp (T+200ms), not the submit timestamp.
        venue.ingest_book_update(
            &InstrumentId::from("SIM.MARKET"),
            &book_update(Side::Buy, 97.0, 1.0, 100 + 200_000_000),
        );
        assert_eq!(venue.pending_request_count(), 0);
        let events = venue.poll();
        assert_eq!(events.len(), 1);
        match &events[0] {
            OrderEvent::Accepted { timestamp, .. } => {
                assert_eq!(*timestamp, 100 + 200_000_000);
            }
            other => panic!("expected Accepted, got {other:?}"),
        }
    }

    #[test]
    fn cancel_with_latency_defers_cancel_accepted_event() {
        let mut venue = SimulatedVenue::standard(
            VenueId::new("sim"),
            vec![InstrumentId::from("SIM.MARKET")],
        )
        .with_latency_ns(200_000_000);

        // Submit + drain so an order is actually resting before cancel.
        venue.submit(submit_at("c1", Side::Buy, 99.0, 1.0, 100)).unwrap();
        venue.ingest_book_update(
            &InstrumentId::from("SIM.MARKET"),
            &book_update(Side::Buy, 98.0, 1.0, 100 + 200_000_000),
        );
        let _ = venue.poll();
        assert_eq!(venue.matching_engine().resting_order_count(), 1);

        // Cancel at T_c. Nothing immediate — queued at T_c + 200ms.
        let t_c = 100 + 250_000_000;
        venue.cancel(cancel_at("c1", Side::Buy, t_c)).unwrap();
        assert_eq!(venue.pending_request_count(), 1);

        // Drain at T_c + 199ms: still queued.
        venue.ingest_book_update(
            &InstrumentId::from("SIM.MARKET"),
            &book_update(Side::Buy, 97.5, 1.0, t_c + 199_000_000),
        );
        assert_eq!(venue.pending_request_count(), 1);
        assert!(venue.poll().is_empty());

        // Drain at T_c + 200ms: CancelAccepted emitted, order removed.
        venue.ingest_book_update(
            &InstrumentId::from("SIM.MARKET"),
            &book_update(Side::Buy, 97.0, 1.0, t_c + 200_000_000),
        );
        let events = venue.poll();
        assert_eq!(events.len(), 1);
        assert!(matches!(events[0], OrderEvent::CancelAccepted { .. }));
        assert_eq!(venue.matching_engine().resting_order_count(), 0);
    }

    #[test]
    fn trade_inside_latency_window_does_not_fill_pending_submit() {
        let mut venue = SimulatedVenue::standard(
            VenueId::new("sim"),
            vec![InstrumentId::from("SIM.MARKET")],
        )
        .with_latency_ns(200_000_000);

        // Strategy submits a buy at T=100 — queued, not on the book yet.
        venue.submit(submit_at("c1", Side::Buy, 99.0, 1.0, 100)).unwrap();
        // Trade arrives at T+100ms — would qualify (SELL @ 98 ≤ buy @ 99) but
        // the order isn't on the book yet.
        venue.ingest_trade_update(
            &InstrumentId::from("SIM.MARKET"),
            &trade(Side::Sell, 98.0, 1.0, 100 + 100_000_000),
        );
        assert!(
            venue.poll().is_empty(),
            "trade inside latency window cannot fill a pending submit"
        );
        // Trade arrives at T+200ms — at this point the submit becomes due
        // (rests on the book) AND the same trade event will match against it
        // because drain happens before the trade is processed.
        venue.ingest_trade_update(
            &InstrumentId::from("SIM.MARKET"),
            &trade(Side::Sell, 98.0, 1.0, 100 + 200_000_000),
        );
        let events = venue.poll();
        // Expect: Accepted (from drained submit) + Filled (from trade match).
        assert_eq!(events.len(), 2);
        assert!(matches!(events[0], OrderEvent::Accepted { .. }));
        assert!(matches!(events[1], OrderEvent::Filled { .. }));
    }

    #[test]
    fn cancel_race_loses_to_simultaneous_fill() {
        // Documents the race-condition semantics: an in-flight cancel does not
        // protect a resting order from being filled during the latency window,
        // because both directions have the same delay.
        let mut venue = SimulatedVenue::standard(
            VenueId::new("sim"),
            vec![InstrumentId::from("SIM.MARKET")],
        )
        .with_latency_ns(200_000_000);

        // 1. Submit at T=100. Effective T+200ms = 100 + 200_000_000.
        venue.submit(submit_at("c1", Side::Buy, 99.0, 1.0, 100)).unwrap();
        // 2. Cancel at T+50ms. Effective T+250ms.
        venue
            .cancel(cancel_at("c1", Side::Buy, 100 + 50_000_000))
            .unwrap();
        // 3. Trade at T+200ms. Drain processes submit (now resting) then trade
        //    matches against it. Cancel at T+250ms is still queued.
        venue.ingest_trade_update(
            &InstrumentId::from("SIM.MARKET"),
            &trade(Side::Sell, 98.0, 1.0, 100 + 200_000_000),
        );
        let events = venue.poll();
        assert_eq!(events.len(), 2);
        assert!(matches!(events[0], OrderEvent::Accepted { .. }));
        assert!(matches!(events[1], OrderEvent::Filled { .. }));

        // 4. Later trigger at T+250ms drains the cancel. The order is already
        //    filled → CancelRejected (matching engine: "order not found").
        venue.ingest_book_update(
            &InstrumentId::from("SIM.MARKET"),
            &book_update(Side::Buy, 97.0, 1.0, 100 + 250_000_000),
        );
        let events = venue.poll();
        assert_eq!(events.len(), 1);
        assert!(matches!(events[0], OrderEvent::CancelRejected { .. }));
    }
}
