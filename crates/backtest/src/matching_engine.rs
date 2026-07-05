//! `MatchingEngine` trait + `PriceTimePriorityEngine` impl.
//!
//! Phase 4 fill semantics: **trade-driven**.
//!
//! - A strategy `Limit + Gtc` order is added to the engine's per-instrument
//!   resting book. It is filled only when a recorded `TradeUpdate` arrives
//!   at a price that would have hit the strategy's order:
//!   - `Side::Sell` trade (aggressor hit a bid) → strategy resting `Buy`s
//!     with `price >= trade.price` would have been filled first (better
//!     bids take priority over the bid the trade actually hit).
//!   - `Side::Buy` trade (aggressor lifted an ask) → strategy resting
//!     `Sell`s with `price <= trade.price` would have been filled first.
//!   Fills are partial — each trade has a `size` budget consumed in FIFO
//!   time order across qualifying strategy resting orders.
//! - A strategy `IOC + Ioc` order is matched against the current external
//!   best level snapshot (one-sided). Fills only if the external level has
//!   at least the requested quantity at a price meeting the `limit_price`;
//!   otherwise the order expires immediately. No depth walking.
//! - `on_book_update` updates the external best-bid/best-ask snapshot but
//!   emits no fill events. A crossed-book state (recorded `best_bid >=
//!   best_ask` due to temporal inconsistency in the source data) is
//!   sanitized by clearing both sides — IOCs prefer to expire over filling
//!   against an obviously-stale snapshot.
//!
//! This is a deliberate refactor from earlier "book-crossing" semantics,
//! which over-fired fills when the recorded best bid and best ask were
//! updated asynchronously (frequent in the chain-log replay for thin
//! Kuru spot markets). Trade-driven matching binds fills to actual
//! recorded liquidity-take events; the simulated book never crosses.

use algo_mm_core::{
    ClientOrderId, InstrumentId, OrderType, Side, TimeInForce, Timestamp, VenueOrderId,
};
use algo_mm_execution::{CancelOrderRequest, OrderEvent, OrderRequest, SubmitOrderRequest};
use algo_mm_feed::{BookUpdate, TradeUpdate};
use std::collections::BTreeMap;

/// Mirror of the migration plan §"crates/backtest" trait shape (line 224).
pub trait MatchingEngine {
    fn on_book_update(
        &mut self,
        instrument: &InstrumentId,
        update: &BookUpdate,
    ) -> Vec<OrderEvent>;

    fn on_trade_update(
        &mut self,
        instrument: &InstrumentId,
        update: &TradeUpdate,
    ) -> Vec<OrderEvent>;

    fn on_order_request(
        &mut self,
        request: &OrderRequest,
        timestamp: Timestamp,
    ) -> Vec<OrderEvent>;
}

#[derive(Clone, Debug)]
struct RestingOrder {
    client_order_id: ClientOrderId,
    venue_order_id: VenueOrderId,
    side: Side,
    price: f64,
    quantity: f64,
    submit_ns: Timestamp,
}

#[derive(Default)]
struct InstrumentBook {
    /// Latest external best bid as `(price, qty)` from recorded book updates.
    /// `qty == 0` semantically equals "no liquidity at that level," so we store
    /// `None` rather than `(price, 0.0)`.
    external_best_bid: Option<(f64, f64)>,
    external_best_ask: Option<(f64, f64)>,
    /// Strategy's resting buy orders, sorted by price descending (best first).
    /// Within a price level, oldest order is at the head — FIFO time priority.
    resting_buys: Vec<RestingOrder>,
    /// Strategy's resting sell orders, sorted by price ascending (best first).
    resting_sells: Vec<RestingOrder>,
}

pub struct PriceTimePriorityEngine {
    books: BTreeMap<InstrumentId, InstrumentBook>,
    venue_order_counter: u64,
    fill_id_counter: u64,
    /// Lifetime counter of trade events that arrived at the engine; useful
    /// for backtest diagnostics. Cumulative over the entire run.
    pub trades_observed: u64,
    /// Lifetime counter of `Filled` events emitted from trade matching.
    pub fills_emitted: u64,
    /// Cumulative count of book updates that, after applying, produced a
    /// crossed external best (`bid >= ask`) and were sanitized away.
    pub crossed_book_clears: u64,
}

