use algo_mm_core::{
    ClientOrderId, InstrumentId, OrderType, Side, TimeInForce, Timestamp, VenueId, VenueOrderId,
};
use algo_mm_execution::{
    CancelOrderRequest, ExecutionError, ExecutionVenue, ModifyOrderRequest, OrderEvent,
    OrderRequest, Reconciliation, SubmitOrderRequest, VenueExecutionAdapter, VenueHealthEvent,
};
use algo_mm_feed::{BookUpdate, Feed, FeedBookLevel, TradeUpdate};
use futures_util::{SinkExt, StreamExt};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::fmt;
use tokio::net::TcpStream;
use tokio_tungstenite::{MaybeTlsStream, WebSocketStream, connect_async, tungstenite::Message};

pub const DEFAULT_KURU_REST_BASE_URL: &str = "https://exchange.kuru.io";
pub const DEFAULT_KURU_WEBSOCKET_URL: &str = "wss://ws.kuru.io/ws";

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct KuruMarket {
    pub instrument: InstrumentId,
    pub market_address: String,
    pub symbol: String,
}

impl KuruMarket {
    pub fn new(instrument: impl Into<InstrumentId>, market_address: impl Into<String>) -> Self {
        let instrument = instrument.into();
        let symbol = instrument.as_str().to_owned();
        Self {
            instrument,
            market_address: market_address.into(),
            symbol,
        }
    }

