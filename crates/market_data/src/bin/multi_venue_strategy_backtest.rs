use algo_mm_actors::MultiVenuePortfolio;
use algo_mm_config::StrategyConfig;
use algo_mm_core::{ClientOrderId, InstrumentId, Side, SignalId, Timestamp};
use algo_mm_execution::{ExecutionVenue, OrderEvent, OrderRequest, RecordingExecutionVenue};
use algo_mm_feed::TradeUpdate;
use algo_mm_market_data::replay::{HistoricalMarketDataReader, HistoricalReplayRun};
use algo_mm_strategy::{RuntimeBuildOptions, StrategyEngine};
use algo_mm_valuation::SignalRegistry;
use anyhow::{Context, Result, anyhow, bail};
use chrono::DateTime;
use serde::Deserialize;
use serde_json::{Map, Value as JsonValue};
use std::{
    cmp::Ordering,
    collections::{BTreeMap, BTreeSet},
    env, fs,
    io::Write,
    path::PathBuf,
    sync::{Arc, RwLock},
};

#[derive(Default, Debug)]
struct Args {
    spec_path: Option<PathBuf>,
    output_dir: Option<PathBuf>,
    market_data_root: Option<PathBuf>,
    market_data_config: Option<PathBuf>,
}

impl Args {
    fn parse<I: Iterator<Item = String>>(mut args: I) -> Result<Self> {
        let mut parsed = Self::default();
        while let Some(arg) = args.next() {
            match arg.as_str() {
                "--spec" => parsed.spec_path = Some(PathBuf::from(req(&mut args, "--spec")?)),
                "--output-dir" => {
                    parsed.output_dir = Some(PathBuf::from(req(&mut args, "--output-dir")?))
                }
                "--market-data-root" => {
                    parsed.market_data_root =
                        Some(PathBuf::from(req(&mut args, "--market-data-root")?))
                }
                "--market-data-config" => {
                    parsed.market_data_config =
                        Some(PathBuf::from(req(&mut args, "--market-data-config")?))
                }
                "-h" | "--help" => {
                    print_usage();
                    std::process::exit(0);
                }
                other => bail!("unknown argument {other}"),
            }
        }
        Ok(parsed)
    }
}

#[derive(Deserialize)]
struct RunSpec {
    #[serde(default)]
    init_ts: Option<JsonValue>,
    start_ts: JsonValue,
    end_ts: JsonValue,
    #[serde(default)]
    tick_size: Option<f64>,
    #[serde(default)]
    portfolios: Map<String, JsonValue>,
    strategy: JsonValue,
}

#[derive(Deserialize, Default)]
struct PortfolioSpec {
    #[serde(default)]
    initial_positions: Map<String, JsonValue>,
}

