//! Lighter public market data writer.
//!
//! Lighter is an API-based zk-rollup orderbook DEX. Unlike the Monad chain-log
//! sources (Kuru, Perpl), Lighter exposes its market data through a public
//! websocket and REST API, so this writer has two modes:
//!
//! - Live capture subscribes to the `order_book/{market}` and `trade/{market}`
//!   websocket channels and writes an append-only event stream, mirroring the
//!   CEX writers (Hyperliquid, Coinbase).
//! - Bounded backfill (selected by setting `WRITE_START_NS` and `WRITE_END_NS`)
//!   pages the public `/api/v1/trades` REST endpoint for the requested window
//!   and writes the same Trade rows. Historical order book deltas are not
//!   available over REST, so a backfill is trades-only for the requested window.
//!
//! Numeric Lighter market indices are resolved from configured `base` symbols
//! through `/api/v1/orderBooks` at startup, so the checked-in config does not
//! hard-code indices that can change between deployments.

use crate::avro_files::{finalize_avro_file, live_segment_end_for, live_segment_start_for};
use anyhow::{Context, Result, anyhow, bail};
use apache_avro::{Codec, Schema, Writer, types::Value};
use chrono::{Datelike, TimeZone, Utc};
use dotenvy::dotenv;
use futures_util::{SinkExt, StreamExt};
use reqwest::Client;
use serde::Deserialize;
use serde_json::json;
use std::{
    collections::HashMap,
    env,
    fs::{self, File, OpenOptions},
    io::BufWriter,
    path::{Path, PathBuf},
};
use tokio::time::{Duration, Instant, sleep_until};
use tokio_tungstenite::{connect_async, tungstenite::Message};

/// Write half of the Lighter websocket after splitting the stream.
type WsSink = futures_util::stream::SplitSink<
    tokio_tungstenite::WebSocketStream<tokio_tungstenite::MaybeTlsStream<tokio::net::TcpStream>>,
    Message,
>;

const LIGHTER_DATA_DIR_NAME: &str = "lighter";
const DEFAULT_WS_URL: &str = "wss://mainnet.zklighter.elliot.ai/stream";
const DEFAULT_REST_URL: &str = "https://mainnet.zklighter.elliot.ai";
const TRADES_PAGE_LIMIT: usize = 100;
const MAX_BACKFILL_PAGES: usize = 1_000_000;

pub async fn run_from_env() -> Result<()> {
    dotenv().ok();

    let config = Config::from_env()?;
    let schema = Box::leak(Box::new(
        Schema::parse_str(include_str!("../schemas/lighter_market_event.avsc"))
            .context("failed to parse Lighter Avro schema")?,
    ));
    let markets = resolve_markets(&config).await?;
    match config.backfill_window() {
        Some((start_ns, end_ns)) => run_backfill(config, schema, markets, start_ns, end_ns).await,
        None => App::new(config, schema, markets)?.run().await,
    }
}

/// A configured market with its resolved numeric Lighter index.
#[derive(Clone, Debug)]
struct ResolvedMarket {
    market_id: i64,
    symbol: String,
}

async fn resolve_markets(config: &Config) -> Result<Vec<ResolvedMarket>> {
    let needs_lookup = config.markets.iter().any(|market| market.market_id.is_none());
    let by_base = if needs_lookup {
        LighterRestClient::new(&config.rest_url, config.request_timeout)?
            .market_ids_by_base()
            .await
            .context("failed to resolve Lighter market indices from /api/v1/orderBooks")?
    } else {
        HashMap::new()
    };

    let mut resolved = Vec::new();
    for market in &config.markets {
        let market_id = match market.market_id {
            Some(market_id) => market_id,
            None => {
                let base = market
                    .base
                    .as_deref()
                    .ok_or_else(|| anyhow!("Lighter market {} needs market_id or base", market.symbol))?
                    .to_ascii_uppercase();
                match by_base.get(&base) {
                    Some(market_id) => *market_id,
                    None => {
                        eprintln!(
                            "lighter: base {base} for {} not listed in order books metadata; skipping",
                            market.symbol
                        );
                        continue;
                    }
                }
            }
        };
        resolved.push(ResolvedMarket {
            market_id,
            symbol: market.symbol.clone(),
        });
    }

    if resolved.is_empty() {
        bail!("no Lighter markets resolved from config");
    }
    Ok(resolved)
}

struct App {
    config: Config,
    markets: HashMap<i64, MarketRuntime>,
    min_event_timestamp_ns: i64,
}

