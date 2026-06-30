use serde::{Deserialize, Serialize};
use std::fmt;

macro_rules! id_type {
    ($name:ident) => {
        #[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
        #[serde(transparent)]
        pub struct $name(String);

        impl $name {
            pub fn new(value: impl Into<String>) -> Self {
                Self(value.into())
            }

            pub fn as_str(&self) -> &str {
                &self.0
            }
        }

        impl From<String> for $name {
            fn from(value: String) -> Self {
                Self(value)
            }
        }

        impl From<&str> for $name {
            fn from(value: &str) -> Self {
                Self(value.to_owned())
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                self.0.fmt(f)
            }
        }
    };
}

id_type!(ExchangeId);
id_type!(InstrumentId);
id_type!(FeedId);
id_type!(SignalId);
id_type!(ActorId);
id_type!(StrategyId);
id_type!(OrderId);
id_type!(ClientOrderId);
id_type!(VenueOrderId);
id_type!(VenueId);

/// Event timestamp in nanoseconds since the Unix epoch.
pub type Timestamp = u64;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PositionSnapshot {
    pub timestamp: Timestamp,
    pub instrument: InstrumentId,
    pub net_quantity: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ReferencePriceTick {
    pub timestamp: Timestamp,
    pub instrument: InstrumentId,
    pub source: String,
    pub price: f64,
    pub is_valid: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct GasBalanceUpdate {
    pub timestamp: Timestamp,
    pub balance: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Side {
    Buy,
    Sell,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OrderType {
    Limit,
    Ioc,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TimeInForce {
    Gtc,
    Ioc,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct BookLevel {
    pub price: f64,
    pub quantity: f64,
}

impl BookLevel {
    pub fn new(price: f64, quantity: f64) -> Self {
        Self { price, quantity }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BookEvent {
    pub instrument: InstrumentId,
    pub bids: Vec<BookLevel>,
    pub asks: Vec<BookLevel>,
}

impl BookEvent {
    pub fn new(
        instrument: impl Into<InstrumentId>,
        bids: impl Into<Vec<BookLevel>>,
        asks: impl Into<Vec<BookLevel>>,
    ) -> Self {
        Self {
            instrument: instrument.into(),
            bids: bids.into(),
            asks: asks.into(),
        }
    }

    pub fn best_bid(&self) -> Option<BookLevel> {
        self.bids.first().copied()
    }

    pub fn best_ask(&self) -> Option<BookLevel> {
        self.asks.first().copied()
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TradeEvent {
    pub instrument: InstrumentId,
    pub price: f64,
    pub quantity: f64,
}

impl TradeEvent {
    pub fn new(instrument: impl Into<InstrumentId>, price: f64, quantity: f64) -> Self {
        Self {
            instrument: instrument.into(),
            price,
            quantity,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct VenueOrderSnapshot {
    pub venue_order_id: VenueOrderId,
    pub client_order_id: Option<ClientOrderId>,
    pub instrument: InstrumentId,
    pub side: Side,
    pub price: f64,
    pub remaining_quantity: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Reconciliation {
    pub timestamp: Timestamp,
    pub venue_id: VenueId,
    pub open_orders: Vec<VenueOrderSnapshot>,
    pub position: Option<PositionSnapshot>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum VenueHealthEvent {
    Silent { venue: VenueId, since: Timestamp },
    SilenceRecovered { venue: VenueId },
    RateLimited { venue: VenueId, cooldown_until: Timestamp },
    PersistentRateLimit { venue: VenueId, hits_in_window: u32 },
    StaleTargetDropped {
        venue: VenueId,
        client_order_id: ClientOrderId,
        age_ns: u64,
    },
    QueueBackup { venue: VenueId, depth: usize },
    Disconnected { venue: VenueId },
    Reconnected { venue: VenueId },
}

/// Aggregate health state of a venue, derived by folding `VenueHealthEvent`s.
/// Held in `StrategyState.venue_health` as the engine's view of each venue.
#[derive(Clone, Debug, PartialEq)]
pub enum VenueHealth {
    Healthy,
    Degraded { reason: String, since: Timestamp },
    Halted { reason: String, since: Timestamp },
}

impl Default for VenueHealth {
    fn default() -> Self {
        Self::Healthy
    }
}

impl VenueHealth {
    /// Fold a `VenueHealthEvent` into this aggregate state.
    /// Conservative policy: Disconnected / PersistentRateLimit halt the venue;
    /// Silent / RateLimited degrade it; recovery transitions back to Healthy.
    /// `StaleTargetDropped` and `QueueBackup` are per-request anomalies and do
    /// not alter the aggregate.
    pub fn apply_event(&mut self, event: &VenueHealthEvent) {
        *self = match event {
            VenueHealthEvent::Silent { since, .. } => Self::Degraded {
                reason: "silent".to_owned(),
                since: *since,
            },
            VenueHealthEvent::SilenceRecovered { .. } => Self::Healthy,
            VenueHealthEvent::RateLimited { cooldown_until, .. } => Self::Degraded {
                reason: "rate_limited".to_owned(),
                since: *cooldown_until,
            },
            VenueHealthEvent::PersistentRateLimit { .. } => Self::Halted {
                reason: "persistent_rate_limit".to_owned(),
                since: 0,
            },
            VenueHealthEvent::Disconnected { .. } => Self::Halted {
                reason: "disconnected".to_owned(),
                since: 0,
            },
            VenueHealthEvent::Reconnected { .. } => Self::Healthy,
            VenueHealthEvent::StaleTargetDropped { .. }
            | VenueHealthEvent::QueueBackup { .. } => return,
        };
    }
}

