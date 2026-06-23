use crate::avro_files::discover_avro_files;
use algo_mm_core::{InstrumentId, Side, Timestamp};
use algo_mm_feed::{BookOrder, BookUpdate, FeedBookLevel, TradeUpdate};
use algo_mm_strategy::{BookSnapshot, MarketDataPacket, MarketDataUpdate};
use anyhow::{Context, Result, anyhow, bail};
use apache_avro::{Reader, types::Value as AvroValue};
use serde::Deserialize;
use std::{
    fs::{self, File},
    path::{Path, PathBuf},
};

use super::{
    THREE_HOURS_NS, array_field, canonical_market_data_config_path, collect_packets, double_field,
    long_field, record_fields, side_field, union_record_field,
};

pub(crate) struct LighterHistoricalSource {
    markets: Vec<LighterMarketConfig>,
}

impl LighterHistoricalSource {
    pub(crate) fn new(market_data_config: Option<PathBuf>) -> Result<Self> {
        let config = LighterMarketDataConfigFile::load(market_data_config)?;
        Ok(Self {
            markets: config
                .markets
                .into_iter()
                .filter_map(|market| {
                    let symbol = market.symbol.or_else(|| market.base.clone())?;
                    Some(LighterMarketConfig {
                        symbol: normalize_lighter_symbol(&symbol),
                    })
                })
                .collect(),
        })
    }

    pub(crate) fn load_packets(
        &self,
        market_data_root: &Path,
        instrument: &InstrumentId,
        start_ns: Timestamp,
        end_ns: Timestamp,
    ) -> Result<Vec<MarketDataPacket>> {
        let market = self.market_for_instrument(instrument)?;
        let start_ns_i64 = i64::try_from(start_ns).context("start_ts exceeds i64")?;
        let end_ns_i64 = i64::try_from(end_ns).context("end_ts exceeds i64")?;
        let replay_start_ns = start_ns_i64.saturating_sub(THREE_HOURS_NS);
        let mut raw_events = Vec::new();
        self.read_events(
            market_data_root,
            &market.symbol,
            replay_start_ns,
            end_ns_i64,
            &mut raw_events,
        )?;

        let mut book = LighterBookState::default();
        collect_packets(
            raw_events,
            |event| event.timestamp_ns,
            end_ns_i64,
            |event| book.apply_to_updates(event, instrument.clone()),
        )
    }

    fn read_events(
        &self,
        market_data_root: &Path,
        symbol: &str,
        start_ns: i64,
        end_ns: i64,
        events: &mut Vec<LighterRawEvent>,
    ) -> Result<()> {
        let partition_root = market_data_partition_root(market_data_root, symbol);
        for path in discover_avro_files(&partition_root, start_ns, end_ns)? {
            read_event_file(&path, start_ns, end_ns, events)?;
        }
        Ok(())
    }

    fn market_for_instrument(&self, instrument: &InstrumentId) -> Result<LighterMarketConfig> {
        self.markets
            .iter()
            .find(|market| market.instrument() == instrument.as_str())
            .cloned()
            .ok_or_else(|| anyhow!("no Lighter market configured for instrument {instrument}"))
    }
}

#[derive(Default, Deserialize)]
struct LighterMarketDataConfigFile {
    #[serde(default)]
    markets: Vec<LighterMarketDataConfigMarket>,
}

impl LighterMarketDataConfigFile {
    fn load(path: Option<PathBuf>) -> Result<Self> {
        let path =
            path.unwrap_or_else(|| canonical_market_data_config_path("lighter-market-data.json"));
        let raw = fs::read_to_string(&path)
            .with_context(|| format!("failed to read config {}", path.display()))?;
        serde_json::from_str(&raw)
            .with_context(|| format!("failed to parse config {}", path.display()))
    }
}

#[derive(Deserialize)]
struct LighterMarketDataConfigMarket {
    #[serde(default)]
    base: Option<String>,
    #[serde(default)]
    symbol: Option<String>,
}

#[derive(Clone, Debug)]
struct LighterMarketConfig {
    symbol: String,
}

impl LighterMarketConfig {
    fn instrument(&self) -> String {
        format!("LIGHTER.{}", self.symbol)
    }
}

#[derive(Clone, Debug)]
struct LighterRawEvent {
    timestamp_ns: i64,
    kind: LighterRawEventKind,
}

#[derive(Clone, Debug)]
enum LighterRawEventKind {
    Snapshot {
        bids: Vec<LighterLevel>,
        asks: Vec<LighterLevel>,
    },
    Delta {
        bids: Vec<LighterLevel>,
        asks: Vec<LighterLevel>,
    },
    Trade {
        side: Side,
        price: f64,
        size: f64,
    },
}

#[derive(Clone, Debug, PartialEq)]
struct LighterLevel {
    price: f64,
    size: f64,
}