impl PriceTimePriorityEngine {
    pub fn new() -> Self {
        Self {
            books: BTreeMap::new(),
            venue_order_counter: 0,
            fill_id_counter: 0,
            trades_observed: 0,
            fills_emitted: 0,
            crossed_book_clears: 0,
        }
    }

    /// Total number of currently resting strategy orders across all instruments.
    /// Exposed for `SimulatedVenue::reconcile` / tests.
    pub fn resting_order_count(&self) -> usize {
        self.books
            .values()
            .map(|book| book.resting_buys.len() + book.resting_sells.len())
            .sum()
    }

    /// Cancel every resting order on every instrument. Emits one
    /// `CancelAccepted` per removed order. Used by `SimulatedVenue::cancel_all`.
    pub fn cancel_all(&mut self, timestamp: Timestamp) -> Vec<OrderEvent> {
        let mut events = Vec::new();
        for book in self.books.values_mut() {
            for order in book.resting_buys.drain(..).chain(book.resting_sells.drain(..)) {
                events.push(OrderEvent::CancelAccepted {
                    timestamp,
                    client_order_id: order.client_order_id,
                });
            }
        }
        events
    }

    /// Snapshot every currently resting order across all instruments.
    /// Used by `SimulatedVenue::reconcile`.
    pub fn resting_orders(&self) -> Vec<RestingSnapshot> {
        let mut out = Vec::new();
        for (instrument, book) in &self.books {
            for order in book.resting_buys.iter().chain(book.resting_sells.iter()) {
                out.push(RestingSnapshot {
                    instrument: instrument.clone(),
                    client_order_id: order.client_order_id.clone(),
                    venue_order_id: order.venue_order_id.clone(),
                    side: order.side,
                    price: order.price,
                    remaining_quantity: order.quantity,
                });
            }
        }
        out
    }

    fn next_venue_order_id(&mut self) -> VenueOrderId {
        self.venue_order_counter += 1;
        VenueOrderId::new(format!("sim-{}", self.venue_order_counter))
    }
}

impl Default for PriceTimePriorityEngine {
    fn default() -> Self {
        Self::new()
    }
}

/// Snapshot of one strategy resting order, used by `SimulatedVenue::reconcile`.
#[derive(Clone, Debug, PartialEq)]
pub struct RestingSnapshot {
    pub instrument: InstrumentId,
    pub client_order_id: ClientOrderId,
    pub venue_order_id: VenueOrderId,
    pub side: Side,
    pub price: f64,
    pub remaining_quantity: f64,
}

impl MatchingEngine for PriceTimePriorityEngine {
    fn on_book_update(
        &mut self,
        instrument: &InstrumentId,
        update: &BookUpdate,
    ) -> Vec<OrderEvent> {
        // Track only the best level. `update.level` is `Some(0)` for the
        // top-of-book entries algo-trading's Kuru parser emits; deeper levels
        // are ignored for Phase 4 (no full depth modeling).
        let is_top_of_book = update.level.map(|lvl| lvl == 0).unwrap_or(true);
        if !is_top_of_book {
            return Vec::new();
        }

        let book = self.books.entry(instrument.clone()).or_default();
        match update.side {
            Side::Buy => {
                book.external_best_bid = if update.qty_after > 0.0 {
                    Some((update.price, update.qty_after))
                } else {
                    None
                };
            }
            Side::Sell => {
                book.external_best_ask = if update.qty_after > 0.0 {
                    Some((update.price, update.qty_after))
                } else {
                    None
                };
            }
        }

        if sanitize_crossed_book(book) {
            self.crossed_book_clears += 1;
        }
        Vec::new()
    }

