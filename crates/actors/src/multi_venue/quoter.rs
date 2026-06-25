use algo_mm_core::{ActorId, InstrumentId, Side};

use crate::helpers::{maintains_edge, round_down_to_tick, round_up_to_tick};
use crate::multi_venue::portfolio::SharedPortfolio;
use crate::{
    Actor, ActorContext, ActorOrderEvent, ActorOrderEventKind, OrderIntent, StrategyMode,
};

#[derive(Clone, Debug, PartialEq)]
pub struct QuoteLevelParams {
    pub notional_usd: f64,
    pub edge_bps: f64,
    pub maintain_bps: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct MultiVenueQuoterParams {
    pub id: ActorId,
    pub instrument: InstrumentId,
    pub global_delta_skew_bps_per_100k: f64,
    pub venue_position_skew_bps_per_100k: f64,
    pub skew_notional_unit_usd: f64,
    pub position_offset: f64,
    pub global_position_offset: f64,
    pub min_position: f64,
    pub max_position: f64,
    pub level: QuoteLevelParams,
}

#[derive(Clone, Debug)]
pub struct MultiVenueConstantEdgeQuoter {
    params: MultiVenueQuoterParams,
    portfolio: SharedPortfolio,
}

impl MultiVenueConstantEdgeQuoter {
    pub fn new(params: MultiVenueQuoterParams, portfolio: SharedPortfolio) -> Self {
        Self { params, portfolio }
    }

    pub fn params(&self) -> &MultiVenueQuoterParams {
        &self.params
    }

    fn cancel_all(&self) -> Vec<OrderIntent> {
        vec![OrderIntent::CancelAllForActor {
            actor_id: self.params.id.clone(),
            instrument: self.params.instrument.clone(),
        }]
    }

    fn fair_value_per_venue(&self, mid: f64, global_position: f64, venue_position: f64) -> f64 {
        let unit = if self.params.skew_notional_unit_usd > 0.0 {
            self.params.skew_notional_unit_usd
        } else {
            return mid;
        };
        let global_notional = global_position * mid;
        let global_skew_bps =
            -(global_notional / unit) * self.params.global_delta_skew_bps_per_100k;
        let venue_notional = venue_position * mid;
        let venue_skew_bps =
            -(venue_notional / unit) * self.params.venue_position_skew_bps_per_100k;
        mid + mid * global_skew_bps / 10_000.0 + mid * venue_skew_bps / 10_000.0
    }

    fn sync_side(
        &self,
        ctx: &ActorContext,
        side: Side,
        desired_price: f64,
        desired_quantity: f64,
        submit_edge_bps: f64,
        intents: &mut Vec<OrderIntent>,
    ) {
        if desired_quantity <= 0.0 {
            self.cancel_side(ctx, side, intents);
            return;
        }
        let resting = ctx.resting_orders.iter().find(|order| order.side == side);
        let Some(resting) = resting else {
            intents.push(OrderIntent::SubmitLimit {
                actor_id: self.params.id.clone(),
                instrument: self.params.instrument.clone(),
                side,
                price: desired_price,
                quantity: desired_quantity,
            });
            return;
        };
        let Some(fair_value) = ctx.fair_value_number() else {
            self.cancel_side(ctx, side, intents);
            return;
        };
        // maintain_bps acts the same way as prop_maintain on the existing Quoter:
        // shrink the live order's required edge below the submit edge before we replace.
        let maintain_floor_bps = (submit_edge_bps - self.params.level.maintain_bps).max(0.0);
        if !maintains_edge(side, resting.price, fair_value, maintain_floor_bps)
            || resting.quantity > desired_quantity
        {
            intents.push(OrderIntent::Cancel {
                actor_id: self.params.id.clone(),
                instrument: self.params.instrument.clone(),
                side,
            });
        }
    }

    fn cancel_side(&self, ctx: &ActorContext, side: Side, intents: &mut Vec<OrderIntent>) {
        if ctx.resting_orders.iter().any(|order| order.side == side) {
            intents.push(OrderIntent::Cancel {
                actor_id: self.params.id.clone(),
                instrument: self.params.instrument.clone(),
                side,
            });
        }
    }