impl App {
    fn new(config: Config, schema: &'static Schema, markets: Vec<ResolvedMarket>) -> Result<Self> {
        let lookback_ns = config.initial_lookback.as_nanos().min(i64::MAX as u128) as i64;
        let capture_start_ns = now_timestamp_ns()?;
        let min_event_timestamp_ns = capture_start_ns.saturating_sub(lookback_ns);
        let markets = markets
            .into_iter()
            .map(|market| {
                let writer = RotatingAvroWriter::new(
                    schema,
                    config.avro_codec.codec(),
                    config.data_dir.clone(),
                    &market,
                    capture_start_ns,
                    config.segment_duration,
                );
                (
                    market.market_id,
                    MarketRuntime {
                        market_id: market.market_id,
                        symbol: market.symbol,
                        writer,
                        sequence_number: 0,
                        book_initialized: false,
                    },
                )
            })
            .collect();
        Ok(Self {
            config,
            markets,
            min_event_timestamp_ns,
        })
    }

    async fn run(mut self) -> Result<()> {
        let result = self.run_loop().await;
        let close_result = self.close_writers();
        result.and(close_result)
    }

    async fn run_loop(&mut self) -> Result<()> {
        let (ws, _) = connect_async(&self.config.ws_url)
            .await
            .with_context(|| format!("failed to connect {}", self.config.ws_url))?;
        // Split so the keepalive arm can write while the read arm borrows the
        // stream half; a single socket cannot be borrowed by two select arms.
        let (mut write, mut read) = ws.split();

        for market in self.markets.values() {
            for channel in [
                format!("order_book/{}", market.market_id),
                format!("trade/{}", market.market_id),
            ] {
                write
                    .send(Message::Text(
                        json!({ "type": "subscribe", "channel": channel })
                            .to_string()
                            .into(),
                    ))
                    .await
                    .with_context(|| format!("failed to subscribe {channel}"))?;
            }
        }

        let stop_at = self
            .config
            .run_seconds
            .map(|duration| Instant::now() + duration);
        let mut rotate_tick = tokio::time::interval(Duration::from_secs(1));
        rotate_tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
        let mut keepalive_tick = tokio::time::interval(Duration::from_secs(30));
        keepalive_tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
        loop {
            tokio::select! {
                _ = rotate_tick.tick() => {
                    self.close_expired_writers(now_timestamp_ns()?)?;
                }
                _ = keepalive_tick.tick() => {
                    write
                        .send(Message::Text(json!({ "type": "ping" }).to_string().into()))
                        .await
                        .context("failed to send Lighter keepalive ping")?;
                }
                _ = async {
                    if let Some(stop_at) = stop_at {
                        sleep_until(stop_at).await;
                    } else {
                        std::future::pending::<()>().await;
                    }
                } => break,
                message = read.next() => {
                    let Some(message) = message else {
                        bail!("Lighter websocket closed");
                    };
                    match message.context("Lighter websocket error")? {
                        Message::Text(text) => {
                            self.dispatch_payload(&mut write, &text).await?;
                        }
                        Message::Binary(bytes) => {
                            let text = std::str::from_utf8(&bytes)
                                .context("Lighter websocket binary message is not UTF-8")?;
                            self.dispatch_payload(&mut write, text).await?;
                        }
                        Message::Ping(payload) => {
                            write.send(Message::Pong(payload)).await.context("failed to send pong")?;
                        }
                        Message::Close(_) => break,
                        Message::Pong(_) | Message::Frame(_) => {}
                    }
                }
            }
        }

        Ok(())
    }

    async fn dispatch_payload(&mut self, write: &mut WsSink, text: &str) -> Result<()> {
        let Some(message) = parse_ws_message(text) else {
            return Ok(());
        };
        if message.message_type == "ping" {
            write
                .send(Message::Text(json!({ "type": "pong" }).to_string().into()))
                .await
                .context("failed to reply Lighter pong")?;
            return Ok(());
        }
        if message.message_type.contains("order_book") {
            self.handle_order_book(message)
        } else if message.message_type.contains("trade") {
            self.handle_trades(message)
        } else {
            Ok(())
        }
    }

    fn handle_order_book(&mut self, message: WsMessage) -> Result<()> {
        let Some(market_id) = market_id_from_channel(&message.channel) else {
            return Ok(());
        };
        let Some(book) = message.order_book.as_ref() else {
            return Ok(());
        };
        let received_timestamp_ns = now_timestamp_ns()?;
        let timestamp_ns = book
            .last_updated_at
            .or(message.last_updated_at)
            .or(message.timestamp)
            .map(normalize_epoch_to_ns)
            .unwrap_or(received_timestamp_ns);
        if timestamp_ns < self.min_event_timestamp_ns {
            return Ok(());
        }
        let bids = levels_from_ws(&book.bids)?;
        let asks = levels_from_ws(&book.asks)?;
        let Some(market) = self.markets.get_mut(&market_id) else {
            return Ok(());
        };
        let is_snapshot = message.message_type.starts_with("subscribed") || !market.book_initialized;
        market.book_initialized = true;
        let payload = if is_snapshot {
            LighterPayload::BookSnapshot { bids, asks }
        } else {
            LighterPayload::BookDelta { bids, asks }
        };
        market.append_event(LighterEvent {
            timestamp_ns,
            received_timestamp_ns,
            market_id,
            source_offset: book.offset,
            payload,
        })
    }

