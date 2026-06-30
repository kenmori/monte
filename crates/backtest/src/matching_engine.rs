//! `MatchingEngine` trait + `PriceTimePriorityEngine` impl.
//!
//! Phase 4 MVP fill semantics: **book-crossing only**.
//! - A strategy `Limit + Gtc` order is added to the engine's per-instrument
//!   book. The order is filled when the external best price on the opposite
//!   side touches or crosses the order's price (recorded via `on_book_update`).
//!   Fills are atomic — the entire remaining quantity fills at the strategy's
//!   price; partial fills are not modeled.
//! - A strategy `IOC + Ioc` order is matched against the current external
//!   best level (one-sided). Fills only if the external level has at least
//!   the requested quantity at a price meeting the limit_price; otherwise the
//!   order expires immediately. No depth walking.
//! - `on_trade_update` is informational only; emits no events.
//!
//! Phase 6 will refine this with queue priority, partial fills tied to recorded
//! trade volume, and per-depth-level matching. The trait surface is shaped so
//! those changes drop in without rippling through callers.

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
}

impl PriceTimePriorityEngine {
    pub fn new() -> Self {
        Self {
            books: BTreeMap::new(),
            venue_order_counter: 0,
            fill_id_counter: 0,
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

        sweep_fills(book, update.timestamp, &mut self.fill_id_counter)
    }

    fn on_trade_update(
        &mut self,
        _instrument: &InstrumentId,
        _update: &TradeUpdate,
    ) -> Vec<OrderEvent> {
        // Phase 4: informational only. No fills emitted from trade events.
        // Phase 6 may refine to "fill behind recorded trade volume."
        Vec::new()
    }

    fn on_order_request(
        &mut self,
        request: &OrderRequest,
        _timestamp: Timestamp,
    ) -> Vec<OrderEvent> {
        match request {
            OrderRequest::Submit(req) => self.handle_submit(req),
            OrderRequest::Cancel(req) => self.handle_cancel(req),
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
                let mut events = vec![OrderEvent::Accepted {
                    timestamp: req.timestamp,
                    client_order_id: req.client_order_id.clone(),
                    venue_order_id,
                }];
                // Limit orders can immediately fill if they cross at submit.
                events.extend(sweep_fills(book, req.timestamp, &mut self.fill_id_counter));
                events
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

/// After an external book update, fill any strategy resting orders whose price
/// is crossed by the new external opposite-side best. Atomic (entire qty
/// fills at the strategy's price). Phase 6 will refine to partial fills tied
/// to recorded trade volume.
fn sweep_fills(
    book: &mut InstrumentBook,
    timestamp: Timestamp,
    fill_id_counter: &mut u64,
) -> Vec<OrderEvent> {
    let mut events = Vec::new();

    if let Some((external_ask, _)) = book.external_best_ask {
        // Resting buys with price >= external_ask cross and fill.
        let i = 0;
        while i < book.resting_buys.len() {
            if book.resting_buys[i].price >= external_ask {
                let order = book.resting_buys.remove(i);
                *fill_id_counter += 1;
                events.push(OrderEvent::Filled {
                    timestamp,
                    client_order_id: order.client_order_id,
                    fill_id: format!("sim-fill-{}", *fill_id_counter),
                    side: Side::Buy,
                    price: order.price,
                    quantity: order.quantity,
                    fee_quote: 0.0,
                });
            } else {
                // List is sorted by price desc; subsequent buys are even lower.
                break;
            }
        }
    }

    if let Some((external_bid, _)) = book.external_best_bid {
        let i = 0;
        while i < book.resting_sells.len() {
            if book.resting_sells[i].price <= external_bid {
                let order = book.resting_sells.remove(i);
                *fill_id_counter += 1;
                events.push(OrderEvent::Filled {
                    timestamp,
                    client_order_id: order.client_order_id,
                    fill_id: format!("sim-fill-{}", *fill_id_counter),
                    side: Side::Sell,
                    price: order.price,
                    quantity: order.quantity,
                    fee_quote: 0.0,
                });
            } else {
                // List is sorted by price asc; subsequent sells are even higher.
                break;
            }
        }
    }

    events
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
    fn book_crossing_fills_resting_buy_when_external_ask_drops() {
        let mut engine = PriceTimePriorityEngine::new();
        // Resting buy at $99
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
        // External best ask drops to $98 → crosses my $99 bid.
        let events = engine.on_book_update(
            &InstrumentId::from("SIM.MARKET"),
            &book_update(Side::Sell, 98.0, 1.0, 200),
        );
        assert_eq!(events.len(), 1);
        match &events[0] {
            OrderEvent::Filled {
                side, price, quantity, ..
            } => {
                assert_eq!(*side, Side::Buy);
                assert_eq!(*price, 99.0); // fills at strategy's price
                assert_eq!(*quantity, 1.0);
            }
            other => panic!("expected Filled, got {other:?}"),
        }
        assert_eq!(engine.resting_order_count(), 0);
    }

    #[test]
    fn book_crossing_fills_resting_sell_when_external_bid_rises() {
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
        let events = engine.on_book_update(
            &InstrumentId::from("SIM.MARKET"),
            &book_update(Side::Buy, 102.0, 1.0, 200),
        );
        assert_eq!(events.len(), 1);
        match &events[0] {
            OrderEvent::Filled {
                side, price, ..
            } => {
                assert_eq!(*side, Side::Sell);
                assert_eq!(*price, 101.0);
            }
            other => panic!("expected Filled, got {other:?}"),
        }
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