fn main() -> Result<()> {
    dotenvy::dotenv().ok();
    let args = Args::parse(env::args().skip(1))?;
    let spec_path = args.spec_path.context("--spec is required")?;
    let output_dir = args.output_dir.context("--output-dir is required")?;

    let spec_text = fs::read_to_string(&spec_path)
        .with_context(|| format!("failed to read spec {}", spec_path.display()))?;
    let spec: RunSpec = serde_json::from_str(&spec_text)
        .with_context(|| format!("failed to parse spec {}", spec_path.display()))?;

    let strategy_json = serde_json::to_string(&spec.strategy)?;
    let config = StrategyConfig::from_json(&strategy_json).context("invalid strategy config")?;

    let start_ns = parse_ts(&spec.start_ts, "start_ts")?;
    let end_ns = parse_ts(&spec.end_ts, "end_ts")?;
    let init_ns = spec
        .init_ts
        .as_ref()
        .map(|v| parse_ts(v, "init_ts"))
        .transpose()?
        .unwrap_or(start_ns);
    if init_ns > start_ns {
        bail!("init_ts must be <= start_ts");
    }
    if start_ns >= end_ns {
        bail!("start_ts must be < end_ts");
    }

    let tick_size = spec.tick_size.unwrap_or(0.000_001);
    let mut options = RuntimeBuildOptions::new(tick_size);
    // Track the per-instrument starting positions seeded from the portfolios so the bin's
    // local accounting starts from the same point the actors see.
    let mut seeded_positions: BTreeMap<InstrumentId, f64> = BTreeMap::new();
    for (key, value) in &spec.portfolios {
        let portfolio_spec: PortfolioSpec = serde_json::from_value(value.clone())
            .with_context(|| format!("invalid portfolio spec for {key}"))?;
        let mut portfolio = MultiVenuePortfolio::new();
        for (instrument, qty_value) in portfolio_spec.initial_positions {
            let qty = qty_value
                .as_f64()
                .ok_or_else(|| anyhow!("portfolio {key} initial_positions[{instrument}] must be a number"))?;
            let inst_id = InstrumentId::from(instrument);
            portfolio = portfolio.with_initial_position(inst_id.clone(), qty);
            *seeded_positions.entry(inst_id).or_insert(0.0) += qty;
        }
        let shared: algo_mm_actors::SharedPortfolio = Arc::new(RwLock::new(portfolio));
        options = options.with_portfolio(key.clone(), shared);
    }
    let mut engine =
        StrategyEngine::from_config(&config, &options, &SignalRegistry::with_builtins())?;

    let fair_id: SignalId = config
        .actors
        .iter()
        .find_map(|a| a.valuation.clone())
        .context("no actor has a valuation; cannot determine fair value signal")?;

    let mut instruments: Vec<InstrumentId> = Vec::new();
    for feed in &config.feeds {
        let inst_str = feed
            .params
            .get("instrument")
            .and_then(JsonValue::as_str)
            .context("feeds[].instrument missing or not a string")?;
        instruments.push(InstrumentId::from(inst_str));
    }
    if instruments.is_empty() {
        bail!("feeds[] must include at least one instrument");
    }

    let trading_instruments: BTreeSet<InstrumentId> = config
        .actors
        .iter()
        .filter_map(|a| a.instrument.clone())
        .collect();
    if trading_instruments.is_empty() {
        bail!("at least one actor must declare an instrument to trade on");
    }

    let reader =
        HistoricalMarketDataReader::new(args.market_data_root, args.market_data_config)?;
    let replay = HistoricalReplayRun::new(reader, instruments.clone(), init_ns, end_ns)?;

    let mut venue = RecordingExecutionVenue::new();

    fs::create_dir_all(&output_dir)
        .with_context(|| format!("failed to create output dir {}", output_dir.display()))?;
    let mut trades_csv = fs::File::create(output_dir.join("trades.csv"))?;
    let mut fills_csv = fs::File::create(output_dir.join("fills.csv"))?;
    writeln!(
        trades_csv,
        "timestamp_ns,venue,action,side,price,quantity,client_order_id,fair_value,edge_bps"
    )?;
    writeln!(
        fills_csv,
        "timestamp_ns,venue,side,price,quantity,client_order_id,fair_value,venue_position_after,global_position_after,realized_cash_venue,mtm_pnl_venue"
    )?;

    // Lookup from client_order_id -> instrument so the fill loop can attribute fills per-venue.
    let mut order_instrument: BTreeMap<ClientOrderId, InstrumentId> = BTreeMap::new();
    let mut venue_position: BTreeMap<InstrumentId, f64> = trading_instruments
        .iter()
        .map(|i| (i.clone(), *seeded_positions.get(i).unwrap_or(&0.0)))
        .collect();
    let mut venue_realized: BTreeMap<InstrumentId, f64> = trading_instruments
        .iter()
        .map(|i| (i.clone(), 0.0))
        .collect();
    let mut venue_buys: BTreeMap<InstrumentId, u64> = BTreeMap::new();
    let mut venue_sells: BTreeMap<InstrumentId, u64> = BTreeMap::new();
    let mut venue_volume_base: BTreeMap<InstrumentId, f64> = BTreeMap::new();
    let mut venue_volume_quote: BTreeMap<InstrumentId, f64> = BTreeMap::new();
    let mut global_position: f64 = venue_position.values().sum();
    let mut last_fair: Option<f64> = None;
    let mut fair_history: Vec<(Timestamp, f64)> = Vec::new();
    let mut fill_records: Vec<(Timestamp, Side, f64)> = Vec::new();
    let mut next_fill_seq: u64 = 0;
    let mut requests_logged: usize = 0;

    for packet in replay.load_packets()? {
        let packet_ts = packet.timestamp();

        // Group trade events by trading instrument so each venue's trades match its own resting orders.
        let mut per_venue_trades: BTreeMap<InstrumentId, Vec<TradeUpdate>> = BTreeMap::new();
        for update in packet.updates() {
            let instrument = update.instrument();
            if !trading_instruments.contains(instrument) {
                continue;
            }
            if let Some(trade) = update.as_trade_update().copied() {
                per_venue_trades
                    .entry(instrument.clone())
                    .or_default()
                    .push(trade);
            }
        }

        let cycle = engine.on_market_data_packet_with_start_time(packet, start_ns)?;
        for request in &cycle.order_requests {
            if let OrderRequest::Submit(s) = request {
                order_instrument.insert(s.client_order_id.clone(), s.instrument.clone());
            }
            venue
                .send(request.clone())
                .map_err(|e| anyhow!("venue send: {}", e))?;
        }

        if let Some(snapshot) = engine.market_data.signal_snapshot(&fair_id) {
            if snapshot.is_valid {
                if let Some(v) = snapshot.value.as_f64() {
                    last_fair = Some(v);
                    let should_push = fair_history
                        .last()
                        .map(|(t, _)| *t < packet_ts)
                        .unwrap_or(true);
                    if should_push {
                        fair_history.push((packet_ts, v));
                    } else if let Some(last) = fair_history.last_mut() {
                        last.1 = v;
                    }
                }
            }
        }

        let mut virtual_remaining: BTreeMap<ClientOrderId, f64> = BTreeMap::new();
        for (instrument, trades) in &per_venue_trades {
            for trade in trades {
                let mut remaining_trade_size = trade.size;
                let mut candidates: Vec<(ClientOrderId, Side, f64, f64)> = engine
                    .order_manager
                    .orders()
                    .iter()
                    .filter(|(_, o)| o.instrument == *instrument && o.is_resting())
                    .filter(|(_, o)| crosses(o.side, o.price, trade.side, trade.price))
                    .map(|(id, o)| {
                        let remaining = *virtual_remaining
                            .get(id)
                            .unwrap_or(&o.remaining_quantity);
                        (id.clone(), o.side, o.price, remaining)
                    })
                    .collect();
                candidates.sort_by(|a, b| match trade.side {
                    Side::Buy => a.2.partial_cmp(&b.2).unwrap_or(Ordering::Equal),
                    Side::Sell => b.2.partial_cmp(&a.2).unwrap_or(Ordering::Equal),
                });
                for (coid, side, price, remaining) in candidates {
                    if remaining_trade_size <= 0.0 {
                        break;
                    }
                    if remaining <= 0.0 {
                        continue;
                    }
                    let fill_qty = remaining.min(remaining_trade_size);
                    if fill_qty <= 0.0 {
                        continue;
                    }
                    remaining_trade_size -= fill_qty;
                    virtual_remaining.insert(coid.clone(), remaining - fill_qty);
                    venue.push_event(OrderEvent::Filled {
                        timestamp: trade.timestamp.max(packet_ts),
                        client_order_id: coid,
                        fill_id: format!("sim-{}", next_fill_seq),
                        side,
                        price,
                        quantity: fill_qty,
                        fee_quote: 0.0,
                    });
                    next_fill_seq += 1;
                }
            }
        }

        let events = venue.poll();
        for event in events {
            let order_cycle = engine.on_order_event(event)?;
            if let Some(OrderEvent::Filled {
                timestamp,
                side,
                price,
                quantity,
                client_order_id,
                ..
            }) = order_cycle.applied_order_event
            {
                let instrument = order_instrument
                    .get(&client_order_id)
                    .cloned()
                    .unwrap_or_else(|| InstrumentId::from("UNKNOWN"));
                let signed = match side {
                    Side::Buy => quantity,
                    Side::Sell => -quantity,
                };
                let pos = venue_position.entry(instrument.clone()).or_insert(0.0);
                *pos += signed;
                let venue_pos_after = *pos;
                let realized = venue_realized.entry(instrument.clone()).or_insert(0.0);
                match side {
                    Side::Buy => {
                        *realized -= price * quantity;
                        *venue_buys.entry(instrument.clone()).or_insert(0) += 1;
                    }
                    Side::Sell => {
                        *realized += price * quantity;
                        *venue_sells.entry(instrument.clone()).or_insert(0) += 1;
                    }
                }
                *venue_volume_base.entry(instrument.clone()).or_insert(0.0) += quantity;
                *venue_volume_quote.entry(instrument.clone()).or_insert(0.0) += price * quantity;
                global_position += signed;
                fill_records.push((timestamp, side, price));
                let mtm_venue = *realized + venue_pos_after * last_fair.unwrap_or(0.0);
                writeln!(
                    fills_csv,
                    "{},{},{},{},{},{},{},{},{},{},{}",
                    timestamp,
                    instrument,
                    side_label(side),
                    price,
                    quantity,
                    client_order_id,
                    fair_str(last_fair),
                    venue_pos_after,
                    global_position,
                    format!("{:.6}", *realized),
                    format!("{:.6}", mtm_venue),
                )?;
            }
            for request in &order_cycle.order_requests {
                if let OrderRequest::Submit(s) = request {
                    order_instrument.insert(s.client_order_id.clone(), s.instrument.clone());
                }
                venue
                    .send(request.clone())
                    .map_err(|e| anyhow!("venue send: {}", e))?;
            }
        }

        let all_requests = venue.requests();
        while requests_logged < all_requests.len() {
            match &all_requests[requests_logged] {
                OrderRequest::Submit(s) => {
                    let edge_bps = match last_fair {
                        Some(fair) if fair > 0.0 => match s.side {
                            Side::Buy => (fair - s.price) / fair * 10_000.0,
                            Side::Sell => (s.price - fair) / fair * 10_000.0,
                        },
                        _ => f64::NAN,
                    };
                    writeln!(
                        trades_csv,
                        "{},{},submit,{},{},{},{},{},{}",
                        s.timestamp,
                        s.instrument,
                        side_label(s.side),
                        s.price,
                        s.quantity,
                        s.client_order_id,
                        fair_str(last_fair),
                        if edge_bps.is_nan() {
                            String::new()
                        } else {
                            format!("{:.4}", edge_bps)
                        },
                    )?;
                }
                OrderRequest::Cancel(c) => {
                    writeln!(
                        trades_csv,
                        "{},{},cancel,{},,,{},{},",
                        c.timestamp,
                        c.instrument,
                        side_label(c.side),
                        c.client_order_id,
                        fair_str(last_fair),
                    )?;
                }
            }
            requests_logged += 1;
        }
    }

    let final_fair = last_fair.unwrap_or(0.0);
    let total_fills: u64 = venue_buys.values().sum::<u64>() + venue_sells.values().sum::<u64>();
    let total_realized: f64 = venue_realized.values().sum();
    let total_mtm = total_realized + global_position * final_fair;
    let total_notional_value_traded: f64 = venue_volume_quote.values().sum();
    let per_venue = trading_instruments
        .iter()
        .map(|inst| {
            let pos = *venue_position.get(inst).unwrap_or(&0.0);
            let realized = *venue_realized.get(inst).unwrap_or(&0.0);
            let mtm = realized + pos * final_fair;
            (
                inst.to_string(),
                serde_json::json!({
                    "final_position_base": pos,
                    "realized_cash_quote": realized,
                    "mark_to_market_pnl_quote": mtm,
                    "buys_count": *venue_buys.get(inst).unwrap_or(&0),
                    "sells_count": *venue_sells.get(inst).unwrap_or(&0),
                    "gross_volume_base": *venue_volume_base.get(inst).unwrap_or(&0.0),
                    "gross_volume_quote": *venue_volume_quote.get(inst).unwrap_or(&0.0),
                }),
            )
        })
        .collect::<BTreeMap<_, _>>();

    let markout_2s_bps = compute_markouts_bps(&fill_records, &fair_history, 2 * 1_000_000_000);
    let markout_5s_bps = compute_markouts_bps(&fill_records, &fair_history, 5 * 1_000_000_000);

    let summary = serde_json::json!({
        "fill_count": total_fills,
        "final_global_position_base": global_position,
        "total_realized_cash_quote": total_realized,
        "final_fair_value": final_fair,
        "total_mark_to_market_pnl_quote": total_mtm,
        "total_notional_value_traded": total_notional_value_traded,
        "markout_2s_bps_mean": mean(&markout_2s_bps).map(JsonValue::from).unwrap_or(JsonValue::Null),
        "markout_2s_bps_median": median(markout_2s_bps.clone()).map(JsonValue::from).unwrap_or(JsonValue::Null),
        "markout_2s_sample_count": markout_2s_bps.len(),
        "markout_5s_bps_mean": mean(&markout_5s_bps).map(JsonValue::from).unwrap_or(JsonValue::Null),
        "markout_5s_bps_median": median(markout_5s_bps.clone()).map(JsonValue::from).unwrap_or(JsonValue::Null),
        "markout_5s_sample_count": markout_5s_bps.len(),
    });
    fs::write(
        output_dir.join("pnl_summary.json"),
        serde_json::to_string_pretty(&summary)?,
    )?;
    fs::write(
        output_dir.join("per_venue_pnl.json"),
        serde_json::to_string_pretty(&per_venue)?,
    )?;
    fs::write(output_dir.join("spec.used.json"), spec_text)?;

    eprintln!(
        "multi-venue backtest done: fills={} global_position={} realized={:.4} mtm={:.4}",
        total_fills, global_position, total_realized, total_mtm
    );
    Ok(())
}