    fn handle_trades(&mut self, message: WsMessage) -> Result<()> {
        let received_timestamp_ns = now_timestamp_ns()?;
        let channel_market_id = market_id_from_channel(&message.channel);
        let min_event_timestamp_ns = self.min_event_timestamp_ns;
        for trade in &message.trades {
            let market_id = channel_market_id.unwrap_or(trade.market_id);
            let timestamp_ns = normalize_epoch_to_ns(trade.timestamp);
            if timestamp_ns < min_event_timestamp_ns {
                continue;
            }
            let Some(market) = self.markets.get_mut(&market_id) else {
                continue;
            };
            let event = trade_event(trade, market_id, timestamp_ns, received_timestamp_ns)?;
            market.append_event(event)?;
        }
        Ok(())
    }

    fn close_expired_writers(&mut self, now_ns: i64) -> Result<()> {
        for market in self.markets.values_mut() {
            market.writer.close_expired(now_ns)?;
        }
        Ok(())
    }

    fn close_writers(&mut self) -> Result<()> {
        for market in self.markets.values_mut() {
            market.writer.close()?;
        }
        Ok(())
    }
}

async fn run_backfill(
    config: Config,
    schema: &'static Schema,
    markets: Vec<ResolvedMarket>,
    start_ns: i64,
    end_ns: i64,
) -> Result<()> {
    if start_ns >= end_ns {
        bail!("WRITE_START_NS must be < WRITE_END_NS");
    }
    let client = LighterRestClient::new(&config.rest_url, config.request_timeout)?;
    for market in &markets {
        backfill_market(&config, schema, &client, market, start_ns, end_ns).await?;
    }
    Ok(())
}

async fn backfill_market(
    config: &Config,
    schema: &'static Schema,
    client: &LighterRestClient,
    market: &ResolvedMarket,
    start_ns: i64,
    end_ns: i64,
) -> Result<()> {
    let fetched_timestamp_ns = now_timestamp_ns()?;
    let mut collected: Vec<WsTrade> = Vec::new();
    let mut cursor: Option<String> = None;
    for _ in 0..MAX_BACKFILL_PAGES {
        let page = client.trades_page(market.market_id, cursor.as_deref()).await?;
        if page.trades.is_empty() {
            break;
        }
        let mut reached_start = false;
        for trade in &page.trades {
            let timestamp_ns = normalize_epoch_to_ns(trade.timestamp);
            if timestamp_ns < start_ns {
                reached_start = true;
                continue;
            }
            if timestamp_ns >= end_ns {
                continue;
            }
            collected.push(trade.clone());
        }
        if reached_start {
            break;
        }
        match page.next_cursor.filter(|cursor| !cursor.is_empty()) {
            Some(next) => cursor = Some(next),
            None => break,
        }
    }

    collected.sort_by(|left, right| {
        (normalize_epoch_to_ns(left.timestamp), left.trade_id)
            .cmp(&(normalize_epoch_to_ns(right.timestamp), right.trade_id))
    });

    let mut writer = RotatingAvroWriter::new(
        schema,
        config.avro_codec.codec(),
        config.data_dir.clone(),
        market,
        start_ns,
        None,
    );
    let mut sequence_number = 0;
    for trade in collected {
        let timestamp_ns = normalize_epoch_to_ns(trade.timestamp);
        let event = trade_event(&trade, market.market_id, timestamp_ns, fetched_timestamp_ns)?;
        writer.append(timestamp_ns, event.to_avro(sequence_number))?;
        sequence_number += 1;
    }
    writer.close()
}

struct MarketRuntime {
    market_id: i64,
    symbol: String,
    writer: RotatingAvroWriter,
    sequence_number: i64,
    book_initialized: bool,
}

impl MarketRuntime {
    fn append_event(&mut self, event: LighterEvent) -> Result<()> {
        let sequence_number = self.sequence_number;
        self.sequence_number += 1;
        let timestamp_ns = event.timestamp_ns;
        let value = event.to_avro(sequence_number);
        self.writer.append(timestamp_ns, value)
    }
}

