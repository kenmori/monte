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
use serde_json::Value as JsonValue;
use std::{cmp::Ordering, collections::BTreeMap, env, fs, io::Write, path::PathBuf};

const KURU_INSTRUMENT: &str = "KURU.MONUSDC";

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
    strategy: JsonValue,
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
    let options = RuntimeBuildOptions::new(tick_size);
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

    let reader =
        HistoricalMarketDataReader::new(args.market_data_root, args.market_data_config)?;
    let replay = HistoricalReplayRun::new(reader, instruments, init_ns, end_ns)?;

    let mut venue = RecordingExecutionVenue::new();

    fs::create_dir_all(&output_dir)
        .with_context(|| format!("failed to create output dir {}", output_dir.display()))?;
    let mut trades_csv = fs::File::create(output_dir.join("trades.csv"))?;
    let mut fills_csv = fs::File::create(output_dir.join("fills.csv"))?;
    writeln!(
        trades_csv,
        "timestamp_ns,action,side,price,quantity,client_order_id,fair_value,edge_bps"
    )?;
    writeln!(
        fills_csv,
        "timestamp_ns,side,price,quantity,client_order_id,fair_value,position_after,realized_cash,mark_to_market_pnl"
    )?;

    let kuru_instrument = InstrumentId::from(KURU_INSTRUMENT);

    let mut position: f64 = 0.0;
    let mut realized_cash: f64 = 0.0;
    let mut fill_count: u64 = 0;
    let mut buys_count: u64 = 0;
    let mut sells_count: u64 = 0;
    let mut gross_volume_quote: f64 = 0.0;
    let mut gross_volume_base: f64 = 0.0;
    let mut last_fair: Option<f64> = None;
    let mut next_fill_seq: u64 = 0;
    let mut requests_logged: usize = 0;

    for packet in replay.load_packets()? {
        let packet_ts = packet.timestamp();

        let kuru_trades: Vec<TradeUpdate> = packet
            .updates()
            .iter()
            .filter(|u| u.instrument().as_str() == KURU_INSTRUMENT)
            .filter_map(|u| u.as_trade_update().copied())
            .collect();

        let cycle = engine.on_market_data_packet_with_start_time(packet, start_ns)?;
        for request in &cycle.order_requests {
            venue
                .send(request.clone())
                .map_err(|e| anyhow!("venue send: {}", e))?;
        }

        if let Some(snapshot) = engine.market_data.signal_snapshot(&fair_id) {
            if snapshot.is_valid {
                if let Some(v) = snapshot.value.as_f64() {
                    last_fair = Some(v);
                }
            }
        }

        let mut virtual_remaining: BTreeMap<ClientOrderId, f64> = BTreeMap::new();
        for trade in &kuru_trades {
            let mut remaining_trade_size = trade.size;
            let mut candidates: Vec<(ClientOrderId, Side, f64, f64)> = engine
                .order_manager
                .orders()
                .iter()
                .filter(|(_, o)| o.instrument == kuru_instrument && o.is_resting())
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
                match side {
                    Side::Buy => {
                        position += quantity;
                        realized_cash -= price * quantity;
                        buys_count += 1;
                    }
                    Side::Sell => {
                        position -= quantity;
                        realized_cash += price * quantity;
                        sells_count += 1;
                    }
                }
                fill_count += 1;
                gross_volume_base += quantity;
                gross_volume_quote += price * quantity;
                let mtm = realized_cash + position * last_fair.unwrap_or(0.0);
                writeln!(
                    fills_csv,
                    "{},{},{},{},{},{},{},{},{}",
                    timestamp,
                    side_label(side),
                    price,
                    quantity,
                    client_order_id,
                    fair_str(last_fair),
                    position,
                    format!("{:.6}", realized_cash),
                    format!("{:.6}", mtm),
                )?;
            }
            for request in &order_cycle.order_requests {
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
                        "{},submit,{},{},{},{},{},{}",
                        s.timestamp,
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
                        "{},cancel,{},,,{},{},",
                        c.timestamp,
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
    let mtm = realized_cash + position * final_fair;
    let summary = serde_json::json!({
        "fill_count": fill_count,
        "buys_count": buys_count,
        "sells_count": sells_count,
        "final_position_base": position,
        "realized_cash_quote": realized_cash,
        "final_fair_value": final_fair,
        "mark_to_market_pnl_quote": mtm,
        "gross_volume_base": gross_volume_base,
        "total_notional_value_traded": gross_volume_quote,
    });
    fs::write(
        output_dir.join("pnl_summary.json"),
        serde_json::to_string_pretty(&summary)?,
    )?;
    fs::write(output_dir.join("spec.used.json"), spec_text)?;

    eprintln!(
        "backtest done: fills={} position={} realized_cash={:.4} mtm={:.4}",
        fill_count, position, realized_cash, mtm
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

fn print_usage() {
    eprintln!(
        "usage: strategy_backtest --spec <PATH> --output-dir <PATH> \
         [--market-data-root <PATH>] [--market-data-config <PATH>]"
    );
}