    fn on_trade_update(
        &mut self,
        instrument: &InstrumentId,
        update: &TradeUpdate,
    ) -> Vec<OrderEvent> {
        self.trades_observed += 1;
        let book = self.books.entry(instrument.clone()).or_default();
        // Stage fills first so we can borrow `book.resting_*` mutably without
        // also touching `self.fill_id_counter` in the same scope.
        let mut staged: Vec<(ClientOrderId, Side, f64, f64, Timestamp)> = Vec::new();
        let mut remaining = update.size;
        let trade_price = update.price;
        let trade_side = update.side;

        let target_list = match trade_side {
            // SELL trade aggressed against the bid → strategy resting BUYS at
            // price >= trade_price would have filled first (better bids).
            Side::Sell => &mut book.resting_buys,
            // BUY trade aggressed against the ask → strategy resting SELLS at
            // price <= trade_price would have filled first (better asks).
            Side::Buy => &mut book.resting_sells,
        };

        let mut i = 0;
        while i < target_list.len() && remaining > 0.0 {
            let qualifies = match trade_side {
                Side::Sell => target_list[i].price >= trade_price,
                Side::Buy => target_list[i].price <= trade_price,
            };
            if !qualifies {
                // FIFO is price-sorted; the first non-qualifying order is the
                // best-priced order that wouldn't have filled, so subsequent
                // orders (worse-priced for the relevant side) also won't.
                break;
            }
            let fill_qty = target_list[i].quantity.min(remaining);
            staged.push((
                target_list[i].client_order_id.clone(),
                target_list[i].side,
                target_list[i].price,
                fill_qty,
                update.timestamp,
            ));
            target_list[i].quantity -= fill_qty;
            remaining -= fill_qty;
            if target_list[i].quantity <= 1e-12 {
                target_list.remove(i);
            } else {
                i += 1;
            }
        }

        let mut events = Vec::with_capacity(staged.len());
        for (cid, side, price, qty, ts) in staged {
            self.fill_id_counter += 1;
            self.fills_emitted += 1;
            events.push(OrderEvent::Filled {
                timestamp: ts,
                client_order_id: cid,
                fill_id: format!("sim-fill-{}", self.fill_id_counter),
                side,
                price,
                quantity: qty,
                fee_quote: 0.0,
            });
        }
        events
    }

    fn on_order_request(
        &mut self,
        request: &OrderRequest,
        _timestamp: Timestamp,
    ) -> Vec<OrderEvent> {
        match request {
            OrderRequest::Submit(req) => self.handle_submit(req),
            OrderRequest::Cancel(req) => self.handle_cancel(req),
            OrderRequest::Modify(req) => vec![OrderEvent::ModifyRejected {
                timestamp: req.timestamp,
                client_order_id: req.client_order_id.clone(),
                reason: "backtest simulator does not support order modify".to_owned(),
            }],
        }
    }
}

impl PriceTimePriorityEngine {
    fn handle_submit(&mut self, req: &SubmitOrderRequest) -> Vec<OrderEvent> {
        let venue_order_id = self.next_venue_order_id();

        match (req.order_type, req.time_in_force) {
            (OrderType::Limit, TimeInForce::Gtc) => {
                let book = self.books.entry(req.instrument.clone()).or_default();
                let order = RestingOrder {
                    client_order_id: req.client_order_id.clone(),
                    venue_order_id: venue_order_id.clone(),
                    side: req.side,
                    price: req.price,
                    quantity: req.quantity,
                    submit_ns: req.timestamp,
                };
                insert_resting_order(book, order);
                // Trade-driven semantics: limit orders never fill at submit.
                // They sit on the book and wait for a qualifying trade.
                vec![OrderEvent::Accepted {
                    timestamp: req.timestamp,
                    client_order_id: req.client_order_id.clone(),
                    venue_order_id,
                }]
            }
            (OrderType::Ioc, TimeInForce::Ioc) => {
                let venue_order_id_clone = venue_order_id.clone();
                let mut events = vec![OrderEvent::Accepted {
                    timestamp: req.timestamp,
                    client_order_id: req.client_order_id.clone(),
                    venue_order_id,
                }];
                let book = self.books.entry(req.instrument.clone()).or_default();
                let _ = venue_order_id_clone; // venue_order_id is recorded on Accepted
                let fill = match req.side {
                    Side::Buy => match book.external_best_ask {
                        Some((px, qty)) if px <= req.price && qty >= req.quantity => Some(px),
                        _ => None,
                    },
                    Side::Sell => match book.external_best_bid {
                        Some((px, qty)) if px >= req.price && qty >= req.quantity => Some(px),
                        _ => None,
                    },
                };
                if let Some(fill_price) = fill {
                    self.fill_id_counter += 1;
                    events.push(OrderEvent::Filled {
                        timestamp: req.timestamp,
                        client_order_id: req.client_order_id.clone(),
                        fill_id: format!("sim-fill-{}", self.fill_id_counter),
                        side: req.side,
                        price: fill_price,
                        quantity: req.quantity,
                        fee_quote: 0.0,
                    });
                } else {
                    events.push(OrderEvent::Expired {
                        timestamp: req.timestamp,
                        client_order_id: req.client_order_id.clone(),
                    });
                }
                events
            }
            (order_type, tif) => {
                vec![OrderEvent::Rejected {
                    timestamp: req.timestamp,
                    client_order_id: req.client_order_id.clone(),
                    reason: format!(
                        "PriceTimePriorityEngine: unsupported (order_type={order_type:?}, tif={tif:?})"
                    ),
                }]
            }
        }
    }