fn crosses(my_side: Side, my_price: f64, trade_side: Side, trade_price: f64) -> bool {
    match (my_side, trade_side) {
        (Side::Sell, Side::Buy) => my_price <= trade_price,
        (Side::Buy, Side::Sell) => my_price >= trade_price,
        _ => false,
    }
}

fn side_label(s: Side) -> &'static str {
    match s {
        Side::Buy => "buy",
        Side::Sell => "sell",
    }
}

fn fair_str(fair: Option<f64>) -> String {
    fair.map(|v| format!("{:.10}", v)).unwrap_or_default()
}

fn req<I: Iterator<Item = String>>(args: &mut I, flag: &str) -> Result<String> {
    args.next()
        .ok_or_else(|| anyhow!("{flag} requires a value"))
}

fn parse_ts(value: &JsonValue, field: &str) -> Result<Timestamp> {
    match value {
        JsonValue::Number(n) if n.is_u64() => Ok(n.as_u64().unwrap()),
        JsonValue::Number(n) if n.is_i64() => {
            let v = n.as_i64().unwrap();
            Timestamp::try_from(v).with_context(|| format!("{field} must be non-negative"))
        }
        JsonValue::String(s) => {
            let mut normalized = s.replace(" GMT", "Z");
            if normalized.ends_with('Z') {
                normalized.truncate(normalized.len() - 1);
                normalized.push_str("+00:00");
            }
            let parsed = DateTime::parse_from_rfc3339(&normalized)
                .with_context(|| format!("invalid timestamp {s} for {field}"))?;
            let ns = parsed
                .timestamp_nanos_opt()
                .ok_or_else(|| anyhow!("timestamp {s} out of range for {field}"))?;
            Timestamp::try_from(ns).with_context(|| format!("{field} must be non-negative"))
        }
        _ => bail!("{field} must be integer ns or RFC3339 string"),
    }
}