#[derive(Default)]
struct LighterBookState {
    bids: Vec<LighterLevel>,
    asks: Vec<LighterLevel>,
}

impl LighterBookState {
    fn apply_to_updates(
        &mut self,
        event: LighterRawEvent,
        instrument: InstrumentId,
    ) -> Result<Vec<MarketDataUpdate>> {
        let timestamp =
            Timestamp::try_from(event.timestamp_ns).context("market-data timestamp is negative")?;
        match event.kind {
            LighterRawEventKind::Snapshot { bids, asks } => {
                self.bids = bids;
                self.asks = asks;
                self.sort();
                Ok(vec![MarketDataUpdate::book_snapshot(BookSnapshot::new(
                    timestamp,
                    instrument,
                    self.feed_levels(Side::Buy),
                    self.feed_levels(Side::Sell),
                ))])
            }
            LighterRawEventKind::Delta { bids, asks } => {
                let mut updates =
                    Vec::with_capacity(bids.len().saturating_add(asks.len()));
                for level in bids {
                    updates.push(self.apply_level_change(
                        Side::Buy,
                        level,
                        timestamp,
                        instrument.clone(),
                    ));
                }
                for level in asks {
                    updates.push(self.apply_level_change(
                        Side::Sell,
                        level,
                        timestamp,
                        instrument.clone(),
                    ));
                }
                Ok(updates)
            }
            LighterRawEventKind::Trade { side, price, size } => {
                Ok(vec![MarketDataUpdate::trade_update(
                    instrument,
                    TradeUpdate::new(timestamp, side, price, size),
                )])
            }
        }
    }

    fn apply_level_change(
        &mut self,
        side: Side,
        level: LighterLevel,
        timestamp: Timestamp,
        instrument: InstrumentId,
    ) -> MarketDataUpdate {
        let qty_before = self.size_at(side, level.price);
        let level_before = self.level_index_at(side, level.price);
        self.set_level(side, level.clone());
        let qty_after = self.size_at(side, level.price);
        let book_level = if qty_after > 0.0 {
            self.level_index_at(side, level.price)
        } else {
            level_before
        };
        let mut book_update = BookUpdate::new(timestamp, side, level.price, qty_before, qty_after);
        if let Some(book_level) = book_level {
            book_update = book_update.with_level(book_level);
        }
        MarketDataUpdate::book_update(instrument, book_update)
    }

    fn size_at(&self, side: Side, price: f64) -> f64 {
        let levels = match side {
            Side::Buy => &self.bids,
            Side::Sell => &self.asks,
        };
        levels
            .iter()
            .find(|existing| existing.price == price)
            .map(|level| level.size)
            .unwrap_or(0.0)
    }

    fn level_index_at(&self, side: Side, price: f64) -> Option<usize> {
        let levels = match side {
            Side::Buy => &self.bids,
            Side::Sell => &self.asks,
        };
        levels.iter().position(|existing| existing.price == price)
    }

    fn set_level(&mut self, side: Side, level: LighterLevel) {
        let levels = match side {
            Side::Buy => &mut self.bids,
            Side::Sell => &mut self.asks,
        };
        if level.size <= 0.0 {
            levels.retain(|existing| existing.price != level.price);
        } else if let Some(existing) = levels
            .iter_mut()
            .find(|existing| existing.price == level.price)
        {
            existing.size = level.size;
        } else {
            levels.push(level);
        }
        self.sort();
    }

    fn feed_levels(&self, side: Side) -> Vec<FeedBookLevel> {
        let levels = match side {
            Side::Buy => &self.bids,
            Side::Sell => &self.asks,
        };
        levels
            .iter()
            .map(|level| {
                FeedBookLevel::new(
                    level.price,
                    vec![BookOrder::new(
                        format!("lighter-level:{:.12}", level.price),
                        level.size,
                    )],
                )
            })
            .collect()
    }