#[derive(Clone)]
struct Config {
    ws_url: String,
    rest_url: String,
    data_dir: PathBuf,
    run_seconds: Option<Duration>,
    segment_duration: Option<Duration>,
    initial_lookback: Duration,
    request_timeout: Duration,
    avro_codec: AvroCodecChoice,
    markets: Vec<MarketConfig>,
    write_start_ns: Option<i64>,
    write_end_ns: Option<i64>,
}

impl Config {
    fn from_env() -> Result<Self> {
        let config_file = LighterMarketDataConfigFile::load_from_env()?;
        let ws_url = env_var_any(&["LIGHTER_WS_URL", "WS_URL"])
            .or(config_file.websocket_url.clone())
            .unwrap_or_else(|| DEFAULT_WS_URL.to_string());
        let rest_url = env_var_any(&["LIGHTER_REST_URL", "REST_URL"])
            .or(config_file.rest_url.clone())
            .unwrap_or_else(|| DEFAULT_REST_URL.to_string());
        let market_data_root = env_var_any(&["MARKET_DATA_ROOT", "DATA_DIR"])
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("data"));
        let data_dir = market_data_root.join(LIGHTER_DATA_DIR_NAME);
        let run_seconds = parse_duration_secs_env(&["RUN_SECONDS", "CAPTURE_SECONDS"])?;
        let segment_duration = parse_segment_duration_env()?;
        let avro_codec = env::var("AVRO_CODEC")
            .ok()
            .map(|value| AvroCodecChoice::parse(&value))
            .transpose()?
            .unwrap_or(AvroCodecChoice::Zstandard);
        let initial_lookback = parse_duration_secs_env(&["INITIAL_LOOKBACK_SECONDS"])?
            .unwrap_or_else(|| Duration::from_secs(5));
        let request_timeout = parse_duration_secs_env(&["LIGHTER_REQUEST_TIMEOUT_SECS"])?
            .unwrap_or_else(|| Duration::from_secs(30));
        let write_start_ns = parse_i64_env("WRITE_START_NS")?;
        let write_end_ns = parse_i64_env("WRITE_END_NS")?;
        let markets = parse_markets(config_file)?;
        if markets.is_empty() {
            bail!("Lighter config must contain at least one market");
        }
        Ok(Self {
            ws_url,
            rest_url,
            data_dir,
            run_seconds,
            segment_duration,
            initial_lookback,
            request_timeout,
            avro_codec,
            markets,
            write_start_ns,
            write_end_ns,
        })
    }

    fn backfill_window(&self) -> Option<(i64, i64)> {
        match (self.write_start_ns, self.write_end_ns) {
            (Some(start_ns), Some(end_ns)) => Some((start_ns, end_ns)),
            _ => None,
        }
    }
}

#[derive(Clone, Default, Deserialize)]
struct LighterMarketDataConfigFile {
    #[serde(default)]
    websocket_url: Option<String>,
    #[serde(default)]
    rest_url: Option<String>,
    #[serde(default)]
    markets: Vec<LighterMarketDataConfigMarket>,
}

impl LighterMarketDataConfigFile {
    fn load_from_env() -> Result<Self> {
        let Some(path) =
            env_var_any(&["LIGHTER_MARKET_DATA_CONFIG", "MARKET_DATA_CONFIG"]).map(PathBuf::from)
        else {
            return Ok(Self {
                websocket_url: None,
                rest_url: None,
                markets: vec![
                    LighterMarketDataConfigMarket::new("MON", "MONUSDCP"),
                    LighterMarketDataConfigMarket::new("BTC", "BTCUSDCP"),
                    LighterMarketDataConfigMarket::new("ETH", "ETHUSDCP"),
                    LighterMarketDataConfigMarket::new("SOL", "SOLUSDCP"),
                ],
            });
        };
        let raw = fs::read_to_string(&path)
            .with_context(|| format!("failed to read {}", path.display()))?;
        serde_json::from_str(&raw).with_context(|| format!("failed to parse {}", path.display()))
    }
}

#[derive(Clone, Deserialize)]
struct LighterMarketDataConfigMarket {
    #[serde(default)]
    base: Option<String>,
    #[serde(default)]
    market_id: Option<i64>,
    #[serde(default)]
    symbol: Option<String>,
}

impl LighterMarketDataConfigMarket {
    fn new(base: &str, symbol: &str) -> Self {
        Self {
            base: Some(base.to_string()),
            market_id: None,
            symbol: Some(symbol.to_string()),
        }
    }
}

#[derive(Clone)]
struct MarketConfig {
    base: Option<String>,
    market_id: Option<i64>,
    symbol: String,
}