    fn side_allowed(&self, side: Side, ctx: &ActorContext, venue_position: f64) -> bool {
        match ctx.mode {
            StrategyMode::Stopped => false,
            StrategyMode::ReducePosition => match side {
                Side::Buy => venue_position < 0.0,
                Side::Sell => venue_position > 0.0,
            },
            StrategyMode::Normal => match side {
                Side::Buy => venue_position < self.params.max_position,
                Side::Sell => venue_position > self.params.min_position,
            },
        }
    }
}

impl Actor for MultiVenueConstantEdgeQuoter {
    fn id(&self) -> &ActorId {
        &self.params.id
    }

    fn on_signal_update(&self, ctx: &ActorContext) -> Vec<OrderIntent> {
        if ctx.mode == StrategyMode::Stopped {
            return self.cancel_all();
        }
        let Some(mid) = ctx.fair_value_number() else {
            return self.cancel_all();
        };

        let venue_position = {
            let portfolio = self.portfolio.read().expect("portfolio poisoned");
            portfolio.venue_position(&self.params.instrument)
        } - self.params.position_offset;
        let global_position = ctx.strategy_position - self.params.global_position_offset;

        let fair_value = self.fair_value_per_venue(mid, global_position, venue_position);
        let edge = fair_value * self.params.level.edge_bps / 10_000.0;
        let bid_price = round_down_to_tick(fair_value - edge, ctx.tick_size);
        let ask_price = round_up_to_tick(fair_value + edge, ctx.tick_size);
        let size = if fair_value > 0.0 {
            self.params.level.notional_usd / fair_value
        } else {
            0.0
        };

        let mut intents = Vec::new();
        if self.side_allowed(Side::Buy, ctx, venue_position) {
            self.sync_side(
                ctx,
                Side::Buy,
                bid_price,
                size,
                self.params.level.edge_bps,
                &mut intents,
            );
        } else {
            self.cancel_side(ctx, Side::Buy, &mut intents);
        }
        if self.side_allowed(Side::Sell, ctx, venue_position) {
            self.sync_side(
                ctx,
                Side::Sell,
                ask_price,
                size,
                self.params.level.edge_bps,
                &mut intents,
            );
        } else {
            self.cancel_side(ctx, Side::Sell, &mut intents);
        }
        intents
    }

    fn on_signal_valid_update(&self, ctx: &ActorContext) -> Vec<OrderIntent> {
        if ctx.fair_value.is_valid {
            Vec::new()
        } else {
            self.cancel_all()
        }
    }

