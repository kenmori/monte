//! `strategy_backtest` — operator-runnable Kuru-only backtest binary.
//!
//! Usage:
//! ```sh
//! cargo run --bin strategy_backtest -- \
//!   --config path/to/runtime.json \
//!   --instrument KURU.MONUSDC \
//!   --start-ns 1780000000000000000 --end-ns 1780086400000000000 \
//!   --market-data-root data \
//!   --vault-dir data/kuru_vault \
//!   --output-jsonl out/backtest.jsonl
//! ```

use algo_mm_backtest::{
    BacktestHarness, PriceTimePriorityEngine, SimulatedVenue, load_replay_inputs,
};
use algo_mm_config::RuntimeConfig;
use algo_mm_core::{InstrumentId, VenueId};
use algo_mm_execution::VenueRouter;
use algo_mm_post_trade::JsonlPostTradeWriter;
use algo_mm_strategy::{RuntimeBuildOptions, StrategyEngine, StrategyRunner};
use algo_mm_valuation::SignalRegistry;
use anyhow::{Context, Result, anyhow, bail};
use std::env;
use std::fs::{self, OpenOptions};
use std::io::BufWriter;
use std::path::PathBuf;
use std::process::ExitCode;

fn main() -> ExitCode {
    match run(env::args().skip(1)) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("error: {err:#}");
            ExitCode::FAILURE
        }
    }
}

fn run(args: impl IntoIterator<Item = String>) -> Result<()> {
    let cli = Cli::parse(args)?;
    let runtime_config_text = fs::read_to_string(&cli.config)
        .with_context(|| format!("reading {}", cli.config.display()))?;
    let runtime_config = RuntimeConfig::from_json(&runtime_config_text)
        .context("parsing RuntimeConfig")?;
    runtime_config.validate().context("validating RuntimeConfig")?;

    let default_tick_size = runtime_config
        .default_tick_size
        .ok_or_else(|| anyhow!("default_tick_size missing in RuntimeConfig"))?;
    let strategy_id = runtime_config
        .strategy_id
        .clone()
        .ok_or_else(|| anyhow!("strategy_id missing in RuntimeConfig"))?;
    let mut options = RuntimeBuildOptions::new(default_tick_size).with_strategy_id(strategy_id);
    if let Some(pnl) = &runtime_config.pnl_valuation {
        options = options.with_pnl_valuation(pnl.clone());
    }

    let engine = StrategyEngine::from_config(
        &runtime_config.strategy,
        &options,
        &SignalRegistry::with_builtins(),
    )
    .map_err(|err| anyhow!("StrategyEngine::from_config: {err:?}"))?;

    let primary_venue_id = VenueId::new("kuru");
    let latency_ns: u64 = cli.latency_ms.saturating_mul(1_000_000);
    let simulated_venue: SimulatedVenue<PriceTimePriorityEngine> =
        SimulatedVenue::standard(primary_venue_id.clone(), vec![cli.instrument.clone()])
            .with_latency_ns(latency_ns);
    println!("simulated venue latency: {} ms", cli.latency_ms);

    let mut router = VenueRouter::new();
    router
        .register(primary_venue_id.clone(), Box::new(simulated_venue))
        .map_err(|err| anyhow!("router.register: {err}"))?;

    if let Some(parent) = cli.output_jsonl.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent)
            .with_context(|| format!("creating {}", parent.display()))?;
    }
    let sink_file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(&cli.output_jsonl)
        .with_context(|| format!("opening {}", cli.output_jsonl.display()))?;
    let sink = JsonlPostTradeWriter::new(BufWriter::new(sink_file));

    let runner = StrategyRunner::new(engine, router, sink);

    // All instruments referenced by the strategy's feeds get replayed for
    // signal updates; only the primary instrument's vault data is replayed.
    let feed_instruments: Vec<InstrumentId> = runtime_config
        .strategy
        .feeds
        .iter()
        .filter_map(|feed| {
            feed.params
                .get("instrument")
                .and_then(|v| v.as_str())
                .map(InstrumentId::new)
        })
        .collect();
    if feed_instruments.is_empty() {
        bail!("RuntimeConfig.strategy.feeds is empty; need at least one feed instrument");
    }
    let inputs = load_replay_inputs(
        &cli.market_data_root,
        &cli.vault_dir,
        &feed_instruments,
        &cli.instrument,
        cli.start_ns,
        cli.end_ns,
        cli.market_data_config.clone(),
    )
    .context("load_replay_inputs")?;
    println!(
        "loaded {} inputs ({} feed instruments) from {} → {} (primary {})",
        inputs.len(),
        feed_instruments.len(),
        cli.start_ns,
        cli.end_ns,
        cli.instrument
    );

    let mut harness = BacktestHarness::new(runner, primary_venue_id.clone());
    let mut summary = algo_mm_backtest::BacktestSummary::default();
    for input in inputs {
        harness.step(input, &mut summary)?;
    }
    println!(
        "backtest summary: {} inputs consumed, {} market-data packets seen, {} fills observed",
        summary.inputs_consumed, summary.market_data_packets_seen, summary.fills_observed,
    );

    let runner = harness.into_runner();
    if let Some(venue) = runner
        .venue
        .adapter::<SimulatedVenue<PriceTimePriorityEngine>>(&primary_venue_id)
    {
        let engine = venue.matching_engine();
        println!(
            "matching engine stats: trades_observed={} fills_emitted={} crossed_book_clears={} resting_orders_end={}",
            engine.trades_observed,
            engine.fills_emitted,
            engine.crossed_book_clears,
            engine.resting_order_count()
        );
    }

    Ok(())
}

