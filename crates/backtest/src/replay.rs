//! `load_replay_inputs` — aggregate Avro-backed market data + vault snapshots
//! into a single chronologically-sorted `Vec<LiveInput>` ready for
//! `BacktestHarness::run`. Lives in `crates/backtest` rather than
//! `crates/market_data` because the merge needs `algo_mm_strategy::LiveInput`,
//! and pulling `algo-mm-strategy` into `algo-mm-market-data` purely for one
//! enum was not worth the extra coupling.

use algo_mm_core::{InstrumentId, Timestamp};
use algo_mm_market_data::replay::{HistoricalMarketDataReader, KuruVaultReplaySource};
use algo_mm_strategy::LiveInput;
use anyhow::Result;
use std::path::{Path, PathBuf};

pub fn load_replay_inputs(
    market_data_root: &Path,
    vault_dir: &Path,
    instrument: &InstrumentId,
    start_ns: Timestamp,
    end_ns: Timestamp,
    market_data_config: Option<PathBuf>,
) -> Result<Vec<LiveInput>> {
    let reader = HistoricalMarketDataReader::new(
        Some(market_data_root.to_path_buf()),
        market_data_config,
    )?;
    let packets = reader.load_packets(instrument, start_ns, end_ns)?;
    let positions =
        KuruVaultReplaySource::load_position_snapshots(vault_dir, instrument, start_ns, end_ns)?;

    // (timestamp, source-priority, LiveInput). source-priority breaks ties so
    // PositionSnapshots and MarketDataPackets at the same nanosecond have a
    // deterministic ordering — MarketData first, since positions are typically
    // observed *after* the trade that caused them.
    let mut merged: Vec<(Timestamp, u8, LiveInput)> =
        Vec::with_capacity(packets.len() + positions.len());
    for packet in packets {
        merged.push((packet.timestamp(), 0, LiveInput::MarketData(packet)));
    }
    for snapshot in positions {
        let ts = snapshot.timestamp;
        merged.push((ts, 1, LiveInput::PositionSnapshot(snapshot)));
    }
    merged.sort_by_key(|(ts, prio, _)| (*ts, *prio));

    Ok(merged.into_iter().map(|(_, _, input)| input).collect())
}