fn parse_markets(config: LighterMarketDataConfigFile) -> Result<Vec<MarketConfig>> {
    let mut markets = Vec::new();
    for market in config.markets {
        let symbol = match market.symbol.or_else(|| market.base.clone()) {
            Some(symbol) => normalize_symbol(&symbol),
            None => bail!("Lighter market needs a symbol or base"),
        };
        markets.push(MarketConfig {
            base: market.base,
            market_id: market.market_id,
            symbol,
        });
    }
    Ok(markets)
}

struct LighterRestClient {
    http: Client,
    base_url: String,
}

impl LighterRestClient {
    fn new(base_url: &str, timeout: Duration) -> Result<Self> {
        let http = Client::builder()
            .timeout(timeout)
            .build()
            .context("failed to build Lighter HTTP client")?;
        Ok(Self {
            http,
            base_url: base_url.trim_end_matches('/').to_string(),
        })
    }

    async fn market_ids_by_base(&self) -> Result<HashMap<String, i64>> {
        let url = format!("{}/api/v1/orderBooks", self.base_url);
        let response: OrderBooksResponse = self
            .http
            .get(&url)
            .send()
            .await
            .with_context(|| format!("failed to GET {url}"))?
            .error_for_status()
            .context("Lighter orderBooks returned an error status")?
            .json()
            .await
            .context("failed to decode Lighter orderBooks response")?;
        let mut by_base = HashMap::new();
        for order_book in response.order_books {
            by_base.insert(order_book.symbol.trim().to_ascii_uppercase(), order_book.market_id);
        }
        Ok(by_base)
    }

    async fn trades_page(&self, market_id: i64, cursor: Option<&str>) -> Result<TradesResponse> {
        let url = format!("{}/api/v1/trades", self.base_url);
        let mut query: Vec<(&str, String)> = vec![
            ("market_id", market_id.to_string()),
            ("sort_by", "timestamp".to_string()),
            ("sort_dir", "desc".to_string()),
            ("limit", TRADES_PAGE_LIMIT.to_string()),
        ];
        if let Some(cursor) = cursor {
            query.push(("cursor", cursor.to_string()));
        }
        let response: TradesResponse = self
            .http
            .get(&url)
            .query(&query)
            .send()
            .await
            .with_context(|| format!("failed to GET {url}"))?
            .error_for_status()
            .context("Lighter trades returned an error status")?
            .json()
            .await
            .context("failed to decode Lighter trades response")?;
        Ok(response)
    }
}

#[derive(Deserialize)]
struct OrderBooksResponse {
    #[serde(default, alias = "orderBooks")]
    order_books: Vec<OrderBookMeta>,
}

#[derive(Deserialize)]
struct OrderBookMeta {
    #[serde(alias = "marketId")]
    market_id: i64,
    symbol: String,
}

#[derive(Deserialize)]
struct TradesResponse {
    #[serde(default)]
    trades: Vec<WsTrade>,
    #[serde(default, alias = "cursor")]
    next_cursor: Option<String>,
}

fn parse_ws_message(text: &str) -> Option<WsMessage> {
    serde_json::from_str(text).ok()
}

#[derive(Deserialize)]
struct WsMessage {
    #[serde(default, rename = "type")]
    message_type: String,
    #[serde(default)]
    channel: String,
    #[serde(default)]
    order_book: Option<WsOrderBook>,
    #[serde(default)]
    trades: Vec<WsTrade>,
    #[serde(default)]
    last_updated_at: Option<i64>,
    #[serde(default)]
    timestamp: Option<i64>,
}

#[derive(Deserialize)]
struct WsOrderBook {
    #[serde(default)]
    bids: Vec<WsLevel>,
    #[serde(default)]
    asks: Vec<WsLevel>,
    #[serde(default)]
    offset: Option<i64>,
    #[serde(default)]
    last_updated_at: Option<i64>,
}

#[derive(Clone, Deserialize)]
struct WsLevel {
    price: String,
    size: String,
}

#[derive(Clone, Deserialize)]
struct WsTrade {
    #[serde(default)]
    trade_id: i64,
    #[serde(default)]
    trade_id_str: String,
    #[serde(default)]
    tx_hash: String,
    #[serde(default)]
    market_id: i64,
    price: String,
    size: String,
    #[serde(default)]
    usd_amount: String,
    #[serde(default)]
    is_maker_ask: bool,
    #[serde(default)]
    block_height: i64,
    timestamp: i64,
}

#[derive(Clone)]
struct LighterEvent {
    timestamp_ns: i64,
    received_timestamp_ns: i64,
    market_id: i64,
    source_offset: Option<i64>,
    payload: LighterPayload,
}