fn fair_at(history: &[(Timestamp, f64)], target_ts: Timestamp) -> Option<f64> {
    if history.is_empty() {
        return None;
    }
    let last_ts = history.last().unwrap().0;
    if target_ts > last_ts {
        // Insufficient lookback after the fill — markout undefined.
        return None;
    }
    let idx = history.partition_point(|(t, _)| *t <= target_ts);
    if idx == 0 {
        None
    } else {
        Some(history[idx - 1].1)
    }
}

fn compute_markouts_bps(
    fills: &[(Timestamp, Side, f64)],
    fair_history: &[(Timestamp, f64)],
    horizon_ns: u64,
) -> Vec<f64> {
    let mut out = Vec::with_capacity(fills.len());
    for (ts, side, price) in fills {
        if *price <= 0.0 {
            continue;
        }
        let target = ts.saturating_add(horizon_ns);
        if let Some(fair_later) = fair_at(fair_history, target) {
            let sign = match side {
                Side::Buy => 1.0,
                Side::Sell => -1.0,
            };
            out.push(sign * (fair_later - *price) / *price * 10_000.0);
        }
    }
    out
}

fn mean(xs: &[f64]) -> Option<f64> {
    if xs.is_empty() {
        return None;
    }
    Some(xs.iter().sum::<f64>() / xs.len() as f64)
}

fn median(mut xs: Vec<f64>) -> Option<f64> {
    if xs.is_empty() {
        return None;
    }
    xs.sort_by(|a, b| a.partial_cmp(b).unwrap_or(Ordering::Equal));
    let n = xs.len();
    if n % 2 == 1 {
        Some(xs[n / 2])
    } else {
        Some((xs[n / 2 - 1] + xs[n / 2]) / 2.0)
    }
}

fn print_usage() {
    eprintln!(
        "usage: multi_venue_strategy_backtest --spec <PATH> --output-dir <PATH> \
         [--market-data-root <PATH>] [--market-data-config <PATH>]"
    );
}