    pub fn with_symbol(
        instrument: impl Into<InstrumentId>,
        market_address: impl Into<String>,
        symbol: impl Into<String>,
    ) -> Self {
        Self {
            instrument: instrument.into(),
            market_address: market_address.into(),
            symbol: symbol.into(),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum KuruBookState {
    Proposed,
    Voted,
    Finalized,
    #[default]
    Committed,
}

impl KuruBookState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Proposed => "proposed",
            Self::Voted => "voted",
            Self::Finalized => "finalized",
            Self::Committed => "committed",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KuruDepthSnapshotRequest {
    pub symbol: String,
    pub limit: u16,
    pub state: KuruBookState,
}

impl KuruDepthSnapshotRequest {
    pub fn new(symbol: impl Into<String>) -> Self {
        Self {
            symbol: symbol.into(),
            limit: 100,
            state: KuruBookState::Committed,
        }
    }

    pub fn with_limit(mut self, limit: u16) -> Result<Self, KuruMarketDataClientError> {
        validate_depth_limit(limit)?;
        self.limit = limit;
        Ok(self)
    }

    pub fn with_state(mut self, state: KuruBookState) -> Self {
        self.state = state;
        self
    }

    pub fn for_market(market: &KuruMarket) -> Self {
        Self::new(market.symbol.clone())
    }

    pub fn rest_symbol(&self) -> String {
        self.symbol.to_ascii_uppercase()
    }

    pub fn query_params(&self) -> [(&'static str, String); 3] {
        [
            ("symbol", self.rest_symbol()),
            ("limit", self.limit.to_string()),
            ("state", self.state.as_str().to_owned()),
        ]
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum KuruWebSocketSubscription {
    Depth {
        symbol: String,
    },
    DepthForState {
        symbol: String,
        state: KuruBookState,
    },
    Trade {
        symbol: String,
    },
}

impl KuruWebSocketSubscription {
    pub fn depth(symbol: impl Into<String>) -> Self {
        Self::Depth {
            symbol: symbol.into(),
        }
    }

    pub fn depth_for_state(symbol: impl Into<String>, state: KuruBookState) -> Self {
        Self::DepthForState {
            symbol: symbol.into(),
            state,
        }
    }

    pub fn trade(symbol: impl Into<String>) -> Self {
        Self::Trade {
            symbol: symbol.into(),
        }
    }

    pub fn stream_name(&self) -> String {
        match self {
            Self::Depth { symbol } => format!("{}@depth", websocket_symbol(symbol)),
            Self::DepthForState { symbol, state } => {
                format!("{}@depth@{}", websocket_symbol(symbol), state.as_str())
            }
            Self::Trade { symbol } => format!("{}@trade", websocket_symbol(symbol)),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct KuruWebSocketControlMessage {
    pub method: String,
    pub params: Vec<String>,
    pub id: u64,
}

impl KuruWebSocketControlMessage {
    pub fn subscribe(subscriptions: &[KuruWebSocketSubscription], id: u64) -> Self {
        Self {
            method: "SUBSCRIBE".to_owned(),
            params: subscriptions
                .iter()
                .map(KuruWebSocketSubscription::stream_name)
                .collect(),
            id,
        }
    }

    pub fn unsubscribe(subscriptions: &[KuruWebSocketSubscription], id: u64) -> Self {
        Self {
            method: "UNSUBSCRIBE".to_owned(),
            params: subscriptions
                .iter()
                .map(KuruWebSocketSubscription::stream_name)
                .collect(),
            id,
        }
    }

    pub fn to_json(&self) -> Result<String, KuruMarketDataClientError> {
        Ok(serde_json::to_string(self)?)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct KuruVenueOptions {
    pub limit_post_only: bool,
    pub ioc_fill_or_kill: bool,
    pub ioc_use_margin: bool,
}

impl Default for KuruVenueOptions {
    fn default() -> Self {
        Self {
            limit_post_only: true,
            ioc_fill_or_kill: false,
            ioc_use_margin: false,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct KuruLimitOrderRequest {
    pub timestamp: Timestamp,
    pub client_order_id: ClientOrderId,
    pub instrument: InstrumentId,
    pub market_address: String,
    pub side: Side,
    pub is_buy: bool,
    pub price: f64,
    pub size: f64,
    pub post_only: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct KuruIocOrderRequest {
    pub timestamp: Timestamp,
    pub client_order_id: ClientOrderId,
    pub instrument: InstrumentId,
    pub market_address: String,
    pub side: Side,
    pub is_buy: bool,
    pub limit_price: f64,
    pub base_quantity: f64,
    pub size: f64,
    pub min_amount_out: f64,
    pub fill_or_kill: bool,
    pub is_margin: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct KuruCancelOrderRequest {
    pub timestamp: Timestamp,
    pub client_order_id: ClientOrderId,
    pub venue_order_id: VenueOrderId,
    pub instrument: InstrumentId,
    pub market_address: String,
    pub side: Side,
    pub is_buy: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct KuruQuoteLevel {
    pub price: f64,
    pub size: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct KuruQuoteLadderRequest {
    pub timestamp: Timestamp,
    pub client_order_id: ClientOrderId,
    pub instrument: InstrumentId,
    pub market_address: String,
    pub bids: Vec<KuruQuoteLevel>,
    pub asks: Vec<KuruQuoteLevel>,
    pub replace_existing: bool,
    pub post_only: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct KuruVaultQuoteLevel {
    pub client_order_id: ClientOrderId,
    pub instrument: InstrumentId,
    pub market_address: String,
    pub side: Side,
    pub is_buy: bool,
    pub price: f64,
    pub size: f64,
    pub post_only: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct KuruVaultReplaceAllRequest {
    pub timestamp: Timestamp,
    pub instrument: InstrumentId,
    pub market_address: String,
    pub buys: Vec<KuruVaultQuoteLevel>,
    pub sells: Vec<KuruVaultQuoteLevel>,
    pub reason: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct KuruVaultCancelAllRequest {
    pub timestamp: Timestamp,
    pub instrument: InstrumentId,
    pub market_address: String,
    pub reason: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct KuruVaultCreatedOrder {
    pub side: Side,
    pub venue_order_id: VenueOrderId,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct KuruVaultCommandOutcome {
    pub created_orders: Vec<KuruVaultCreatedOrder>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct KuruModifyOrderRequest {
    pub timestamp: Timestamp,
    pub client_order_id: ClientOrderId,
    pub venue_order_id: VenueOrderId,
    pub instrument: InstrumentId,
    pub market_address: String,
    pub side: Side,
    pub is_buy: bool,
    pub price: f64,
    pub size: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum KuruOrderEvent {
    Accepted {
        timestamp: Timestamp,
        client_order_id: ClientOrderId,
        venue_order_id: VenueOrderId,
    },
    Rejected {
        timestamp: Timestamp,
        client_order_id: ClientOrderId,
        reason: String,
    },
    CancelAccepted {
        timestamp: Timestamp,
        client_order_id: ClientOrderId,
    },
    CancelRejected {
        timestamp: Timestamp,
        client_order_id: ClientOrderId,
        reason: String,
    },
    ModifyAccepted {
        timestamp: Timestamp,
        client_order_id: ClientOrderId,
        price: f64,
        quantity: f64,
    },
    ModifyRejected {
        timestamp: Timestamp,
        client_order_id: ClientOrderId,
        reason: String,
    },
    Filled {
        timestamp: Timestamp,
        client_order_id: ClientOrderId,
        fill_id: String,
        side: Side,
        price: f64,
        quantity: f64,
        fee_quote: f64,
    },
    Expired {
        timestamp: Timestamp,
        client_order_id: ClientOrderId,
    },
}

pub type KuruBookLevels = Vec<(String, String)>;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct KuruDepthSnapshot {
    #[serde(rename = "lastUpdateId")]
    pub last_update_id: u64,
    #[serde(rename = "E")]
    pub event_time_ms: u64,
    #[serde(rename = "T")]
    pub block_time_s: u64,
    pub bids: KuruBookLevels,
    pub asks: KuruBookLevels,
}

impl KuruDepthSnapshot {
    pub fn to_feed(&self, market: &KuruMarket) -> Result<Feed, KuruMarketDataError> {
        Ok(Feed::from_levels(
            market.instrument.clone(),
            parse_levels(Side::Buy, &self.bids)?,
            parse_levels(Side::Sell, &self.asks)?,
        ))
    }

    pub fn apply_to_feed(
        &self,
        market: &KuruMarket,
        feed: &mut Feed,
    ) -> Result<Vec<BookUpdate>, KuruMarketDataError> {
        if feed.instrument() != &market.instrument {
            return Err(KuruMarketDataError::UnsupportedInstrument {
                expected: market.instrument.clone(),
                actual: feed.instrument().clone(),
            });
        }

        let timestamp = self.timestamp();
        let mut updates = Vec::with_capacity(self.bids.len() + self.asks.len());
        for (price, quantity) in parse_price_quantities(Side::Buy, &self.bids)? {
            updates.push(feed.update_level_quantity(timestamp, Side::Buy, price, quantity));
        }
        for (price, quantity) in parse_price_quantities(Side::Sell, &self.asks)? {
            updates.push(feed.update_level_quantity(timestamp, Side::Sell, price, quantity));
        }
        Ok(updates)
    }

    pub fn timestamp(&self) -> Timestamp {
        millis_to_timestamp(self.event_time_ms)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct KuruDepthUpdate {
    #[serde(rename = "e")]
    pub event_type: String,
    #[serde(rename = "E")]
    pub event_time_ms: u64,
    #[serde(rename = "T")]
    pub block_time_s: u64,
    #[serde(rename = "s")]
    pub symbol: String,
    #[serde(rename = "U")]
    pub first_update_id: u64,
    #[serde(rename = "u")]
    pub final_update_id: u64,
    #[serde(rename = "b")]
    pub bids: KuruBookLevels,
    #[serde(rename = "a")]
    pub asks: KuruBookLevels,
}

impl KuruDepthUpdate {
    pub fn timestamp(&self) -> Timestamp {
        millis_to_timestamp(self.event_time_ms)
    }

    pub fn apply_to_feed(
        &self,
        market: &KuruMarket,
        feed: &mut Feed,
    ) -> Result<Vec<BookUpdate>, KuruMarketDataError> {
        ensure_depth_update_event_type(&self.event_type)?;
        ensure_symbol(&self.symbol, market)?;
        if feed.instrument() != &market.instrument {
            return Err(KuruMarketDataError::UnsupportedInstrument {
                expected: market.instrument.clone(),
                actual: feed.instrument().clone(),
            });
        }

        let timestamp = self.timestamp();
        let mut updates = Vec::with_capacity(self.bids.len() + self.asks.len());
        for (price, quantity) in parse_price_quantities(Side::Buy, &self.bids)? {
            updates.push(feed.update_level_quantity(timestamp, Side::Buy, price, quantity));
        }
        for (price, quantity) in parse_price_quantities(Side::Sell, &self.asks)? {
            updates.push(feed.update_level_quantity(timestamp, Side::Sell, price, quantity));
        }
        Ok(updates)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct KuruTradeStreamUpdate {
    #[serde(rename = "e")]
    pub event_type: String,
    #[serde(rename = "E")]
    pub event_time_ms: u64,
    #[serde(rename = "T")]
    pub block_time_s: u64,
    #[serde(rename = "s")]
    pub symbol: String,
    #[serde(rename = "t")]
    pub trade_id: String,
    #[serde(rename = "p")]
    pub price: String,
    #[serde(rename = "q")]
    pub quantity: String,
    #[serde(rename = "b")]
    pub block_number: u64,
    #[serde(rename = "m")]
    pub buyer_is_maker: bool,
    #[serde(rename = "M")]
    pub ignored: bool,
}

impl KuruTradeStreamUpdate {
    pub fn timestamp(&self) -> Timestamp {
        millis_to_timestamp(self.event_time_ms)
    }

    pub fn to_trade_update(
        &self,
        mode: KuruTradeSideMode,
    ) -> Result<TradeUpdate, KuruMarketDataError> {
        ensure_trade_event_type(&self.event_type)?;
        let maker_side = if self.buyer_is_maker {
            Side::Buy
        } else {
            Side::Sell
        };
        let side = match mode {
            KuruTradeSideMode::MakerOrder => maker_side,
            KuruTradeSideMode::Taker => opposite_side(maker_side),
        };

        Ok(TradeUpdate::new(
            self.timestamp(),
            side,
            parse_finite_positive("price", &self.price, None)?,
            parse_finite_positive("quantity", &self.quantity, Some(side))?,
        ))
    }

    pub fn to_trade_update_for_market(
        &self,
        market: &KuruMarket,
        mode: KuruTradeSideMode,
    ) -> Result<TradeUpdate, KuruMarketDataError> {
        ensure_symbol(&self.symbol, market)?;
        self.to_trade_update(mode)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct KuruOrderBookTradeEvent {
    pub timestamp_ms: u64,
    pub order_id: VenueOrderId,
    pub market_address: String,
    pub maker: String,
    pub taker: String,
    pub origin: String,
    pub is_buy: bool,
    pub price: String,
    pub updated_size: String,
    pub filled_size: String,
}

impl KuruOrderBookTradeEvent {
    pub fn to_trade_update(
        &self,
        mode: KuruTradeSideMode,
    ) -> Result<TradeUpdate, KuruMarketDataError> {
        let maker_side = is_buy_to_side(self.is_buy);
        let side = match mode {
            KuruTradeSideMode::MakerOrder => maker_side,
            KuruTradeSideMode::Taker => opposite_side(maker_side),
        };

        Ok(TradeUpdate::new(
            millis_to_timestamp(self.timestamp_ms),
            side,
            parse_finite_positive("price", &self.price, None)?,
            parse_finite_positive("filled_size", &self.filled_size, Some(side))?,
        ))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum KuruTradeSideMode {
    MakerOrder,
    Taker,
}

impl From<KuruOrderEvent> for OrderEvent {
    fn from(event: KuruOrderEvent) -> Self {
        match event {
            KuruOrderEvent::Accepted {
                timestamp,
                client_order_id,
                venue_order_id,
            } => Self::Accepted {
                timestamp,
                client_order_id,
                venue_order_id,
            },
            KuruOrderEvent::Rejected {
                timestamp,
                client_order_id,
                reason,
            } => Self::Rejected {
                timestamp,
                client_order_id,
                reason,
            },
            KuruOrderEvent::CancelAccepted {
                timestamp,
                client_order_id,
            } => Self::CancelAccepted {
                timestamp,
                client_order_id,
            },
            KuruOrderEvent::CancelRejected {
                timestamp,
                client_order_id,
                reason,
            } => Self::CancelRejected {
                timestamp,
                client_order_id,
                reason,
            },
            KuruOrderEvent::ModifyAccepted {
                timestamp,
                client_order_id,
                price,
                quantity,
            } => Self::ModifyAccepted {
                timestamp,
                client_order_id,
                price,
                quantity,
            },
            KuruOrderEvent::ModifyRejected {
                timestamp,
                client_order_id,
                reason,
            } => Self::ModifyRejected {
                timestamp,
                client_order_id,
                reason,
            },
            KuruOrderEvent::Filled {
                timestamp,
                client_order_id,
                fill_id,
                side,
                price,
                quantity,
                fee_quote,
            } => Self::Filled {
                timestamp,
                client_order_id,
                fill_id,
                side,
                price,
                quantity,
                fee_quote,
            },
            KuruOrderEvent::Expired {
                timestamp,
                client_order_id,
            } => Self::Expired {
                timestamp,
                client_order_id,
            },
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum KuruRequestError {
    UnsupportedInstrument {
        expected: InstrumentId,
        actual: InstrumentId,
    },
    UnsupportedSubmitShape {
        order_type: OrderType,
        time_in_force: TimeInForce,
    },
    MissingVenueOrderId {
        client_order_id: ClientOrderId,
    },
    InvalidQuantity {
        field: &'static str,
        value: f64,
    },
    UnsupportedVaultRequest {
        reason: String,
    },
}

#[derive(Clone, Debug, PartialEq)]
pub enum KuruMarketDataError {
    UnsupportedInstrument {
        expected: InstrumentId,
        actual: InstrumentId,
    },
    UnsupportedSymbol {
        expected: String,
        actual: String,
    },
    InvalidEventType {
        expected: &'static str,
        actual: String,
    },
    InvalidLevel {
        side: Option<Side>,
        field: &'static str,
        value: String,
    },
}

#[derive(Debug)]
pub enum KuruMarketDataClientError {
    Http(Box<reqwest::Error>),
    WebSocket(Box<tokio_tungstenite::tungstenite::Error>),
    Json(Box<serde_json::Error>),
    MarketData(KuruMarketDataError),
    InvalidRequest(String),
    Protocol(String),
}

impl fmt::Display for KuruMarketDataClientError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Http(error) => error.fmt(f),
            Self::WebSocket(error) => error.fmt(f),
            Self::Json(error) => error.fmt(f),
            Self::MarketData(error) => error.fmt(f),
            Self::InvalidRequest(message) => {
                write!(f, "invalid Kuru market-data request: {message}")
            }
            Self::Protocol(message) => write!(f, "Kuru market-data protocol error: {message}"),
        }
    }
}

impl std::error::Error for KuruMarketDataClientError {}

impl From<reqwest::Error> for KuruMarketDataClientError {
    fn from(error: reqwest::Error) -> Self {
        Self::Http(Box::new(error))
    }
}

impl From<tokio_tungstenite::tungstenite::Error> for KuruMarketDataClientError {
    fn from(error: tokio_tungstenite::tungstenite::Error) -> Self {
        Self::WebSocket(Box::new(error))
    }
}

impl From<serde_json::Error> for KuruMarketDataClientError {
    fn from(error: serde_json::Error) -> Self {
        Self::Json(Box::new(error))
    }
}

impl From<KuruMarketDataError> for KuruMarketDataClientError {
    fn from(error: KuruMarketDataError) -> Self {
        Self::MarketData(error)
    }
}

impl fmt::Display for KuruMarketDataError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnsupportedInstrument { expected, actual } => {
                write!(
                    f,
                    "feed instrument {actual} does not match Kuru market instrument {expected}"
                )
            }
            Self::UnsupportedSymbol { expected, actual } => {
                write!(
                    f,
                    "payload symbol {actual} does not match Kuru market symbol {expected}"
                )
            }
            Self::InvalidEventType { expected, actual } => {
                write!(
                    f,
                    "invalid Kuru market-data event type {actual}; expected {expected}"
                )
            }
            Self::InvalidLevel { side, field, value } => {
                write!(f, "invalid Kuru market-data {field}")?;
                if let Some(side) = side {
                    write!(f, " on {side:?}")?;
                }
                write!(f, ": {value}")
            }
        }
    }
}

impl std::error::Error for KuruMarketDataError {}

impl fmt::Display for KuruRequestError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnsupportedInstrument { expected, actual } => {
                write!(
                    f,
                    "request instrument {actual} does not match Kuru market instrument {expected}"
                )
            }
            Self::UnsupportedSubmitShape {
                order_type,
                time_in_force,
            } => {
                write!(
                    f,
                    "unsupported Kuru submit shape: order_type={order_type:?}, time_in_force={time_in_force:?}"
                )
            }
            Self::MissingVenueOrderId { client_order_id } => {
                write!(
                    f,
                    "cannot cancel Kuru order {client_order_id} without a venue order id"
                )
            }
            Self::InvalidQuantity { field, value } => {
                write!(f, "invalid Kuru {field}: {value}")
            }
            Self::UnsupportedVaultRequest { reason } => {
                write!(f, "unsupported Kuru vault request: {reason}")
            }
        }
    }
}

impl std::error::Error for KuruRequestError {}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KuruClientError {
    message: String,
}

impl KuruClientError {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }

    pub fn message(&self) -> &str {
        &self.message
    }
}

impl fmt::Display for KuruClientError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.message.fmt(f)
    }
}

impl std::error::Error for KuruClientError {}

pub trait KuruExecutionClient {
    fn submit_limit(&mut self, request: KuruLimitOrderRequest) -> Result<(), KuruClientError>;
    fn submit_ioc(&mut self, request: KuruIocOrderRequest) -> Result<(), KuruClientError>;
    fn modify_order(&mut self, request: KuruModifyOrderRequest) -> Result<(), KuruClientError>;
    fn cancel_order(&mut self, request: KuruCancelOrderRequest) -> Result<(), KuruClientError>;
    fn submit_quote_ladder(
        &mut self,
        request: KuruQuoteLadderRequest,
    ) -> Result<(), KuruClientError>;
    fn poll_events(&mut self) -> Vec<KuruOrderEvent>;
}

pub trait KuruVaultExecutionClient {
    fn replace_all(
        &mut self,
        request: KuruVaultReplaceAllRequest,
    ) -> Result<KuruVaultCommandOutcome, KuruClientError>;

    fn cancel_all(
        &mut self,
        request: KuruVaultCancelAllRequest,
    ) -> Result<KuruVaultCommandOutcome, KuruClientError>;

    fn poll_events(&mut self) -> Vec<KuruOrderEvent> {
        Vec::new()
    }
}

#[cfg(feature = "kuru-sdk-executor")]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KuruSdkVaultConnectionConfig {
    pub rpc_url: String,
    pub private_key_env: String,
    pub entry_point: String,
    pub vault: String,
    pub orderbook: String,
    pub startup_cancel_all: bool,
}

#[cfg(feature = "kuru-sdk-executor")]
pub struct KuruSdkVaultClient {
    runtime: tokio::runtime::Runtime,
    vault: kuru_sdk::VaultHandle<kuru_sdk::AlloyProviderWithSigner>,
}

#[cfg(feature = "kuru-sdk-executor")]
impl KuruSdkVaultClient {
    pub fn connect(config: KuruSdkVaultConnectionConfig) -> Result<Self, KuruClientError> {
        let private_key = std::env::var(&config.private_key_env).map_err(|error| {
            KuruClientError::new(format!(
                "failed to read private key env {}: {error}",
                config.private_key_env
            ))
        })?;
        let signer = private_key.parse().map_err(|error| {
            KuruClientError::new(format!(
                "invalid private key in {}: {error}",
                config.private_key_env
            ))
        })?;
        let provider = kuru_sdk::AlloyProviderWithSigner::new_http(&config.rpc_url, signer)
            .map_err(|error| KuruClientError::new(error.to_string()))?;
        let entry_point = parse_sdk_address(&config.entry_point, "entry_point")?;
        let vault_address = parse_sdk_address(&config.vault, "vault")?;
        let orderbook = parse_sdk_address(&config.orderbook, "orderbook")?;
        let execution = kuru_sdk::ExecutionConfig {
            startup_cancel_all: config.startup_cancel_all,
            ..Default::default()
        };
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .map_err(|error| {
                KuruClientError::new(format!("failed to build tokio runtime: {error}"))
            })?;
        let vault = runtime
            .block_on(async move {
                let sdk = kuru_sdk::KuruSdk::new(
                    kuru_sdk::KuruSdkConfig::local(provider).with_execution_config(execution),
                )
                .await?;
                sdk.init_vault(kuru_sdk::VaultConfig {
                    entry_point,
                    vault: vault_address,
                    orderbook,
                })
                .await
            })
            .map_err(|error| KuruClientError::new(error.to_string()))?;
        Ok(Self { runtime, vault })
    }
}

#[cfg(feature = "kuru-sdk-executor")]
impl KuruVaultExecutionClient for KuruSdkVaultClient {
    fn replace_all(
        &mut self,
        request: KuruVaultReplaceAllRequest,
    ) -> Result<KuruVaultCommandOutcome, KuruClientError> {
        let levels = kuru_sdk::ReplaceAllLevels {
            buys: request
                .buys
                .iter()
                .map(sdk_order_level)
                .collect::<Result<Vec<_>, _>>()?,
            sells: request
                .sells
                .iter()
                .map(sdk_order_level)
                .collect::<Result<Vec<_>, _>>()?,
            reason: request.reason,
        };
        let outcome = self
            .runtime
            .block_on(self.vault.replace_all(levels))
            .map_err(|error| KuruClientError::new(error.to_string()))?;
        sdk_outcome_to_vault_outcome(&outcome)
    }

    fn cancel_all(
        &mut self,
        request: KuruVaultCancelAllRequest,
    ) -> Result<KuruVaultCommandOutcome, KuruClientError> {
        let outcome = self
            .runtime
            .block_on(self.vault.cancel_all(request.reason))
            .map_err(|error| KuruClientError::new(error.to_string()))?;
        sdk_outcome_to_vault_outcome(&outcome)
    }
}

#[cfg(feature = "kuru-sdk-executor")]
fn parse_sdk_address<T>(value: &str, field: &'static str) -> Result<T, KuruClientError>
where
    T: std::str::FromStr,
    T::Err: fmt::Display,
{
    value
        .parse()
        .map_err(|error| KuruClientError::new(format!("invalid Kuru {field} address: {error}")))
}

#[cfg(feature = "kuru-sdk-executor")]
fn sdk_order_level(level: &KuruVaultQuoteLevel) -> Result<kuru_sdk::OrderLevel, KuruClientError> {
    kuru_sdk::OrderLevel::decimal(sdk_decimal(level.price), sdk_decimal(level.size))
        .map_err(|error| KuruClientError::new(error.to_string()))
}

#[cfg(feature = "kuru-sdk-executor")]
fn sdk_decimal(value: f64) -> String {
    value.to_string()
}

#[cfg(feature = "kuru-sdk-executor")]
fn sdk_outcome_to_vault_outcome(
    outcome: &kuru_sdk::TxOutcome,
) -> Result<KuruVaultCommandOutcome, KuruClientError> {
    if outcome.status != kuru_sdk::TxStatus::Confirmed {
        return Err(KuruClientError::new(format!(
            "Kuru vault transaction did not confirm: status={:?}, tx={:?}",
            outcome.status, outcome.tx_hash
        )));
    }
    let Some(receipt) = &outcome.receipt else {
        return Err(KuruClientError::new(format!(
            "Kuru vault transaction confirmed without receipt: tx={:?}",
            outcome.tx_hash
        )));
    };

    let mut created_orders = Vec::new();
    for (index, log) in receipt.logs.iter().enumerate() {
        if log.topics.is_empty() {
            continue;
        }
        let events = kuru_sdk::decode_orderbook_log(
            &outcome.market,
            &kuru_sdk::RpcLog {
                address: log.address,
                topics: log.topics.clone(),
                data: log.data.clone(),
                block_number: log.block_number,
                transaction_index: log.transaction_index,
                log_index: log.log_index,
                transaction_hash: log.transaction_hash,
                removed: false,
            },
            log.log_index.unwrap_or(index as u64),
        )
        .map_err(|error| KuruClientError::new(error.to_string()))?;
        for event in events {
            if let kuru_sdk::KuruEventKind::OrderUpdate(update) = event.kind
                && update.status == kuru_sdk::OrderUpdateStatus::Created
            {
                created_orders.push(KuruVaultCreatedOrder {
                    side: side_from_sdk(update.side),
                    venue_order_id: VenueOrderId::from(update.order_id.as_u64().to_string()),
                });
            }
        }
    }
    Ok(KuruVaultCommandOutcome { created_orders })
}

#[cfg(feature = "kuru-sdk-executor")]
fn side_from_sdk(side: kuru_sdk::Side) -> Side {
    match side {
        kuru_sdk::Side::Buy => Side::Buy,
        kuru_sdk::Side::Sell => Side::Sell,
    }
}

pub trait KuruMarketDataClient {
    fn depth_snapshot(
        &self,
        request: &KuruDepthSnapshotRequest,
    ) -> Result<KuruDepthSnapshot, KuruMarketDataClientError>;
}

pub struct KuruHttpMarketDataClient {
    client: reqwest::blocking::Client,
    base_url: String,
}

impl KuruHttpMarketDataClient {
    pub fn new() -> Self {
        Self::with_base_url(DEFAULT_KURU_REST_BASE_URL)
    }

    pub fn with_base_url(base_url: impl Into<String>) -> Self {
        Self {
            client: reqwest::blocking::Client::new(),
            base_url: base_url.into(),
        }
    }

    pub fn endpoint(&self) -> String {
        format!("{}/api/v3/depth", self.base_url.trim_end_matches('/'))
    }
}

impl Default for KuruHttpMarketDataClient {
    fn default() -> Self {
        Self::new()
    }
}

impl KuruMarketDataClient for KuruHttpMarketDataClient {
    fn depth_snapshot(
        &self,
        request: &KuruDepthSnapshotRequest,
    ) -> Result<KuruDepthSnapshot, KuruMarketDataClientError> {
        validate_depth_limit(request.limit)?;
        let response = self
            .client
            .get(self.endpoint())
            .query(&request.query_params())
            .send()?
            .error_for_status()?;
        Ok(response.json()?)
    }
}

pub struct KuruWebSocketMarketDataStream {
    stream: WebSocketStream<MaybeTlsStream<TcpStream>>,
}

impl KuruWebSocketMarketDataStream {
    pub async fn connect(
        websocket_url: &str,
        subscriptions: &[KuruWebSocketSubscription],
    ) -> Result<Self, KuruMarketDataClientError> {
        let (mut stream, _) = connect_async(websocket_url).await?;
        let subscribe = KuruWebSocketControlMessage::subscribe(subscriptions, 1).to_json()?;
        stream.send(Message::Text(subscribe.into())).await?;
        Ok(Self { stream })
    }

    pub async fn next_event(
        &mut self,
    ) -> Result<Option<KuruMarketDataEvent>, KuruMarketDataClientError> {
        while let Some(message) = self.stream.next().await {
            match message? {
                Message::Text(text) => {
                    if let Some(event) = decode_kuru_market_data_message(&text)? {
                        return Ok(Some(event));
                    }
                }
                Message::Binary(bytes) => {
                    let text = String::from_utf8(bytes.to_vec()).map_err(|error| {
                        KuruMarketDataClientError::Protocol(format!(
                            "non-UTF8 binary websocket payload: {error}"
                        ))
                    })?;
                    if let Some(event) = decode_kuru_market_data_message(&text)? {
                        return Ok(Some(event));
                    }
                }
                Message::Ping(payload) => {
                    self.stream.send(Message::Pong(payload)).await?;
                }
                Message::Close(_) => return Ok(None),
                Message::Pong(_) | Message::Frame(_) => {}
            }
        }
        Ok(None)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum KuruMarketDataEvent {
    Depth(KuruDepthUpdate),
    Trade(KuruTradeStreamUpdate),
}

pub fn decode_kuru_market_data_message(
    input: &str,
) -> Result<Option<KuruMarketDataEvent>, KuruMarketDataClientError> {
    let value = serde_json::from_str::<serde_json::Value>(input)?;
    if value.get("result").is_some() && value.get("id").is_some() {
        return Ok(None);
    }

    let payload = value.get("data").cloned().unwrap_or(value);
    let Some(event_type) = payload.get("e").and_then(serde_json::Value::as_str) else {
        return Ok(None);
    };

    match event_type {
        "depthUpdate" => Ok(Some(KuruMarketDataEvent::Depth(serde_json::from_value(
            payload,
        )?))),
        "trade" => Ok(Some(KuruMarketDataEvent::Trade(serde_json::from_value(
            payload,
        )?))),
        other => Err(KuruMarketDataClientError::Protocol(format!(
            "unknown Kuru market-data event type {other}"
        ))),
    }
}

pub struct KuruExecutionVenue<C> {
    client: C,
    market: KuruMarket,
    options: KuruVenueOptions,
    pending_events: VecDeque<OrderEvent>,
    venue_id: VenueId,
    instruments: Vec<InstrumentId>,
}

impl<C> KuruExecutionVenue<C> {
    pub fn new(client: C, market: KuruMarket) -> Self {
        Self::with_options(client, market, KuruVenueOptions::default())
    }

    pub fn with_options(client: C, market: KuruMarket, options: KuruVenueOptions) -> Self {
        let instruments = vec![market.instrument.clone()];
        Self {
            client,
            market,
            options,
            pending_events: VecDeque::new(),
            venue_id: VenueId::new("kuru"),
            instruments,
        }
    }

    pub fn with_venue_id(mut self, venue_id: VenueId) -> Self {
        self.venue_id = venue_id;
        self
    }

    pub fn market(&self) -> &KuruMarket {
        &self.market
    }

    pub fn options(&self) -> KuruVenueOptions {
        self.options
    }

    pub fn client(&self) -> &C {
        &self.client
    }

    pub fn client_mut(&mut self) -> &mut C {
        &mut self.client
    }

    pub fn into_inner(self) -> C {
        self.client
    }
}

impl<C: KuruExecutionClient> KuruExecutionVenue<C> {
    pub fn submit_quote_ladder(
        &mut self,
        request: KuruQuoteLadderRequest,
    ) -> Result<(), ExecutionError> {
        validate_kuru_quote_ladder(&request, &self.market).map_err(request_error)?;
        self.client
            .submit_quote_ladder(request)
            .map_err(client_error)
    }
}

#[derive(Clone, Debug, PartialEq)]
struct KuruVaultActiveOrder {
    venue_order_id: VenueOrderId,
    side: Side,
    price: f64,
    size: f64,
}

pub struct KuruVaultExecutionVenue<C> {
    client: C,
    market: KuruMarket,
    options: KuruVenueOptions,
    pending_events: VecDeque<OrderEvent>,
    active_orders: BTreeMap<ClientOrderId, KuruVaultActiveOrder>,
    venue_id: VenueId,
    instruments: Vec<InstrumentId>,
}

impl<C> KuruVaultExecutionVenue<C> {
    pub fn new(client: C, market: KuruMarket) -> Self {
        Self::with_options(client, market, KuruVenueOptions::default())
    }

    pub fn with_options(client: C, market: KuruMarket, options: KuruVenueOptions) -> Self {
        let instruments = vec![market.instrument.clone()];
        Self {
            client,
            market,
            options,
            pending_events: VecDeque::new(),
            active_orders: BTreeMap::new(),
            venue_id: VenueId::new("kuru"),
            instruments,
        }
    }

    pub fn with_venue_id(mut self, venue_id: VenueId) -> Self {
        self.venue_id = venue_id;
        self
    }

    pub fn market(&self) -> &KuruMarket {
        &self.market
    }

    pub fn options(&self) -> KuruVenueOptions {
        self.options
    }

    pub fn client(&self) -> &C {
        &self.client
    }

    pub fn client_mut(&mut self) -> &mut C {
        &mut self.client
    }

    pub fn active_order_count(&self) -> usize {
        self.active_orders.len()
    }

    pub fn into_inner(self) -> C {
        self.client
    }
}

impl<C: KuruExecutionClient> ExecutionVenue for KuruExecutionVenue<C> {
    fn submit(&mut self, request: SubmitOrderRequest) -> Result<(), ExecutionError> {
        match (request.order_type, request.time_in_force) {
            (OrderType::Limit, TimeInForce::Gtc) => {
                let request = to_kuru_limit_order(&request, &self.market, self.options)
                    .map_err(request_error)?;
                self.client.submit_limit(request).map_err(client_error)
            }
            (OrderType::Ioc, TimeInForce::Ioc) => {
                let request = to_kuru_ioc_order(&request, &self.market, self.options)
                    .map_err(request_error)?;
                self.client.submit_ioc(request).map_err(client_error)
            }
            (order_type, time_in_force) => {
                Err(request_error(KuruRequestError::UnsupportedSubmitShape {
                    order_type,
                    time_in_force,
                }))
            }
        }
    }

    fn cancel(&mut self, request: CancelOrderRequest) -> Result<(), ExecutionError> {
        let request = to_kuru_cancel_order(&request, &self.market).map_err(request_error)?;
        self.client.cancel_order(request).map_err(client_error)
    }

    fn modify(&mut self, request: ModifyOrderRequest) -> Result<(), ExecutionError> {
        let request = to_kuru_modify_order(&request, &self.market).map_err(request_error)?;
        self.client.modify_order(request).map_err(client_error)
    }

    fn poll(&mut self) -> Vec<OrderEvent> {
        self.pending_events
            .extend(self.client.poll_events().into_iter().map(OrderEvent::from));
        self.pending_events.drain(..).collect()
    }
}

impl<C: KuruExecutionClient + Send + 'static> VenueExecutionAdapter for KuruExecutionVenue<C> {
    fn venue_id(&self) -> &VenueId {
        &self.venue_id
    }

    fn instruments(&self) -> &[InstrumentId] {
        &self.instruments
    }

    // TODO(Phase 6): track open orders here and issue real cancel requests.
    fn cancel_all(&mut self, _reason: &str) -> Result<(), ExecutionError> {
        Ok(())
    }

    // TODO(Phase 6): query the chain for actual open orders and vault balances.
    fn reconcile(&mut self) -> Result<Reconciliation, ExecutionError> {
        Ok(Reconciliation {
            timestamp: 0,
            venue_id: self.venue_id.clone(),
            open_orders: vec![],
            position: None,
        })
    }

    // TODO(Phase 6): emit Silent / RateLimited / Disconnected based on adapter timers.
    fn poll_health(&mut self) -> Vec<VenueHealthEvent> {
        vec![]
    }
}

impl<C: KuruVaultExecutionClient> ExecutionVenue for KuruVaultExecutionVenue<C> {
    fn submit(&mut self, request: SubmitOrderRequest) -> Result<(), ExecutionError> {
        self.send_many(vec![OrderRequest::Submit(request)])
    }

    fn cancel(&mut self, request: CancelOrderRequest) -> Result<(), ExecutionError> {
        self.send_many(vec![OrderRequest::Cancel(request)])
    }

    fn send_many(&mut self, requests: Vec<OrderRequest>) -> Result<(), ExecutionError> {
        let batch =
            to_kuru_vault_batch(&requests, &self.market, self.options).map_err(request_error)?;
        if batch.submits.is_empty() && batch.cancels.is_empty() {
            return Ok(());
        }

        let outcome = if batch.submits.is_empty() {
            self.client
                .cancel_all(KuruVaultCancelAllRequest {
                    timestamp: batch.timestamp,
                    instrument: self.market.instrument.clone(),
                    market_address: self.market.market_address.clone(),
                    reason: Some("algo-mm cancel_all".to_owned()),
                })
                .map_err(client_error)?
        } else {
            self.client
                .replace_all(KuruVaultReplaceAllRequest {
                    timestamp: batch.timestamp,
                    instrument: self.market.instrument.clone(),
                    market_address: self.market.market_address.clone(),
                    buys: batch.buys,
                    sells: batch.sells,
                    reason: Some("algo-mm replace_all".to_owned()),
                })
                .map_err(client_error)?
        };

        let accepted = assign_vault_created_orders(&batch.submits, outcome.created_orders)
            .map_err(request_error)?;
        self.queue_vault_replacement_events(batch.timestamp, &batch.cancels, accepted);
        Ok(())
    }

    fn poll(&mut self) -> Vec<OrderEvent> {
        self.pending_events
            .extend(self.client.poll_events().into_iter().map(OrderEvent::from));
        self.pending_events.drain(..).collect()
    }
}

impl<C: KuruVaultExecutionClient + Send + 'static> VenueExecutionAdapter
    for KuruVaultExecutionVenue<C>
{
    fn venue_id(&self) -> &VenueId {
        &self.venue_id
    }

    fn instruments(&self) -> &[InstrumentId] {
        &self.instruments
    }

    fn cancel_all(&mut self, reason: &str) -> Result<(), ExecutionError> {
        let outcome = self
            .client
            .cancel_all(KuruVaultCancelAllRequest {
                timestamp: 0,
                instrument: self.market.instrument.clone(),
                market_address: self.market.market_address.clone(),
                reason: Some(reason.to_owned()),
            })
            .map_err(client_error)?;
        assign_vault_created_orders(&[], outcome.created_orders).map_err(request_error)?;
        let cancels = self
            .active_orders
            .keys()
            .cloned()
            .map(|client_order_id| KuruVaultCancelRequest { client_order_id })
            .collect::<Vec<_>>();
        self.queue_vault_replacement_events(0, &cancels, Vec::new());
        Ok(())
    }

    fn reconcile(&mut self) -> Result<Reconciliation, ExecutionError> {
        Ok(Reconciliation {
            timestamp: 0,
            venue_id: self.venue_id.clone(),
            open_orders: vec![],
            position: None,
        })
    }

    fn poll_health(&mut self) -> Vec<VenueHealthEvent> {
        vec![]
    }

    fn supports_replace(&self) -> bool {
        true
    }
}

impl<C> KuruVaultExecutionVenue<C> {
    fn queue_vault_replacement_events(
        &mut self,
        timestamp: Timestamp,
        cancels: &[KuruVaultCancelRequest],
        accepted: Vec<KuruVaultAcceptedOrder>,
    ) {
        let cancel_ids = cancels
            .iter()
            .map(|cancel| cancel.client_order_id.clone())
            .collect::<BTreeSet<_>>();
        let mut seen_cancel_ids = BTreeSet::new();
        let active_orders = std::mem::take(&mut self.active_orders);

        for (client_order_id, _) in active_orders {
            if cancel_ids.contains(&client_order_id) {
                seen_cancel_ids.insert(client_order_id.clone());
                self.pending_events.push_back(OrderEvent::CancelAccepted {
                    timestamp,
                    client_order_id,
                });
            } else {
                self.pending_events.push_back(OrderEvent::Expired {
                    timestamp,
                    client_order_id,
                });
            }
        }

        for cancel in cancels {
            if !seen_cancel_ids.contains(&cancel.client_order_id) {
                self.pending_events.push_back(OrderEvent::CancelAccepted {
                    timestamp,
                    client_order_id: cancel.client_order_id.clone(),
                });
            }
        }

        for accepted in accepted {
            self.active_orders.insert(
                accepted.client_order_id.clone(),
                KuruVaultActiveOrder {
                    venue_order_id: accepted.venue_order_id.clone(),
                    side: accepted.side,
                    price: accepted.price,
                    size: accepted.size,
                },
            );
            self.pending_events.push_back(OrderEvent::Accepted {
                timestamp,
                client_order_id: accepted.client_order_id,
                venue_order_id: accepted.venue_order_id,
            });
        }
    }
}

pub fn to_kuru_limit_order(
    request: &SubmitOrderRequest,
    market: &KuruMarket,
    options: KuruVenueOptions,
) -> Result<KuruLimitOrderRequest, KuruRequestError> {
    ensure_market_instrument(&request.instrument, market)?;
    ensure_positive("price", request.price)?;
    ensure_positive("size", request.quantity)?;

    if request.order_type != OrderType::Limit || request.time_in_force != TimeInForce::Gtc {
        return Err(KuruRequestError::UnsupportedSubmitShape {
            order_type: request.order_type,
            time_in_force: request.time_in_force,
        });
    }

    Ok(KuruLimitOrderRequest {
        timestamp: request.timestamp,
        client_order_id: request.client_order_id.clone(),
        instrument: request.instrument.clone(),
        market_address: market.market_address.clone(),
        side: request.side,
        is_buy: side_to_is_buy(request.side),
        price: request.price,
        size: request.quantity,
        post_only: options.limit_post_only,
    })
}

pub fn to_kuru_ioc_order(
    request: &SubmitOrderRequest,
    market: &KuruMarket,
    options: KuruVenueOptions,
) -> Result<KuruIocOrderRequest, KuruRequestError> {
    ensure_market_instrument(&request.instrument, market)?;
    ensure_positive("limit_price", request.price)?;
    ensure_positive("base_quantity", request.quantity)?;

    if request.order_type != OrderType::Ioc || request.time_in_force != TimeInForce::Ioc {
        return Err(KuruRequestError::UnsupportedSubmitShape {
            order_type: request.order_type,
            time_in_force: request.time_in_force,
        });
    }

    let (size, min_amount_out) = match request.side {
        Side::Buy => (request.price * request.quantity, request.quantity),
        Side::Sell => (request.quantity, request.price * request.quantity),
    };

    Ok(KuruIocOrderRequest {
        timestamp: request.timestamp,
        client_order_id: request.client_order_id.clone(),
        instrument: request.instrument.clone(),
        market_address: market.market_address.clone(),
        side: request.side,
        is_buy: side_to_is_buy(request.side),
        limit_price: request.price,
        base_quantity: request.quantity,
        size,
        min_amount_out,
        fill_or_kill: options.ioc_fill_or_kill,
        is_margin: options.ioc_use_margin,
    })
}

pub fn to_kuru_cancel_order(
    request: &CancelOrderRequest,
    market: &KuruMarket,
) -> Result<KuruCancelOrderRequest, KuruRequestError> {
    ensure_market_instrument(&request.instrument, market)?;
    let venue_order_id =
        request
            .venue_order_id
            .clone()
            .ok_or_else(|| KuruRequestError::MissingVenueOrderId {
                client_order_id: request.client_order_id.clone(),
            })?;

    Ok(KuruCancelOrderRequest {
        timestamp: request.timestamp,
        client_order_id: request.client_order_id.clone(),
        venue_order_id,
        instrument: request.instrument.clone(),
        market_address: market.market_address.clone(),
        side: request.side,
        is_buy: side_to_is_buy(request.side),
    })
}

pub fn to_kuru_modify_order(
    request: &ModifyOrderRequest,
    market: &KuruMarket,
) -> Result<KuruModifyOrderRequest, KuruRequestError> {
    ensure_market_instrument(&request.instrument, market)?;
    ensure_positive("price", request.price)?;
    ensure_positive("size", request.quantity)?;
    let venue_order_id =
        request
            .venue_order_id
            .clone()
            .ok_or_else(|| KuruRequestError::MissingVenueOrderId {
                client_order_id: request.client_order_id.clone(),
            })?;

    Ok(KuruModifyOrderRequest {
        timestamp: request.timestamp,
        client_order_id: request.client_order_id.clone(),
        venue_order_id,
        instrument: request.instrument.clone(),
        market_address: market.market_address.clone(),
        side: request.side,
        is_buy: side_to_is_buy(request.side),
        price: request.price,
        size: request.quantity,
    })
}

pub fn validate_kuru_quote_ladder(
    request: &KuruQuoteLadderRequest,
    market: &KuruMarket,
) -> Result<(), KuruRequestError> {
    ensure_market_instrument(&request.instrument, market)?;
    for level in &request.bids {
        ensure_positive("bid_price", level.price)?;
        ensure_positive("bid_size", level.size)?;
    }
    for level in &request.asks {
        ensure_positive("ask_price", level.price)?;
        ensure_positive("ask_size", level.size)?;
    }
    Ok(())
}

#[derive(Clone, Debug, PartialEq)]
struct KuruVaultBatch {
    timestamp: Timestamp,
    buys: Vec<KuruVaultQuoteLevel>,
    sells: Vec<KuruVaultQuoteLevel>,
    submits: Vec<KuruVaultSubmitRequest>,
    cancels: Vec<KuruVaultCancelRequest>,
}

#[derive(Clone, Debug, PartialEq)]
struct KuruVaultSubmitRequest {
    client_order_id: ClientOrderId,
    side: Side,
    price: f64,
    size: f64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct KuruVaultCancelRequest {
    client_order_id: ClientOrderId,
}

#[derive(Clone, Debug, PartialEq)]
struct KuruVaultAcceptedOrder {
    client_order_id: ClientOrderId,
    venue_order_id: VenueOrderId,
    side: Side,
    price: f64,
    size: f64,
}

fn to_kuru_vault_batch(
    requests: &[OrderRequest],
    market: &KuruMarket,
    options: KuruVenueOptions,
) -> Result<KuruVaultBatch, KuruRequestError> {
    if !options.limit_post_only {
        return Err(KuruRequestError::UnsupportedVaultRequest {
            reason: "vault execution requires limit_post_only=true".to_owned(),
        });
    }

    let timestamp = requests
        .iter()
        .map(|request| match request {
            OrderRequest::Submit(request) => request.timestamp,
            OrderRequest::Cancel(request) => request.timestamp,
        })
        .max()
        .unwrap_or(0);
    let mut buys = Vec::new();
    let mut sells = Vec::new();
    let mut submits = Vec::new();
    let mut cancels = Vec::new();

    for request in requests {
        match request {
            OrderRequest::Submit(request) => {
                let level = to_kuru_vault_quote_level(request, market, options)?;
                submits.push(KuruVaultSubmitRequest {
                    client_order_id: request.client_order_id.clone(),
                    side: request.side,
                    price: request.price,
                    size: request.quantity,
                });
                match request.side {
                    Side::Buy => buys.push(level),
                    Side::Sell => sells.push(level),
                }
            }
            OrderRequest::Cancel(request) => {
                ensure_market_instrument(&request.instrument, market)?;
                cancels.push(KuruVaultCancelRequest {
                    client_order_id: request.client_order_id.clone(),
                });
            }
        }
    }

    Ok(KuruVaultBatch {
        timestamp,
        buys,
        sells,
        submits,
        cancels,
    })
}

fn to_kuru_vault_quote_level(
    request: &SubmitOrderRequest,
    market: &KuruMarket,
    options: KuruVenueOptions,
) -> Result<KuruVaultQuoteLevel, KuruRequestError> {
    ensure_market_instrument(&request.instrument, market)?;
    ensure_positive("price", request.price)?;
    ensure_positive("size", request.quantity)?;

    if request.order_type != OrderType::Limit || request.time_in_force != TimeInForce::Gtc {
        return Err(KuruRequestError::UnsupportedVaultRequest {
            reason: format!(
                "vault execution only supports post-only GTC limit orders, got order_type={:?}, time_in_force={:?}",
                request.order_type, request.time_in_force
            ),
        });
    }

    Ok(KuruVaultQuoteLevel {
        client_order_id: request.client_order_id.clone(),
        instrument: request.instrument.clone(),
        market_address: market.market_address.clone(),
        side: request.side,
        is_buy: side_to_is_buy(request.side),
        price: request.price,
        size: request.quantity,
        post_only: options.limit_post_only,
    })
}

fn assign_vault_created_orders(
    submits: &[KuruVaultSubmitRequest],
    created_orders: Vec<KuruVaultCreatedOrder>,
) -> Result<Vec<KuruVaultAcceptedOrder>, KuruRequestError> {
    if submits.is_empty() {
        if created_orders.is_empty() {
            return Ok(Vec::new());
        }
        return Err(KuruRequestError::UnsupportedVaultRequest {
            reason: format!(
                "vault command created {} orders for an empty replacement",
                created_orders.len()
            ),
        });
    }

    let mut buy_order_ids = VecDeque::new();
    let mut sell_order_ids = VecDeque::new();
    for created in created_orders {
        match created.side {
            Side::Buy => buy_order_ids.push_back(created.venue_order_id),
            Side::Sell => sell_order_ids.push_back(created.venue_order_id),
        }
    }

    let mut accepted = Vec::with_capacity(submits.len());
    for submit in submits {
        let venue_order_id = match submit.side {
            Side::Buy => buy_order_ids.pop_front(),
            Side::Sell => sell_order_ids.pop_front(),
        }
        .ok_or_else(|| KuruRequestError::UnsupportedVaultRequest {
            reason: format!("vault receipt missing created {:?} order", submit.side),
        })?;
        accepted.push(KuruVaultAcceptedOrder {
            client_order_id: submit.client_order_id.clone(),
            venue_order_id,
            side: submit.side,
            price: submit.price,
            size: submit.size,
        });
    }

    if !buy_order_ids.is_empty() || !sell_order_ids.is_empty() {
        return Err(KuruRequestError::UnsupportedVaultRequest {
            reason: "vault receipt created more orders than the replacement request".to_owned(),
        });
    }

    Ok(accepted)
}

pub fn side_to_is_buy(side: Side) -> bool {
    side == Side::Buy
}

pub fn is_buy_to_side(is_buy: bool) -> Side {
    if is_buy { Side::Buy } else { Side::Sell }
}

fn opposite_side(side: Side) -> Side {
    match side {
        Side::Buy => Side::Sell,
        Side::Sell => Side::Buy,
    }
}

fn millis_to_timestamp(timestamp_ms: u64) -> Timestamp {
    timestamp_ms.saturating_mul(1_000_000)
}

fn ensure_depth_update_event_type(event_type: &str) -> Result<(), KuruMarketDataError> {
    if event_type == "depthUpdate" {
        Ok(())
    } else {
        Err(KuruMarketDataError::InvalidEventType {
            expected: "depthUpdate",
            actual: event_type.to_owned(),
        })
    }
}

fn ensure_trade_event_type(event_type: &str) -> Result<(), KuruMarketDataError> {
    if event_type == "trade" {
        Ok(())
    } else {
        Err(KuruMarketDataError::InvalidEventType {
            expected: "trade",
            actual: event_type.to_owned(),
        })
    }
}

fn ensure_symbol(symbol: &str, market: &KuruMarket) -> Result<(), KuruMarketDataError> {
    if symbol.eq_ignore_ascii_case(&market.symbol) {
        Ok(())
    } else {
        Err(KuruMarketDataError::UnsupportedSymbol {
            expected: market.symbol.clone(),
            actual: symbol.to_owned(),
        })
    }
}

fn websocket_symbol(symbol: &str) -> String {
    symbol.to_ascii_lowercase()
}

fn validate_depth_limit(limit: u16) -> Result<(), KuruMarketDataClientError> {
    if (1..=5000).contains(&limit) {
        Ok(())
    } else {
        Err(KuruMarketDataClientError::InvalidRequest(format!(
            "depth limit must be between 1 and 5000, got {limit}"
        )))
    }
}

fn parse_levels(
    side: Side,
    levels: &[(String, String)],
) -> Result<Vec<FeedBookLevel>, KuruMarketDataError> {
    parse_price_quantities(side, levels).map(|levels| {
        levels
            .into_iter()
            .map(|(price, quantity)| FeedBookLevel::aggregate(price, quantity))
            .collect()
    })
}

fn parse_price_quantities(
    side: Side,
    levels: &[(String, String)],
) -> Result<Vec<(f64, f64)>, KuruMarketDataError> {
    levels
        .iter()
        .map(|(price, quantity)| {
            Ok((
                parse_finite_positive("price", price, Some(side))?,
                parse_finite_nonnegative("quantity", quantity, Some(side))?,
            ))
        })
        .collect()
}

fn parse_finite_positive(
    field: &'static str,
    value: &str,
    side: Option<Side>,
) -> Result<f64, KuruMarketDataError> {
    let parsed = parse_finite(field, value, side)?;
    if parsed > 0.0 {
        Ok(parsed)
    } else {
        Err(KuruMarketDataError::InvalidLevel {
            side,
            field,
            value: value.to_owned(),
        })
    }
}

fn parse_finite_nonnegative(
    field: &'static str,
    value: &str,
    side: Option<Side>,
) -> Result<f64, KuruMarketDataError> {
    let parsed = parse_finite(field, value, side)?;
    if parsed >= 0.0 {
        Ok(parsed)
    } else {
        Err(KuruMarketDataError::InvalidLevel {
            side,
            field,
            value: value.to_owned(),
        })
    }
}

fn parse_finite(
    field: &'static str,
    value: &str,
    side: Option<Side>,
) -> Result<f64, KuruMarketDataError> {
    value
        .parse::<f64>()
        .ok()
        .filter(|value| value.is_finite())
        .ok_or_else(|| KuruMarketDataError::InvalidLevel {
            side,
            field,
            value: value.to_owned(),
        })
}

fn ensure_market_instrument(
    instrument: &InstrumentId,
    market: &KuruMarket,
) -> Result<(), KuruRequestError> {
    if instrument == &market.instrument {
        Ok(())
    } else {
        Err(KuruRequestError::UnsupportedInstrument {
            expected: market.instrument.clone(),
            actual: instrument.clone(),
        })
    }
}

fn ensure_positive(field: &'static str, value: f64) -> Result<(), KuruRequestError> {
    if value.is_finite() && value > 0.0 {
        Ok(())
    } else {
        Err(KuruRequestError::InvalidQuantity { field, value })
    }
}

fn request_error(error: KuruRequestError) -> ExecutionError {
    ExecutionError::new(error.to_string())
}

fn client_error(error: KuruClientError) -> ExecutionError {
    ExecutionError::new(format!("Kuru client error: {error}"))
}

// Inline per CLAUDE.md test-placement rule: tests need `FakeKuruClient`, which
// implements the `KuruExecutionClient` trait and exists only as a test mock —
// it should not join this crate's public API.
#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Clone, Debug, PartialEq)]
    enum KuruCall {
        SubmitLimit(KuruLimitOrderRequest),
        SubmitIoc(KuruIocOrderRequest),
        Modify(KuruModifyOrderRequest),
        Cancel(KuruCancelOrderRequest),
        SubmitQuoteLadder(KuruQuoteLadderRequest),
    }

    #[derive(Default)]
    struct FakeKuruClient {
        calls: Vec<KuruCall>,
        events: VecDeque<KuruOrderEvent>,
        next_error: Option<KuruClientError>,
    }

    impl FakeKuruClient {
        fn push_event(&mut self, event: KuruOrderEvent) {
            self.events.push_back(event);
        }
    }

    impl KuruExecutionClient for FakeKuruClient {
        fn submit_limit(&mut self, request: KuruLimitOrderRequest) -> Result<(), KuruClientError> {
            self.calls.push(KuruCall::SubmitLimit(request));
            self.next_error.take().map_or(Ok(()), Err)
        }

        fn submit_ioc(&mut self, request: KuruIocOrderRequest) -> Result<(), KuruClientError> {
            self.calls.push(KuruCall::SubmitIoc(request));
            self.next_error.take().map_or(Ok(()), Err)
        }

        fn modify_order(&mut self, request: KuruModifyOrderRequest) -> Result<(), KuruClientError> {
            self.calls.push(KuruCall::Modify(request));
            self.next_error.take().map_or(Ok(()), Err)
        }

        fn cancel_order(&mut self, request: KuruCancelOrderRequest) -> Result<(), KuruClientError> {
            self.calls.push(KuruCall::Cancel(request));
            self.next_error.take().map_or(Ok(()), Err)
        }

        fn submit_quote_ladder(
            &mut self,
            request: KuruQuoteLadderRequest,
        ) -> Result<(), KuruClientError> {
            self.calls.push(KuruCall::SubmitQuoteLadder(request));
            self.next_error.take().map_or(Ok(()), Err)
        }

        fn poll_events(&mut self) -> Vec<KuruOrderEvent> {
            self.events.drain(..).collect()
        }
    }

    #[derive(Clone, Debug, PartialEq)]
    enum KuruVaultCall {
        ReplaceAll(KuruVaultReplaceAllRequest),
        CancelAll(KuruVaultCancelAllRequest),
    }

    #[derive(Default)]
    struct FakeKuruVaultClient {
        calls: Vec<KuruVaultCall>,
        outcomes: VecDeque<KuruVaultCommandOutcome>,
        events: VecDeque<KuruOrderEvent>,
    }

    impl FakeKuruVaultClient {
        fn push_outcome(&mut self, outcome: KuruVaultCommandOutcome) {
            self.outcomes.push_back(outcome);
        }

        fn next_outcome(&mut self) -> Result<KuruVaultCommandOutcome, KuruClientError> {
            self.outcomes
                .pop_front()
                .ok_or_else(|| KuruClientError::new("missing fake vault outcome"))
        }
    }

    impl KuruVaultExecutionClient for FakeKuruVaultClient {
        fn replace_all(
            &mut self,
            request: KuruVaultReplaceAllRequest,
        ) -> Result<KuruVaultCommandOutcome, KuruClientError> {
            self.calls.push(KuruVaultCall::ReplaceAll(request));
            self.next_outcome()
        }

        fn cancel_all(
            &mut self,
            request: KuruVaultCancelAllRequest,
        ) -> Result<KuruVaultCommandOutcome, KuruClientError> {
            self.calls.push(KuruVaultCall::CancelAll(request));
            self.next_outcome()
        }

        fn poll_events(&mut self) -> Vec<KuruOrderEvent> {
            self.events.drain(..).collect()
        }
    }

    #[test]
    fn limit_submit_maps_to_post_only_kuru_request() {
        let market = market();
        let mut venue = KuruExecutionVenue::new(FakeKuruClient::default(), market);

        venue.submit(limit_submit(Side::Buy)).unwrap();

        assert_eq!(
            venue.client().calls,
            vec![KuruCall::SubmitLimit(KuruLimitOrderRequest {
                timestamp: 100,
                client_order_id: ClientOrderId::from("Strategy:s|Quoter:q|buy|1"),
                instrument: InstrumentId::from("KURU.MONUSDC"),
                market_address: "0xmarket".to_owned(),
                side: Side::Buy,
                is_buy: true,
                price: 99.5,
                size: 10.0,
                post_only: true,
            })]
        );
    }

    #[test]
    fn ioc_buy_converts_base_quantity_to_quote_size_and_min_base_out() {
        let market = market();
        let request = SubmitOrderRequest {
            timestamp: 100,
            client_order_id: ClientOrderId::from("Strategy:s|Aggressor:a|buy|1"),
            actor_id: algo_mm_core::ActorId::from("Aggressor:a"),
            instrument: InstrumentId::from("KURU.MONUSDC"),
            side: Side::Buy,
            order_type: OrderType::Ioc,
            time_in_force: TimeInForce::Ioc,
            price: 100.0,
            quantity: 2.5,
        };

        let kuru = to_kuru_ioc_order(&request, &market, KuruVenueOptions::default()).unwrap();

        assert_eq!(kuru.size, 250.0);
        assert_eq!(kuru.min_amount_out, 2.5);
        assert_eq!(kuru.base_quantity, 2.5);
        assert!(kuru.is_buy);
        assert!(!kuru.fill_or_kill);
    }

    #[test]
    fn ioc_sell_converts_base_quantity_to_min_quote_out() {
        let market = market();
        let request = SubmitOrderRequest {
            timestamp: 100,
            client_order_id: ClientOrderId::from("Strategy:s|Aggressor:a|sell|1"),
            actor_id: algo_mm_core::ActorId::from("Aggressor:a"),
            instrument: InstrumentId::from("KURU.MONUSDC"),
            side: Side::Sell,
            order_type: OrderType::Ioc,
            time_in_force: TimeInForce::Ioc,
            price: 100.0,
            quantity: 2.5,
        };

        let kuru = to_kuru_ioc_order(&request, &market, KuruVenueOptions::default()).unwrap();

        assert_eq!(kuru.size, 2.5);
        assert_eq!(kuru.min_amount_out, 250.0);
        assert_eq!(kuru.base_quantity, 2.5);
        assert!(!kuru.is_buy);
    }

    #[test]
    fn cancel_submit_requires_venue_order_id() {
        let market = market();
        let request = CancelOrderRequest {
            timestamp: 200,
            client_order_id: ClientOrderId::from("Strategy:s|Quoter:q|buy|1"),
            venue_order_id: None,
            actor_id: algo_mm_core::ActorId::from("Quoter:q"),
            instrument: InstrumentId::from("KURU.MONUSDC"),
            side: Side::Buy,
        };

        assert_eq!(
            to_kuru_cancel_order(&request, &market).unwrap_err(),
            KuruRequestError::MissingVenueOrderId {
                client_order_id: ClientOrderId::from("Strategy:s|Quoter:q|buy|1")
            }
        );
    }

    #[test]
    fn cancel_submit_maps_venue_order_id_to_kuru_cancel() {
        let market = market();
        let mut venue = KuruExecutionVenue::new(FakeKuruClient::default(), market);

        venue
            .cancel(CancelOrderRequest {
                timestamp: 200,
                client_order_id: ClientOrderId::from("Strategy:s|Quoter:q|sell|1"),
                venue_order_id: Some(VenueOrderId::from("11560335")),
                actor_id: algo_mm_core::ActorId::from("Quoter:q"),
                instrument: InstrumentId::from("KURU.MONUSDC"),
                side: Side::Sell,
            })
            .unwrap();

        assert_eq!(
            venue.client().calls,
            vec![KuruCall::Cancel(KuruCancelOrderRequest {
                timestamp: 200,
                client_order_id: ClientOrderId::from("Strategy:s|Quoter:q|sell|1"),
                venue_order_id: VenueOrderId::from("11560335"),
                instrument: InstrumentId::from("KURU.MONUSDC"),
                market_address: "0xmarket".to_owned(),
                side: Side::Sell,
                is_buy: false,
            })]
        );
    }

    #[test]
    fn modify_submit_maps_venue_order_id_to_kuru_modify() {
        let market = market();
        let mut venue = KuruExecutionVenue::new(FakeKuruClient::default(), market);

        venue
            .modify(ModifyOrderRequest {
                timestamp: 250,
                client_order_id: ClientOrderId::from("Strategy:s|Quoter:q|sell|1"),
                venue_order_id: Some(VenueOrderId::from("11560335")),
                actor_id: algo_mm_core::ActorId::from("Quoter:q"),
                instrument: InstrumentId::from("KURU.MONUSDC"),
                side: Side::Sell,
                price: 101.25,
                quantity: 7.0,
            })
            .unwrap();

        assert_eq!(
            venue.client().calls,
            vec![KuruCall::Modify(KuruModifyOrderRequest {
                timestamp: 250,
                client_order_id: ClientOrderId::from("Strategy:s|Quoter:q|sell|1"),
                venue_order_id: VenueOrderId::from("11560335"),
                instrument: InstrumentId::from("KURU.MONUSDC"),
                market_address: "0xmarket".to_owned(),
                side: Side::Sell,
                is_buy: false,
                price: 101.25,
                size: 7.0,
            })]
        );
    }

    #[test]
    fn poll_normalizes_kuru_order_events() {
        let market = market();
        let mut venue = KuruExecutionVenue::new(FakeKuruClient::default(), market);
        venue.client_mut().push_event(KuruOrderEvent::Accepted {
            timestamp: 101,
            client_order_id: ClientOrderId::from("Strategy:s|Quoter:q|buy|1"),
            venue_order_id: VenueOrderId::from("11560335"),
        });
        venue.client_mut().push_event(KuruOrderEvent::Filled {
            timestamp: 102,
            client_order_id: ClientOrderId::from("Strategy:s|Quoter:q|buy|1"),
            fill_id: "tx-1:0".to_owned(),
            side: Side::Buy,
            price: 99.0,
            quantity: 3.0,
            fee_quote: 0.01,
        });

        assert_eq!(
            venue.poll(),
            vec![
                OrderEvent::Accepted {
                    timestamp: 101,
                    client_order_id: ClientOrderId::from("Strategy:s|Quoter:q|buy|1"),
                    venue_order_id: VenueOrderId::from("11560335"),
                },
                OrderEvent::Filled {
                    timestamp: 102,
                    client_order_id: ClientOrderId::from("Strategy:s|Quoter:q|buy|1"),
                    fill_id: "tx-1:0".to_owned(),
                    side: Side::Buy,
                    price: 99.0,
                    quantity: 3.0,
                    fee_quote: 0.01,
                }
            ]
        );
        assert!(venue.poll().is_empty());
    }

    #[test]
    fn unsupported_instrument_is_rejected_before_client_call() {
        let market = market();
        let mut venue = KuruExecutionVenue::new(FakeKuruClient::default(), market);
        let mut request = limit_submit(Side::Buy);
        request.instrument = InstrumentId::from("KURU.OTHER");

        let error = venue.submit(request).unwrap_err();

        assert!(error.message().contains("does not match Kuru market"));
        assert!(venue.client().calls.is_empty());
    }

    #[test]
    fn vault_send_many_replaces_bid_and_ask_quotes_atomically() {
        let mut client = FakeKuruVaultClient::default();
        client.push_outcome(vault_outcome([(Side::Buy, "101"), (Side::Sell, "102")]));
        let mut venue = KuruVaultExecutionVenue::new(client, market());

        venue
            .send_many(vec![
                OrderRequest::Submit(limit_submit(Side::Buy)),
                OrderRequest::Submit(limit_submit(Side::Sell)),
            ])
            .unwrap();

        assert_eq!(venue.active_order_count(), 2);
        assert_eq!(
            venue.client().calls,
            vec![KuruVaultCall::ReplaceAll(KuruVaultReplaceAllRequest {
                timestamp: 100,
                instrument: InstrumentId::from("KURU.MONUSDC"),
                market_address: "0xmarket".to_owned(),
                buys: vec![KuruVaultQuoteLevel {
                    client_order_id: ClientOrderId::from("Strategy:s|Quoter:q|buy|1"),
                    instrument: InstrumentId::from("KURU.MONUSDC"),
                    market_address: "0xmarket".to_owned(),
                    side: Side::Buy,
                    is_buy: true,
                    price: 99.5,
                    size: 10.0,
                    post_only: true,
                }],
                sells: vec![KuruVaultQuoteLevel {
                    client_order_id: ClientOrderId::from("Strategy:s|Quoter:q|sell|1"),
                    instrument: InstrumentId::from("KURU.MONUSDC"),
                    market_address: "0xmarket".to_owned(),
                    side: Side::Sell,
                    is_buy: false,
                    price: 99.5,
                    size: 10.0,
                    post_only: true,
                }],
                reason: Some("algo-mm replace_all".to_owned()),
            })]
        );
        assert_eq!(
            venue.poll(),
            vec![
                OrderEvent::Accepted {
                    timestamp: 100,
                    client_order_id: ClientOrderId::from("Strategy:s|Quoter:q|buy|1"),
                    venue_order_id: VenueOrderId::from("101"),
                },
                OrderEvent::Accepted {
                    timestamp: 100,
                    client_order_id: ClientOrderId::from("Strategy:s|Quoter:q|sell|1"),
                    venue_order_id: VenueOrderId::from("102"),
                },
            ]
        );
    }

    #[test]
    fn vault_replacement_expires_previous_quotes_and_accepts_new_quotes() {
        let mut client = FakeKuruVaultClient::default();
        client.push_outcome(vault_outcome([(Side::Buy, "101"), (Side::Sell, "102")]));
        client.push_outcome(vault_outcome([(Side::Buy, "201")]));
        let mut venue = KuruVaultExecutionVenue::new(client, market());
        venue
            .send_many(vec![
                OrderRequest::Submit(limit_submit(Side::Buy)),
                OrderRequest::Submit(limit_submit(Side::Sell)),
            ])
            .unwrap();
        let _ = venue.poll();

        let mut new_bid = limit_submit(Side::Buy);
        new_bid.timestamp = 200;
        new_bid.client_order_id = ClientOrderId::from("Strategy:s|Quoter:q|buy|2");
        new_bid.price = 99.6;
        venue
            .send_many(vec![OrderRequest::Submit(new_bid)])
            .unwrap();

        assert_eq!(venue.active_order_count(), 1);
        assert_eq!(
            venue.poll(),
            vec![
                OrderEvent::Expired {
                    timestamp: 200,
                    client_order_id: ClientOrderId::from("Strategy:s|Quoter:q|buy|1"),
                },
                OrderEvent::Expired {
                    timestamp: 200,
                    client_order_id: ClientOrderId::from("Strategy:s|Quoter:q|sell|1"),
                },
                OrderEvent::Accepted {
                    timestamp: 200,
                    client_order_id: ClientOrderId::from("Strategy:s|Quoter:q|buy|2"),
                    venue_order_id: VenueOrderId::from("201"),
                },
            ]
        );
    }

    #[test]
    fn vault_cancel_uses_cancel_all_and_clears_local_quote_set() {
        let mut client = FakeKuruVaultClient::default();
        client.push_outcome(vault_outcome([(Side::Buy, "101"), (Side::Sell, "102")]));
        client.push_outcome(KuruVaultCommandOutcome::default());
        let mut venue = KuruVaultExecutionVenue::new(client, market());
        venue
            .send_many(vec![
                OrderRequest::Submit(limit_submit(Side::Buy)),
                OrderRequest::Submit(limit_submit(Side::Sell)),
            ])
            .unwrap();
        let _ = venue.poll();

        venue
            .send_many(vec![OrderRequest::Cancel(CancelOrderRequest {
                timestamp: 300,
                client_order_id: ClientOrderId::from("Strategy:s|Quoter:q|buy|1"),
                venue_order_id: Some(VenueOrderId::from("101")),
                actor_id: algo_mm_core::ActorId::from("Quoter:q"),
                instrument: InstrumentId::from("KURU.MONUSDC"),
                side: Side::Buy,
            })])
            .unwrap();

        assert_eq!(venue.active_order_count(), 0);
        assert_eq!(
            venue.client().calls[1],
            KuruVaultCall::CancelAll(KuruVaultCancelAllRequest {
                timestamp: 300,
                instrument: InstrumentId::from("KURU.MONUSDC"),
                market_address: "0xmarket".to_owned(),
                reason: Some("algo-mm cancel_all".to_owned()),
            })
        );
        assert_eq!(
            venue.poll(),
            vec![
                OrderEvent::CancelAccepted {
                    timestamp: 300,
                    client_order_id: ClientOrderId::from("Strategy:s|Quoter:q|buy|1"),
                },
                OrderEvent::Expired {
                    timestamp: 300,
                    client_order_id: ClientOrderId::from("Strategy:s|Quoter:q|sell|1"),
                },
            ]
        );
    }

    #[test]
    fn vault_rejects_ioc_orders_before_client_call() {
        let mut venue = KuruVaultExecutionVenue::new(FakeKuruVaultClient::default(), market());
        let mut request = limit_submit(Side::Buy);
        request.order_type = OrderType::Ioc;
        request.time_in_force = TimeInForce::Ioc;

        let error = venue.submit(request).unwrap_err();

        assert!(
            error
                .message()
                .contains("vault execution only supports post-only GTC limit orders")
        );
        assert!(venue.client().calls.is_empty());
    }

    #[test]
    fn depth_snapshot_builds_sorted_feed() {
        let snapshot: KuruDepthSnapshot = serde_json::from_str(
            r#"{
                "lastUpdateId": 54467392,
                "E": 1711000000000,
                "T": 1711000000,
                "bids": [["100.50", "10.5"], ["100.49", "5.0"]],
                "asks": [["100.51", "8.2"], ["100.52", "12.0"]]
            }"#,
        )
        .unwrap();

        let feed = snapshot.to_feed(&market()).unwrap();

        assert_eq!(snapshot.timestamp(), 1_711_000_000_000_000_000);
        assert_eq!(feed.best_bid().unwrap().price, 100.50);
        assert_eq!(feed.best_bid().unwrap().quantity, 10.5);
        assert_eq!(feed.best_ask().unwrap().price, 100.51);
        assert_eq!(feed.best_ask().unwrap().quantity, 8.2);
    }

    #[test]
    fn depth_update_applies_to_feed_and_reports_qty_before_after() {
        let update: KuruDepthUpdate = serde_json::from_str(
            r#"{
                "e": "depthUpdate",
                "E": 1711000000000,
                "T": 1711000000,
                "s": "MON_USDC",
                "U": 1234567,
                "u": 1234567,
                "b": [["100.50", "10.5"], ["100.49", "5.0"]],
                "a": [["100.51", "0"], ["100.52", "12.0"]]
            }"#,
        )
        .unwrap();
        let mut feed = Feed::from_levels(
            "KURU.MONUSDC",
            vec![FeedBookLevel::aggregate(100.50, 1.0)],
            vec![FeedBookLevel::aggregate(100.51, 8.2)],
        );

        let updates = update.apply_to_feed(&market(), &mut feed).unwrap();

        assert_eq!(
            updates,
            vec![
                BookUpdate::new(1_711_000_000_000_000_000, Side::Buy, 100.50, 1.0, 10.5),
                BookUpdate::new(1_711_000_000_000_000_000, Side::Buy, 100.49, 0.0, 5.0),
                BookUpdate::new(1_711_000_000_000_000_000, Side::Sell, 100.51, 8.2, 0.0),
                BookUpdate::new(1_711_000_000_000_000_000, Side::Sell, 100.52, 0.0, 12.0),
            ]
        );
        assert_eq!(feed.buy_book().quantity_at(100.50), 10.5);
        assert_eq!(feed.sell_book().quantity_at(100.51), 0.0);
        assert_eq!(feed.best_ask().unwrap().price, 100.52);
    }

    #[test]
    fn depth_update_rejects_wrong_symbol() {
        let update = KuruDepthUpdate {
            event_type: "depthUpdate".to_owned(),
            event_time_ms: 1711000000000,
            block_time_s: 1711000000,
            symbol: "ETHUSDC".to_owned(),
            first_update_id: 1,
            final_update_id: 1,
            bids: Vec::new(),
            asks: Vec::new(),
        };
        let mut feed = Feed::new("KURU.MONUSDC");

        assert_eq!(
            update.apply_to_feed(&market(), &mut feed).unwrap_err(),
            KuruMarketDataError::UnsupportedSymbol {
                expected: "MON_USDC".to_owned(),
                actual: "ETHUSDC".to_owned(),
            }
        );
    }

    #[test]
    fn orderbook_trade_normalizes_with_explicit_side_semantics() {
        let trade = KuruOrderBookTradeEvent {
            timestamp_ms: 1711000000000,
            order_id: VenueOrderId::from("11560335"),
            market_address: "0xmarket".to_owned(),
            maker: "0xmaker".to_owned(),
            taker: "0xtaker".to_owned(),
            origin: "0xorigin".to_owned(),
            is_buy: true,
            price: "100.25".to_owned(),
            updated_size: "2.0".to_owned(),
            filled_size: "3.5".to_owned(),
        };

        assert_eq!(
            trade
                .to_trade_update(KuruTradeSideMode::MakerOrder)
                .unwrap(),
            TradeUpdate::new(1_711_000_000_000_000_000, Side::Buy, 100.25, 3.5)
        );
        assert_eq!(
            trade.to_trade_update(KuruTradeSideMode::Taker).unwrap(),
            TradeUpdate::new(1_711_000_000_000_000_000, Side::Sell, 100.25, 3.5)
        );
    }

    #[test]
    fn depth_snapshot_request_builds_rest_query_params() {
        let request = KuruDepthSnapshotRequest::new("MON_USDC")
            .with_limit(500)
            .unwrap()
            .with_state(KuruBookState::Finalized);

        assert_eq!(
            request.query_params(),
            [
                ("symbol", "MON_USDC".to_owned()),
                ("limit", "500".to_owned()),
                ("state", "finalized".to_owned()),
            ]
        );
        assert_eq!(
            KuruDepthSnapshotRequest::new("MON_USDC")
                .with_limit(0)
                .unwrap_err()
                .to_string(),
            "invalid Kuru market-data request: depth limit must be between 1 and 5000, got 0"
        );
    }

    #[test]
    fn http_market_data_client_builds_depth_endpoint() {
        let client = KuruHttpMarketDataClient::with_base_url("https://exchange.kuru.io/");

        assert_eq!(client.endpoint(), "https://exchange.kuru.io/api/v3/depth");
    }

    #[test]
    fn websocket_subscription_messages_match_kuru_stream_names() {
        let subscriptions = [
            KuruWebSocketSubscription::depth("MON_USDC"),
            KuruWebSocketSubscription::depth_for_state("MON_USDC", KuruBookState::Voted),
            KuruWebSocketSubscription::trade("ETHUSDC"),
        ];

        let message = KuruWebSocketControlMessage::subscribe(&subscriptions, 42)
            .to_json()
            .unwrap();

        assert_eq!(
            message,
            r#"{"method":"SUBSCRIBE","params":["mon_usdc@depth","mon_usdc@depth@voted","ethusdc@trade"],"id":42}"#
        );
    }

    #[test]
    fn websocket_decoder_ignores_subscription_ack_and_decodes_depth_updates() {
        assert_eq!(
            decode_kuru_market_data_message(r#"{"result":null,"id":1}"#).unwrap(),
            None
        );

        let decoded = decode_kuru_market_data_message(
            r#"{
                "e": "depthUpdate",
                "E": 1711000000000,
                "T": 1711000000,
                "s": "MON_USDC",
                "U": 1234567,
                "u": 1234567,
                "b": [["100.50", "10.5"]],
                "a": [["100.51", "8.2"]]
            }"#,
        )
        .unwrap();

        assert!(matches!(decoded, Some(KuruMarketDataEvent::Depth(_))));
    }

    #[test]
    fn websocket_decoder_decodes_wrapped_trade_updates() {
        let decoded = decode_kuru_market_data_message(
            r#"{
                "stream": "mon_usdc@trade",
                "data": {
                    "e": "trade",
                    "E": 1711000000000,
                    "T": 1711000000,
                    "s": "MON_USDC",
                    "t": "123456",
                    "p": "100.50",
                    "q": "10.5",
                    "b": 54467392,
                    "m": false,
                    "M": true
                }
            }"#,
        )
        .unwrap();

        let Some(KuruMarketDataEvent::Trade(trade)) = decoded else {
            panic!("expected trade update");
        };
        assert_eq!(
            trade
                .to_trade_update_for_market(&market(), KuruTradeSideMode::Taker)
                .unwrap(),
            TradeUpdate::new(1_711_000_000_000_000_000, Side::Buy, 100.50, 10.5)
        );
        assert_eq!(
            trade
                .to_trade_update_for_market(&market(), KuruTradeSideMode::MakerOrder)
                .unwrap(),
            TradeUpdate::new(1_711_000_000_000_000_000, Side::Sell, 100.50, 10.5)
        );
    }

    fn quote_ladder() -> KuruQuoteLadderRequest {
        KuruQuoteLadderRequest {
            timestamp: 100,
            client_order_id: ClientOrderId::from("Strategy:s|Quoter:q|ladder|1"),
            instrument: InstrumentId::from("KURU.MONUSDC"),
            market_address: "0xmarket".to_owned(),
            bids: vec![
                KuruQuoteLevel {
                    price: 99.5,
                    size: 10.0,
                },
                KuruQuoteLevel {
                    price: 99.0,
                    size: 20.0,
                },
            ],
            asks: vec![
                KuruQuoteLevel {
                    price: 100.5,
                    size: 10.0,
                },
                KuruQuoteLevel {
                    price: 101.0,
                    size: 20.0,
                },
            ],
            replace_existing: true,
            post_only: true,
        }
    }

    #[test]
    fn quote_ladder_submit_passes_through_to_client() {
        let mut venue = KuruExecutionVenue::new(FakeKuruClient::default(), market());
        let ladder = quote_ladder();

        venue.submit_quote_ladder(ladder.clone()).unwrap();

        assert_eq!(
            venue.client().calls,
            vec![KuruCall::SubmitQuoteLadder(ladder)]
        );
    }

    #[test]
    fn quote_ladder_rejects_mismatched_instrument() {
        let mut venue = KuruExecutionVenue::new(FakeKuruClient::default(), market());
        let mut ladder = quote_ladder();
        ladder.instrument = InstrumentId::from("KURU.ETHUSDC");

        let err = venue.submit_quote_ladder(ladder).unwrap_err();
        assert!(err.to_string().contains("does not match"));
        assert!(venue.client().calls.is_empty());
    }

    #[test]
    fn quote_ladder_rejects_non_positive_level() {
        let mut venue = KuruExecutionVenue::new(FakeKuruClient::default(), market());
        let mut ladder = quote_ladder();
        ladder.bids[0].size = 0.0;

        let err = venue.submit_quote_ladder(ladder).unwrap_err();
        assert!(err.to_string().contains("bid_size"));
        assert!(venue.client().calls.is_empty());
    }

    fn market() -> KuruMarket {
        KuruMarket::with_symbol("KURU.MONUSDC", "0xmarket", "MON_USDC")
    }

    fn limit_submit(side: Side) -> SubmitOrderRequest {
        SubmitOrderRequest {
            timestamp: 100,
            client_order_id: ClientOrderId::from(format!(
                "Strategy:s|Quoter:q|{}|1",
                if side == Side::Buy { "buy" } else { "sell" }
            )),
            actor_id: algo_mm_core::ActorId::from("Quoter:q"),
            instrument: InstrumentId::from("KURU.MONUSDC"),
            side,
            order_type: OrderType::Limit,
            time_in_force: TimeInForce::Gtc,
            price: 99.5,
            quantity: 10.0,
        }
    }

    fn vault_outcome<const N: usize>(orders: [(Side, &str); N]) -> KuruVaultCommandOutcome {
        KuruVaultCommandOutcome {
            created_orders: orders
                .into_iter()
                .map(|(side, venue_order_id)| KuruVaultCreatedOrder {
                    side,
                    venue_order_id: VenueOrderId::from(venue_order_id),
                })
                .collect(),
        }
    }
}