    fn sort(&mut self) {
        self.bids.sort_by(|left, right| {
            right
                .price
                .partial_cmp(&left.price)
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        self.asks.sort_by(|left, right| {
            left.price
                .partial_cmp(&right.price)
                .unwrap_or(std::cmp::Ordering::Equal)
        });
    }
}

fn read_event_file(
    path: &Path,
    start_ns: i64,
    end_ns: i64,
    events: &mut Vec<LighterRawEvent>,
) -> Result<()> {
    let file = File::open(path).with_context(|| format!("failed to open {}", path.display()))?;
    let reader = Reader::new(file).with_context(|| format!("failed to read {}", path.display()))?;
    for value in reader {
        let value = value.with_context(|| format!("failed to decode {}", path.display()))?;
        let fields = record_fields(&value)?;
        let timestamp_ns = long_field(fields, "timestampNs")?;
        if timestamp_ns < start_ns || timestamp_ns >= end_ns {
            continue;
        }
        events.push(LighterRawEvent {
            timestamp_ns,
            kind: event_kind(fields)?,
        });
    }
    Ok(())
}

fn event_kind(fields: &[(String, AvroValue)]) -> Result<LighterRawEventKind> {
    let (payload_index, payload_fields) = union_record_field(fields, "payload")?;
    match payload_index {
        0 => Ok(LighterRawEventKind::Snapshot {
            bids: levels(array_field(payload_fields, "bids")?)?,
            asks: levels(array_field(payload_fields, "asks")?)?,
        }),
        1 => Ok(LighterRawEventKind::Delta {
            bids: levels(array_field(payload_fields, "bids")?)?,
            asks: levels(array_field(payload_fields, "asks")?)?,
        }),
        2 => Ok(LighterRawEventKind::Trade {
            side: side_field(payload_fields, "side")?,
            price: double_field(payload_fields, "price")?,
            size: double_field(payload_fields, "size")?,
        }),
        other => bail!("unsupported Lighter payload union index {other}"),
    }
}

fn levels(values: &[AvroValue]) -> Result<Vec<LighterLevel>> {
    values
        .iter()
        .map(|value| level(record_fields(value)?))
        .collect()
}

fn level(fields: &[(String, AvroValue)]) -> Result<LighterLevel> {
    Ok(LighterLevel {
        price: double_field(fields, "price")?,
        size: double_field(fields, "size")?,
    })
}

fn market_data_partition_root(market_data_root: &Path, symbol: &str) -> PathBuf {
    market_data_root
        .join("lighter")
        .join("events")
        .join(symbol)
}

fn normalize_lighter_symbol(value: &str) -> String {
    value.replace(['/', '-', '_'], "").to_ascii_uppercase()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn canonical_config_includes_requested_markets() {
        let source = LighterHistoricalSource::new(None).unwrap();
        for instrument in ["LIGHTER.MONUSDCP", "LIGHTER.BTCUSDCP", "LIGHTER.ETHUSDCP"] {
            assert!(
                source
                    .market_for_instrument(&InstrumentId::from(instrument))
                    .is_ok(),
                "{instrument} should be configured"
            );
        }
    }

    fn book_update_updates(updates: Vec<MarketDataUpdate>) -> Vec<BookUpdate> {
        updates
            .into_iter()
            .map(|update| {
                update
                    .as_book_update()
                    .unwrap_or_else(|| panic!("expected BookUpdate, got {update:?}"))
                    .clone()
            })
            .collect()
    }

    fn lighter_level(price: f64, size: f64) -> LighterLevel {
        LighterLevel { price, size }
    }

    #[test]
    fn delta_applies_per_side_levels_and_removes_on_zero_size() {
        let mut book = LighterBookState::default();
        let instrument = InstrumentId::from("LIGHTER.MONUSDCP");

        let snapshot = LighterRawEvent {
            timestamp_ns: 1,
            kind: LighterRawEventKind::Snapshot {
                bids: vec![lighter_level(100.0, 1.0), lighter_level(99.0, 2.0)],
                asks: vec![lighter_level(101.0, 3.0), lighter_level(102.0, 4.0)],
            },
        };
        book.apply_to_updates(snapshot, instrument.clone()).unwrap();

        let delta = LighterRawEvent {
            timestamp_ns: 2,
            kind: LighterRawEventKind::Delta {
                bids: vec![lighter_level(100.5, 7.0)],
                asks: vec![lighter_level(102.0, 0.0)],
            },
        };
        let updates = book_update_updates(book.apply_to_updates(delta, instrument).unwrap());

        assert_eq!(updates.len(), 2);

        let new_top_bid = &updates[0];
        assert_eq!(new_top_bid.side, Side::Buy);
        assert_eq!(new_top_bid.price, 100.5);
        assert_eq!(new_top_bid.qty_before, 0.0);
        assert_eq!(new_top_bid.qty_after, 7.0);
        assert_eq!(new_top_bid.level, Some(0));

        let removed_ask = &updates[1];
        assert_eq!(removed_ask.side, Side::Sell);
        assert_eq!(removed_ask.price, 102.0);
        assert_eq!(removed_ask.qty_before, 4.0);
        assert_eq!(removed_ask.qty_after, 0.0);
        assert_eq!(removed_ask.level, Some(1));
    }

    #[test]
    fn empty_delta_emits_no_updates() {
        let mut book = LighterBookState::default();
        let event = LighterRawEvent {
            timestamp_ns: 1,
            kind: LighterRawEventKind::Delta {
                bids: Vec::new(),
                asks: Vec::new(),
            },
        };
        let updates = book
            .apply_to_updates(event, InstrumentId::from("LIGHTER.MONUSDCP"))
            .unwrap();
        assert!(updates.is_empty());
    }
}