impl LighterEvent {
    fn to_avro(self, sequence_number: i64) -> Value {
        let event_type = match &self.payload {
            LighterPayload::BookSnapshot { .. } => Value::Enum(1, "BookSnapshot".to_string()),
            LighterPayload::BookDelta { .. } => Value::Enum(2, "BookDelta".to_string()),
            LighterPayload::Trade { .. } => Value::Enum(3, "Trade".to_string()),
        };
        let payload = match self.payload {
            LighterPayload::BookSnapshot { bids, asks } => Value::Union(
                0,
                Box::new(Value::Record(vec![
                    ("bids".to_string(), Value::Array(level_values(bids))),
                    ("asks".to_string(), Value::Array(level_values(asks))),
                ])),
            ),
            LighterPayload::BookDelta { bids, asks } => Value::Union(
                1,
                Box::new(Value::Record(vec![
                    ("bids".to_string(), Value::Array(level_values(bids))),
                    ("asks".to_string(), Value::Array(level_values(asks))),
                ])),
            ),
            LighterPayload::Trade {
                side,
                price,
                size,
                trade_id,
                trade_id_str,
                tx_hash,
                usd_amount,
                is_maker_ask,
                block_height,
            } => Value::Union(
                2,
                Box::new(Value::Record(vec![
                    ("side".to_string(), side.avro_enum()),
                    ("price".to_string(), Value::Double(price)),
                    ("size".to_string(), Value::Double(size)),
                    ("tradeId".to_string(), Value::Long(trade_id)),
                    ("tradeIdStr".to_string(), Value::String(trade_id_str)),
                    ("txHash".to_string(), Value::String(tx_hash)),
                    ("usdAmount".to_string(), Value::Double(usd_amount)),
                    ("isMakerAsk".to_string(), Value::Boolean(is_maker_ask)),
                    ("blockHeight".to_string(), Value::Long(block_height)),
                ])),
            ),
        };
        Value::Record(vec![
            ("eventType".to_string(), event_type),
            ("sequenceNumber".to_string(), Value::Long(sequence_number)),
            ("sourceOffset".to_string(), optional_long_value(self.source_offset)),
            ("timestampNs".to_string(), Value::Long(self.timestamp_ns)),
            (
                "receivedTimestampNs".to_string(),
                Value::Long(self.received_timestamp_ns),
            ),
            ("marketId".to_string(), Value::Long(self.market_id)),
            ("payload".to_string(), payload),
        ])
    }
}

#[derive(Clone)]
enum LighterPayload {
    BookSnapshot {
        bids: Vec<LighterLevel>,
        asks: Vec<LighterLevel>,
    },
    BookDelta {
        bids: Vec<LighterLevel>,
        asks: Vec<LighterLevel>,
    },
    Trade {
        side: Side,
        price: f64,
        size: f64,
        trade_id: i64,
        trade_id_str: String,
        tx_hash: String,
        usd_amount: f64,
        is_maker_ask: bool,
        block_height: i64,
    },
}

#[derive(Clone, Debug)]
struct LighterLevel {
    price: f64,
    size: f64,
}

#[derive(Clone, Copy)]
enum Side {
    Buy,
    Sell,
}

impl Side {
    fn avro_enum(self) -> Value {
        match self {
            Self::Buy => Value::Enum(1, "Buy".to_string()),
            Self::Sell => Value::Enum(2, "Sell".to_string()),
        }
    }
}

fn trade_event(
    trade: &WsTrade,
    market_id: i64,
    timestamp_ns: i64,
    received_timestamp_ns: i64,
) -> Result<LighterEvent> {
    let trade_id_str = if trade.trade_id_str.is_empty() {
        trade.trade_id.to_string()
    } else {
        trade.trade_id_str.clone()
    };
    Ok(LighterEvent {
        timestamp_ns,
        received_timestamp_ns,
        market_id,
        source_offset: None,
        payload: LighterPayload::Trade {
            // is_maker_ask means the resting maker was an ask, so the taker bought.
            side: if trade.is_maker_ask { Side::Buy } else { Side::Sell },
            price: parse_decimal_f64(&trade.price, "trade price")?,
            size: parse_decimal_f64(&trade.size, "trade size")?,
            trade_id: trade.trade_id,
            trade_id_str,
            tx_hash: trade.tx_hash.clone(),
            usd_amount: parse_decimal_f64_or_zero(&trade.usd_amount),
            is_maker_ask: trade.is_maker_ask,
            block_height: trade.block_height,
        },
    })
}

fn levels_from_ws(levels: &[WsLevel]) -> Result<Vec<LighterLevel>> {
    levels
        .iter()
        .map(|level| {
            Ok(LighterLevel {
                price: parse_decimal_f64(&level.price, "level price")?,
                size: parse_decimal_f64(&level.size, "level size")?,
            })
        })
        .collect()
}