    fn handle_cancel(&mut self, req: &CancelOrderRequest) -> Vec<OrderEvent> {
        let book = match self.books.get_mut(&req.instrument) {
            Some(book) => book,
            None => {
                return vec![OrderEvent::CancelRejected {
                    timestamp: req.timestamp,
                    client_order_id: req.client_order_id.clone(),
                    reason: "instrument has no resting orders".to_owned(),
                }];
            }
        };
        let removed_from_buys = remove_by_cid(&mut book.resting_buys, &req.client_order_id);
        let removed_from_sells =
            !removed_from_buys && remove_by_cid(&mut book.resting_sells, &req.client_order_id);
        if removed_from_buys || removed_from_sells {
            vec![OrderEvent::CancelAccepted {
                timestamp: req.timestamp,
                client_order_id: req.client_order_id.clone(),
            }]
        } else {
            vec![OrderEvent::CancelRejected {
                timestamp: req.timestamp,
                client_order_id: req.client_order_id.clone(),
                reason: "order not found".to_owned(),
            }]
        }
    }
}

fn insert_resting_order(book: &mut InstrumentBook, order: RestingOrder) {
    let list = match order.side {
        Side::Buy => &mut book.resting_buys,
        Side::Sell => &mut book.resting_sells,
    };
    // Binary-search insertion preserves side-specific price ordering and
    // FIFO time priority within a level. For bids, sort by price desc; for
    // asks, sort by price asc. Within equal prices, append (later submit_ns).
    let position = list
        .binary_search_by(|existing| match order.side {
            Side::Buy => existing
                .price
                .partial_cmp(&order.price)
                .unwrap_or(std::cmp::Ordering::Equal)
                .reverse()
                .then_with(|| existing.submit_ns.cmp(&order.submit_ns)),
            Side::Sell => existing
                .price
                .partial_cmp(&order.price)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| existing.submit_ns.cmp(&order.submit_ns)),
        })
        .unwrap_or_else(|i| i);
    list.insert(position, order);
}

fn remove_by_cid(list: &mut Vec<RestingOrder>, cid: &ClientOrderId) -> bool {
    if let Some(idx) = list.iter().position(|o| &o.client_order_id == cid) {
        list.remove(idx);
        true
    } else {
        false
    }
}

/// If `external_best_bid >= external_best_ask` (a crossed-book state, which
/// real venues never sustain but the chain-log replay can briefly produce
/// when bid and ask updates arrive asynchronously), clear both sides so
/// subsequent IOCs do not match against an obviously-stale snapshot. The
/// invariant: after this call, `external_best_bid < external_best_ask` or
/// at least one side is `None`.
fn sanitize_crossed_book(book: &mut InstrumentBook) -> bool {
    if let (Some((bid_px, _)), Some((ask_px, _))) =
        (book.external_best_bid, book.external_best_ask)
    {
        if bid_px >= ask_px {
            book.external_best_bid = None;
            book.external_best_ask = None;
            return true;
        }
    }
    false
}

// Inline per CLAUDE.md test-placement rule: tests reach into private items —
// `InstrumentBook` peek, `RestingOrder` internals via `resting_order_count`,
// and the private `sweep_fills` / `insert_resting_order` helpers.
#[cfg(test)]
mod tests {
    use super::*;
    use algo_mm_core::ActorId;

    fn make_submit(
        cid: &str,
        side: Side,
        ot: OrderType,
        tif: TimeInForce,
        price: f64,
        qty: f64,
    ) -> SubmitOrderRequest {
        SubmitOrderRequest {
            timestamp: 100,
            client_order_id: ClientOrderId::from(cid),
            actor_id: ActorId::from("Quoter:test"),
            instrument: InstrumentId::from("SIM.MARKET"),
            side,
            order_type: ot,
            time_in_force: tif,
            price,
            quantity: qty,
        }
    }