struct Cli {
    config: PathBuf,
    instrument: InstrumentId,
    start_ns: u64,
    end_ns: u64,
    market_data_root: PathBuf,
    vault_dir: PathBuf,
    market_data_config: Option<PathBuf>,
    output_jsonl: PathBuf,
    /// Static one-way (strategy → venue) action latency in milliseconds.
    /// Defaults to 200 ms; pass `--latency-ms 0` to disable.
    latency_ms: u64,
}

impl Cli {
    fn parse(args: impl IntoIterator<Item = String>) -> Result<Self> {
        let mut config = None;
        let mut instrument = None;
        let mut start_ns = None;
        let mut end_ns = None;
        let mut market_data_root = None;
        let mut vault_dir = None;
        let mut market_data_config = None;
        let mut output_jsonl = None;
        let mut latency_ms: Option<u64> = None;

        let mut args = args.into_iter();
        while let Some(arg) = args.next() {
            let take = |args: &mut dyn Iterator<Item = String>, flag: &str| -> Result<String> {
                args.next()
                    .ok_or_else(|| anyhow!("{flag} requires a value"))
            };
            match arg.as_str() {
                "--config" => config = Some(PathBuf::from(take(&mut args, "--config")?)),
                "--instrument" => {
                    instrument = Some(InstrumentId::new(take(&mut args, "--instrument")?))
                }
                "--start-ns" => {
                    start_ns =
                        Some(take(&mut args, "--start-ns")?.parse::<u64>().context("--start-ns")?)
                }
                "--end-ns" => {
                    end_ns =
                        Some(take(&mut args, "--end-ns")?.parse::<u64>().context("--end-ns")?)
                }
                "--market-data-root" => {
                    market_data_root = Some(PathBuf::from(take(&mut args, "--market-data-root")?))
                }
                "--vault-dir" => vault_dir = Some(PathBuf::from(take(&mut args, "--vault-dir")?)),
                "--market-data-config" => {
                    market_data_config =
                        Some(PathBuf::from(take(&mut args, "--market-data-config")?))
                }
                "--output-jsonl" => {
                    output_jsonl = Some(PathBuf::from(take(&mut args, "--output-jsonl")?))
                }
                "--latency-ms" => {
                    latency_ms = Some(
                        take(&mut args, "--latency-ms")?
                            .parse::<u64>()
                            .context("--latency-ms")?,
                    )
                }
                "--help" | "-h" => bail!(usage()),
                other => bail!("unknown argument {other}\n{}", usage()),
            }
        }
        Ok(Self {
            config: config.ok_or_else(|| anyhow!("--config required\n{}", usage()))?,
            instrument: instrument
                .ok_or_else(|| anyhow!("--instrument required\n{}", usage()))?,
            start_ns: start_ns.ok_or_else(|| anyhow!("--start-ns required\n{}", usage()))?,
            end_ns: end_ns.ok_or_else(|| anyhow!("--end-ns required\n{}", usage()))?,
            market_data_root: market_data_root.unwrap_or_else(|| PathBuf::from("data")),
            vault_dir: vault_dir.unwrap_or_else(|| PathBuf::from("data/kuru_vault")),
            market_data_config,
            output_jsonl: output_jsonl
                .ok_or_else(|| anyhow!("--output-jsonl required\n{}", usage()))?,
            latency_ms: latency_ms.unwrap_or(200),
        })
    }
}

fn usage() -> &'static str {
    "usage: strategy_backtest \
     --config <PATH> \
     --instrument <ID> \
     --start-ns <NS> --end-ns <NS> \
     [--market-data-root <DIR>] \
     [--vault-dir <DIR>] \
     [--market-data-config <PATH>] \
     --output-jsonl <PATH> \
     [--latency-ms <MS>]   (default 200)"
}