struct RotatingAvroWriter {
    schema: &'static Schema,
    codec: Codec,
    data_dir: PathBuf,
    market_id: i64,
    symbol: String,
    capture_start_ns: i64,
    segment_duration_ns: Option<i64>,
    current: Option<OpenAvroFile>,
}

struct OpenAvroFile {
    segment_start_ns: i64,
    segment_end_ns: i64,
    path: PathBuf,
    writer: Writer<'static, BufWriter<File>>,
}

impl RotatingAvroWriter {
    fn new(
        schema: &'static Schema,
        codec: Codec,
        data_dir: PathBuf,
        market: &ResolvedMarket,
        capture_start_ns: i64,
        segment_duration: Option<Duration>,
    ) -> Self {
        let segment_duration_ns =
            segment_duration.map(|duration| duration.as_nanos().min(i64::MAX as u128) as i64);
        Self {
            schema,
            codec,
            data_dir,
            market_id: market.market_id,
            symbol: market.symbol.clone(),
            capture_start_ns,
            segment_duration_ns,
            current: None,
        }
    }

    fn append(&mut self, timestamp_ns: i64, value: Value) -> Result<()> {
        let segment_start_ns = self.segment_start_for(timestamp_ns);
        self.ensure_open(segment_start_ns)?;
        self.current
            .as_mut()
            .expect("writer opened")
            .writer
            .append(value)
            .context("failed to append Lighter Avro row")?;
        Ok(())
    }

    fn close(&mut self) -> Result<()> {
        self.close_current()
    }

    fn close_expired(&mut self, now_ns: i64) -> Result<()> {
        if self
            .current
            .as_ref()
            .map(|current| now_ns >= current.segment_end_ns)
            .unwrap_or(false)
        {
            self.close_current()?;
        }
        Ok(())
    }

    fn ensure_open(&mut self, segment_start_ns: i64) -> Result<()> {
        if self
            .current
            .as_ref()
            .map(|current| current.segment_start_ns == segment_start_ns)
            .unwrap_or(false)
        {
            return Ok(());
        }
        self.close_current()?;
        self.current = Some(self.open_file(segment_start_ns)?);
        Ok(())
    }

    fn close_current(&mut self) -> Result<()> {
        let Some(mut current) = self.current.take() else {
            return Ok(());
        };
        current
            .writer
            .flush()
            .context("failed to flush Lighter Avro writer")?;
        drop(current.writer);
        finalize_avro_file(&current.path, current.segment_start_ns, &["timestampNs"])?;
        Ok(())
    }

    fn open_file(&self, segment_start_ns: i64) -> Result<OpenAvroFile> {
        let segment_end_ns = live_segment_end_for(segment_start_ns, self.segment_duration_ns);
        let path = self.file_path(segment_start_ns);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)
                .with_context(|| format!("failed to create {}", parent.display()))?;
        }
        let file = OpenOptions::new()
            .create_new(true)
            .write(true)
            .open(&path)
            .with_context(|| format!("failed to create {}", path.display()))?;
        let mut writer = Writer::builder()
            .schema(self.schema)
            .writer(BufWriter::new(file))
            .codec(self.codec)
            .marker(rand::random())
            .build();
        writer
            .add_user_metadata("dataset_kind".to_string(), "events")
            .context("failed to add Lighter Avro metadata dataset_kind")?;
        writer
            .add_user_metadata("exchange".to_string(), "lighter")
            .context("failed to add Lighter Avro metadata exchange")?;
        writer
            .add_user_metadata("market_id".to_string(), self.market_id.to_string())
            .context("failed to add Lighter Avro metadata market_id")?;
        writer
            .add_user_metadata("market_symbol".to_string(), self.symbol.clone())
            .context("failed to add Lighter Avro metadata market_symbol")?;
        writer
            .add_user_metadata("schema_version".to_string(), "v1")
            .context("failed to add Lighter Avro metadata schema_version")?;
        writer
            .add_user_metadata("window_start_ns".to_string(), segment_start_ns.to_string())
            .context("failed to add Lighter Avro metadata window_start_ns")?;
        writer
            .add_user_metadata("window_end_ns".to_string(), segment_end_ns.to_string())
            .context("failed to add Lighter Avro metadata window_end_ns")?;
        Ok(OpenAvroFile {
            segment_start_ns,
            segment_end_ns,
            path,
            writer,
        })
    }

    fn file_path(&self, segment_start_ns: i64) -> PathBuf {
        market_window_dir(
            &self.data_dir.join("events"),
            &self.symbol,
            segment_start_ns,
        )
        .join(format!("{segment_start_ns}.avro"))
    }

    fn segment_start_for(&self, timestamp_ns: i64) -> i64 {
        if let Some(current) = &self.current {
            if timestamp_ns < current.segment_end_ns {
                return current.segment_start_ns;
            }
        }
        live_segment_start_for(timestamp_ns, self.capture_start_ns, self.segment_duration_ns)
    }
}