    fn make_cancel(cid: &str, side: Side) -> CancelOrderRequest {
        CancelOrderRequest {
            timestamp: 200,
            client_order_id: ClientOrderId::from(cid),
            venue_order_id: None,
            actor_id: ActorId::from("Quoter:test"),
            instrument: InstrumentId::from("SIM.MARKET"),
            side,
        }
    }

    fn book_update(side: Side, price: f64, qty_after: f64, ts: Timestamp) -> BookUpdate {
        BookUpdate::new(ts, side, price, 0.0, qty_after).with_level(0)
    }

    fn trade(side: Side, price: f64, size: f64, ts: Timestamp) -> TradeUpdate {
        TradeUpdate::new(ts, side, price, size)
    }

    #[test]
    fn limit_gtc_submit_accepts_and_rests() {
        let mut engine = PriceTimePriorityEngine::new();
        let events = engine.on_order_request(
            &OrderRequest::Submit(make_submit(
                "c1",
                Side::Buy,
                OrderType::Limit,
                TimeInForce::Gtc,
                99.0,
                1.0,
            )),
            100,
        );
        assert_eq!(events.len(), 1);
        assert!(matches!(events[0], OrderEvent::Accepted { .. }));
        assert_eq!(engine.resting_order_count(), 1);
    }

    #[test]
    fn ioc_buy_fills_against_ask_at_or_below_limit() {
        let mut engine = PriceTimePriorityEngine::new();
        // Establish external book: best ask $100 @ qty 5
        engine.on_book_update(
            &InstrumentId::from("SIM.MARKET"),
            &book_update(Side::Sell, 100.0, 5.0, 50),
        );
        // IOC buy @ $101, qty 5 — should fill against the $100 ask.
        let events = engine.on_order_request(
            &OrderRequest::Submit(make_submit(
                "c1",
                Side::Buy,
                OrderType::Ioc,
                TimeInForce::Ioc,
                101.0,
                5.0,
            )),
            100,
        );
        assert_eq!(events.len(), 2);
        assert!(matches!(events[0], OrderEvent::Accepted { .. }));
        match &events[1] {
            OrderEvent::Filled {
                price, quantity, ..
            } => {
                assert_eq!(*price, 100.0);
                assert_eq!(*quantity, 5.0);
            }
            other => panic!("expected Filled, got {other:?}"),
        }
    }

    #[test]
    fn ioc_buy_expires_when_no_qualifying_external_ask() {
        let mut engine = PriceTimePriorityEngine::new();
        engine.on_book_update(
            &InstrumentId::from("SIM.MARKET"),
            &book_update(Side::Sell, 100.0, 5.0, 50),
        );
        // IOC buy @ $99 — below the $100 best ask, won't cross.
        let events = engine.on_order_request(
            &OrderRequest::Submit(make_submit(
                "c1",
                Side::Buy,
                OrderType::Ioc,
                TimeInForce::Ioc,
                99.0,
                1.0,
            )),
            100,
        );
        assert_eq!(events.len(), 2);
        assert!(matches!(events[0], OrderEvent::Accepted { .. }));
        assert!(matches!(events[1], OrderEvent::Expired { .. }));
    }

    #[test]
    fn ioc_buy_expires_when_external_qty_insufficient() {
        let mut engine = PriceTimePriorityEngine::new();
        engine.on_book_update(
            &InstrumentId::from("SIM.MARKET"),
            &book_update(Side::Sell, 100.0, 1.0, 50),
        );
        // IOC buy wants 5 but only 1 available — Phase 4 expires entirely (no partials).
        let events = engine.on_order_request(
            &OrderRequest::Submit(make_submit(
                "c1",
                Side::Buy,
                OrderType::Ioc,
                TimeInForce::Ioc,
                101.0,
                5.0,
            )),
            100,
        );
        assert!(matches!(events[1], OrderEvent::Expired { .. }));
    }

    #[test]
    fn cancel_removes_resting_order_and_emits_cancel_accepted() {
        let mut engine = PriceTimePriorityEngine::new();
        engine.on_order_request(
            &OrderRequest::Submit(make_submit(
                "c1",
                Side::Buy,
                OrderType::Limit,
                TimeInForce::Gtc,
                99.0,
                1.0,
            )),
            100,
        );
        assert_eq!(engine.resting_order_count(), 1);
        let events = engine.on_order_request(
            &OrderRequest::Cancel(make_cancel("c1", Side::Buy)),
            200,
        );
        assert_eq!(events.len(), 1);
        assert!(matches!(events[0], OrderEvent::CancelAccepted { .. }));
        assert_eq!(engine.resting_order_count(), 0);
    }