    fn on_order_event(&self, _ctx: &ActorContext, event: &ActorOrderEvent) -> Vec<OrderIntent> {
        if let ActorOrderEventKind::Filled { quantity, .. } = &event.event {
            let signed = match event.side {
                Side::Buy => *quantity,
                Side::Sell => -*quantity,
            };
            let mut portfolio = self.portfolio.write().expect("portfolio poisoned");
            portfolio.apply_fill(&self.params.instrument, signed);
        }
        Vec::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::multi_venue::portfolio::MultiVenuePortfolio;
    use algo_mm_core::{BookEvent, BookLevel};
    use algo_mm_valuation::{SignalSnapshot, SignalValue};

    fn ctx(mid: f64, strategy_position: f64) -> ActorContext {
        ActorContext {
            strategy_position,
            mode: StrategyMode::Normal,
            fair_value: SignalSnapshot {
                value: SignalValue::Number(mid),
                is_valid: true,
            },
            book: BookEvent::new(
                "BINANCE.ETHUSDT",
                vec![BookLevel::new(mid - 0.5, 10.0)],
                vec![BookLevel::new(mid + 0.5, 10.0)],
            ),
            tick_size: 0.01,
            resting_orders: vec![],
        }
    }

    fn level(edge_bps: f64, notional_usd: f64) -> QuoteLevelParams {
        QuoteLevelParams {
            notional_usd,
            edge_bps,
            maintain_bps: 0.0,
        }
    }

    fn build_actor(
        global_rate: f64,
        venue_rate: f64,
        portfolio: SharedPortfolio,
    ) -> MultiVenueConstantEdgeQuoter {
        MultiVenueConstantEdgeQuoter::new(
            MultiVenueQuoterParams {
                id: ActorId::from("MVQ:bn"),
                instrument: InstrumentId::from("BINANCE.ETHUSDT"),
                global_delta_skew_bps_per_100k: global_rate,
                venue_position_skew_bps_per_100k: venue_rate,
                skew_notional_unit_usd: 100_000.0,
                position_offset: 0.0,
                global_position_offset: 0.0,
                min_position: -1_000_000.0,
                max_position: 1_000_000.0,
                level: level(10.0, 1_000.0),
            },
            portfolio,
        )
    }

    #[test]
    fn constant_edge_when_skew_rates_zero() {
        let portfolio = MultiVenuePortfolio::shared();
        let actor = build_actor(0.0, 0.0, portfolio);
        let intents = actor.on_signal_update(&ctx(1000.0, 0.0));
        // edge = 1000 * 10 / 10_000 = 1.0 -> bid 999.0, ask 1001.0
        // size = 1000 / 1000 = 1.0
        assert_eq!(intents.len(), 2);
        assert_eq!(
            intents[0],
            OrderIntent::SubmitLimit {
                actor_id: ActorId::from("MVQ:bn"),
                instrument: InstrumentId::from("BINANCE.ETHUSDT"),
                side: Side::Buy,
                price: 999.0,
                quantity: 1.0,
            }
        );
        assert_eq!(
            intents[1],
            OrderIntent::SubmitLimit {
                actor_id: ActorId::from("MVQ:bn"),
                instrument: InstrumentId::from("BINANCE.ETHUSDT"),
                side: Side::Sell,
                price: 1001.0,
                quantity: 1.0,
            }
        );
    }

    #[test]
    fn skew_matches_kuru_mm_rust_formula() {
        // Mirrors kuru-mm-rust pricing_manager:
        //   mid=1700, global_position=5, venue_position=3, both rates=1.0, unit=100k
        //   global_skew_bps = -(5*1700/100_000)*1.0 = -0.085
        //   venue_skew_bps  = -(3*1700/100_000)*1.0 = -0.051
        //   fv = 1700 + 1700*(-0.085)/10_000 + 1700*(-0.051)/10_000
        //      = 1700 - 0.01445 - 0.00867 = 1699.97688
        let portfolio = MultiVenuePortfolio::shared();
        portfolio
            .write()
            .unwrap()
            .apply_fill(&InstrumentId::from("BINANCE.ETHUSDT"), 3.0);
        // sibling venue contributes +2 to the engine-level global without touching this portfolio entry
        let actor = build_actor(1.0, 1.0, portfolio);
        let mid = 1700.0;
        let global_position = 5.0; // comes from ctx.strategy_position
        let venue_position = 3.0;
        let expected_fv = actor.fair_value_per_venue(mid, global_position, venue_position);
        assert!((expected_fv - 1699.97688).abs() < 1e-6, "fv = {}", expected_fv);
    }

    #[test]
    fn fill_event_updates_portfolio() {
        let portfolio = MultiVenuePortfolio::shared();
        let actor = build_actor(0.0, 0.0, portfolio.clone());
        let event = ActorOrderEvent {
            timestamp: 0,
            client_order_id: algo_mm_core::ClientOrderId::from("c1"),
            actor_id: ActorId::from("MVQ:bn"),
            instrument: InstrumentId::from("BINANCE.ETHUSDT"),
            side: Side::Buy,
            status: crate::ActorOrderStatus::Filled,
            remaining_quantity: 0.0,
            filled_quantity: 2.5,
            event: ActorOrderEventKind::Filled {
                fill_id: "f1".into(),
                price: 1700.0,
                quantity: 2.5,
                fee_quote: 0.0,
            },
        };
        actor.on_order_event(&ctx(1700.0, 0.0), &event);
        let pos = portfolio
            .read()
            .unwrap()
            .venue_position(&InstrumentId::from("BINANCE.ETHUSDT"));
        assert!((pos - 2.5).abs() < 1e-12, "pos = {}", pos);
    }
}