#[derive(Clone, Copy)]
enum AvroCodecChoice {
    Null,
    Deflate,
    Zstandard,
}

impl AvroCodecChoice {
    fn parse(value: &str) -> Result<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "null" => Ok(Self::Null),
            "deflate" => Ok(Self::Deflate),
            "zstandard" | "zstd" => Ok(Self::Zstandard),
            other => bail!("unsupported AVRO_CODEC {other}"),
        }
    }

    fn codec(self) -> Codec {
        match self {
            Self::Null => Codec::Null,
            Self::Deflate => Codec::Deflate,
            Self::Zstandard => Codec::Zstandard(Default::default()),
        }
    }
}

fn level_values(levels: Vec<LighterLevel>) -> Vec<Value> {
    levels
        .into_iter()
        .map(|level| {
            Value::Record(vec![
                ("price".to_string(), Value::Double(level.price)),
                ("size".to_string(), Value::Double(level.size)),
            ])
        })
        .collect()
}

fn optional_long_value(value: Option<i64>) -> Value {
    match value {
        Some(value) => Value::Union(1, Box::new(Value::Long(value))),
        None => Value::Union(0, Box::new(Value::Null)),
    }
}

fn parse_decimal_f64(value: &str, field: &str) -> Result<f64> {
    let parsed = value
        .parse::<f64>()
        .with_context(|| format!("invalid Lighter {field}: {value}"))?;
    if parsed.is_finite() {
        Ok(parsed)
    } else {
        bail!("invalid non-finite Lighter {field}: {value}");
    }
}

fn parse_decimal_f64_or_zero(value: &str) -> f64 {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return 0.0;
    }
    trimmed
        .parse::<f64>()
        .ok()
        .filter(|parsed| parsed.is_finite())
        .unwrap_or(0.0)
}

/// Normalize a Lighter epoch value to nanoseconds regardless of whether the
/// source reports seconds, milliseconds, microseconds, or nanoseconds.
fn normalize_epoch_to_ns(value: i64) -> i64 {
    let magnitude = value.unsigned_abs();
    let scale: i64 = if magnitude >= 1_000_000_000_000_000_000 {
        1
    } else if magnitude >= 1_000_000_000_000_000 {
        1_000
    } else if magnitude >= 1_000_000_000_000 {
        1_000_000
    } else {
        1_000_000_000
    };
    value.saturating_mul(scale)
}

fn market_id_from_channel(channel: &str) -> Option<i64> {
    channel
        .rsplit(|character: char| character == ':' || character == '/')
        .next()
        .and_then(|segment| segment.trim().parse().ok())
}

fn now_timestamp_ns() -> Result<i64> {
    Utc::now()
        .timestamp_nanos_opt()
        .ok_or_else(|| anyhow!("current timestamp out of range"))
}

fn market_window_dir(base_dir: &Path, symbol: &str, timestamp_ns: i64) -> PathBuf {
    let dt = Utc.timestamp_nanos(timestamp_ns);
    base_dir
        .join(symbol)
        .join(format!("{:04}", dt.year()))
        .join(format!("{:02}", dt.month()))
        .join(format!("{:02}", dt.day()))
}

fn normalize_symbol(value: &str) -> String {
    value.replace(['/', '-', '_'], "").to_ascii_uppercase()
}

fn parse_duration_secs_env(keys: &[&str]) -> Result<Option<Duration>> {
    let Some(value) = env_var_any(keys) else {
        return Ok(None);
    };
    let secs: u64 = value
        .parse()
        .with_context(|| format!("invalid duration seconds in {keys:?}"))?;
    Ok(Some(Duration::from_secs(secs)))
}

fn parse_segment_duration_env() -> Result<Option<Duration>> {
    env::var("SEGMENT_SECONDS")
        .or_else(|_| env::var("SEGMENT_INTERVAL_SECONDS"))
        .ok()
        .map(|value| {
            let secs: u64 = value.parse().context("invalid SEGMENT_SECONDS")?;
            if secs == 0 {
                bail!("SEGMENT_SECONDS must be greater than zero");
            }
            Ok::<Duration, anyhow::Error>(Duration::from_secs(secs))
        })
        .transpose()
}

fn parse_i64_env(key: &str) -> Result<Option<i64>> {
    match env::var(key) {
        Ok(value) => Ok(Some(
            value
                .trim()
                .parse()
                .with_context(|| format!("invalid {key}: {value}"))?,
        )),
        Err(_) => Ok(None),
    }
}

fn env_var_any(keys: &[&str]) -> Option<String> {
    keys.iter().find_map(|key| env::var(key).ok())
}