    #[test]
    fn cancel_unknown_order_rejects() {
        let mut engine = PriceTimePriorityEngine::new();
        let events = engine.on_order_request(
            &OrderRequest::Cancel(make_cancel("never-submitted", Side::Buy)),
            200,
        );
        assert!(matches!(events[0], OrderEvent::CancelRejected { .. }));
    }

    #[test]
    fn book_update_does_not_emit_fills_in_trade_driven_mode() {
        // Pre-refactor regression guard. A book update that would have crossed
        // a strategy resting order under the old "book-crossing" semantics
        // must now produce no fill events. Fills come from trades only.
        let mut engine = PriceTimePriorityEngine::new();
        engine.on_order_request(
            &OrderRequest::Submit(make_submit(
                "c1",
                Side::Buy,
                OrderType::Limit,
                TimeInForce::Gtc,
                99.0,
                1.0,
            )),
            100,
        );
        let events = engine.on_book_update(
            &InstrumentId::from("SIM.MARKET"),
            &book_update(Side::Sell, 98.0, 1.0, 200),
        );
        assert!(events.is_empty(), "book updates must not emit fills");
        assert_eq!(engine.resting_order_count(), 1, "resting order untouched");
    }

    #[test]
    fn sell_trade_fills_resting_buy_at_or_above_trade_price() {
        let mut engine = PriceTimePriorityEngine::new();
        engine.on_order_request(
            &OrderRequest::Submit(make_submit(
                "c1",
                Side::Buy,
                OrderType::Limit,
                TimeInForce::Gtc,
                99.0,
                1.0,
            )),
            100,
        );
        let events = engine.on_trade_update(
            &InstrumentId::from("SIM.MARKET"),
            &trade(Side::Sell, 98.0, 1.0, 200),
        );
        assert_eq!(events.len(), 1);
        match &events[0] {
            OrderEvent::Filled {
                side, price, quantity, ..
            } => {
                assert_eq!(*side, Side::Buy);
                assert_eq!(*price, 99.0); // fills at strategy's better price
                assert_eq!(*quantity, 1.0);
            }
            other => panic!("expected Filled, got {other:?}"),
        }
        assert_eq!(engine.resting_order_count(), 0);
    }

    #[test]
    fn buy_trade_fills_resting_sell_at_or_below_trade_price() {
        let mut engine = PriceTimePriorityEngine::new();
        engine.on_order_request(
            &OrderRequest::Submit(make_submit(
                "c2",
                Side::Sell,
                OrderType::Limit,
                TimeInForce::Gtc,
                101.0,
                1.0,
            )),
            100,
        );
        let events = engine.on_trade_update(
            &InstrumentId::from("SIM.MARKET"),
            &trade(Side::Buy, 102.0, 1.0, 200),
        );
        assert_eq!(events.len(), 1);
        match &events[0] {
            OrderEvent::Filled { side, price, .. } => {
                assert_eq!(*side, Side::Sell);
                assert_eq!(*price, 101.0);
            }
            other => panic!("expected Filled, got {other:?}"),
        }
    }

    #[test]
    fn trade_below_strategy_buy_price_does_not_fill() {
        // Sell trade aggressed at $100; strategy's buy is at $99 (lower than
        // the trade). The strategy was a worse-priced bid — would not have
        // been hit ahead of the bid that the trade actually took.
        let mut engine = PriceTimePriorityEngine::new();
        engine.on_order_request(
            &OrderRequest::Submit(make_submit(
                "c1",
                Side::Buy,
                OrderType::Limit,
                TimeInForce::Gtc,
                99.0,
                1.0,
            )),
            100,
        );
        let events = engine.on_trade_update(
            &InstrumentId::from("SIM.MARKET"),
            &trade(Side::Sell, 100.0, 1.0, 200),
        );
        assert!(events.is_empty());
        assert_eq!(engine.resting_order_count(), 1);
    }

    #[test]
    fn small_trade_partially_fills_larger_resting_order() {
        let mut engine = PriceTimePriorityEngine::new();
        engine.on_order_request(
            &OrderRequest::Submit(make_submit(
                "c1",
                Side::Buy,
                OrderType::Limit,
                TimeInForce::Gtc,
                99.0,
                5.0,
            )),
            100,
        );
        let events = engine.on_trade_update(
            &InstrumentId::from("SIM.MARKET"),
            &trade(Side::Sell, 99.0, 2.0, 200),
        );
        assert_eq!(events.len(), 1);
        match &events[0] {
            OrderEvent::Filled { quantity, .. } => assert_eq!(*quantity, 2.0),
            other => panic!("expected Filled, got {other:?}"),
        }
        // Order still resting with 3.0 remaining.
        assert_eq!(engine.resting_order_count(), 1);
    }

    #[test]
    fn large_trade_drains_multiple_resting_orders_in_fifo_order() {
        let mut engine = PriceTimePriorityEngine::new();
        // Two buys at the same price; FIFO across them.
        let mut submit = make_submit("c1", Side::Buy, OrderType::Limit, TimeInForce::Gtc, 99.0, 1.0);
        engine.on_order_request(&OrderRequest::Submit(submit.clone()), 100);
        submit.client_order_id = ClientOrderId::from("c2");
        submit.timestamp = 101;
        engine.on_order_request(&OrderRequest::Submit(submit), 101);
        assert_eq!(engine.resting_order_count(), 2);

        let events = engine.on_trade_update(
            &InstrumentId::from("SIM.MARKET"),
            &trade(Side::Sell, 99.0, 1.5, 200),
        );
        // First order fully filled (1.0); second partially filled (0.5).
        assert_eq!(events.len(), 2);
        match &events[0] {
            OrderEvent::Filled {
                client_order_id,
                quantity,
                ..
            } => {
                assert_eq!(client_order_id.as_str(), "c1");
                assert_eq!(*quantity, 1.0);
            }
            other => panic!("expected Filled, got {other:?}"),
        }
        match &events[1] {
            OrderEvent::Filled {
                client_order_id,
                quantity,
                ..
            } => {
                assert_eq!(client_order_id.as_str(), "c2");
                assert_eq!(*quantity, 0.5);
            }
            other => panic!("expected Filled, got {other:?}"),
        }
        // c1 fully consumed; c2 still has 0.5 remaining.
        assert_eq!(engine.resting_order_count(), 1);
    }

    #[test]
    fn crossed_book_update_clears_external_state() {
        let mut engine = PriceTimePriorityEngine::new();
        let inst = InstrumentId::from("SIM.MARKET");
        // Establish best ask = $100.
        engine.on_book_update(&inst, &book_update(Side::Sell, 100.0, 1.0, 100));
        // Update best bid to $101 — would cross the ask.
        engine.on_book_update(&inst, &book_update(Side::Buy, 101.0, 1.0, 200));
        // Now IOC at $100 should NOT fill (external state was cleared by sanitization).
        let events = engine.on_order_request(
            &OrderRequest::Submit(make_submit(
                "c1",
                Side::Buy,
                OrderType::Ioc,
                TimeInForce::Ioc,
                102.0,
                1.0,
            )),
            300,
        );
        // Expect Accepted + Expired (no qualifying external_best_ask after sanitization).
        assert!(matches!(events[0], OrderEvent::Accepted { .. }));
        assert!(
            matches!(events[1], OrderEvent::Expired { .. }),
            "IOC must expire when external state was cleared by crossed-book sanitization, got {:?}",
            events[1]
        );
    }

    #[test]
    fn cancel_all_clears_every_resting_order() {
        let mut engine = PriceTimePriorityEngine::new();
        for (cid, side, px) in [
            ("c1", Side::Buy, 99.0),
            ("c2", Side::Buy, 98.0),
            ("c3", Side::Sell, 101.0),
        ] {
            engine.on_order_request(
                &OrderRequest::Submit(make_submit(
                    cid,
                    side,
                    OrderType::Limit,
                    TimeInForce::Gtc,
                    px,
                    1.0,
                )),
                100,
            );
        }
        assert_eq!(engine.resting_order_count(), 3);
        let events = engine.cancel_all(300);
        assert_eq!(events.len(), 3);
        assert!(events.iter().all(|e| matches!(e, OrderEvent::CancelAccepted { .. })));
        assert_eq!(engine.resting_order_count(), 0);
    }
}
