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
    feed_instruments: &[InstrumentId],
    vault_instrument: &InstrumentId,
    start_ns: Timestamp,
    end_ns: Timestamp,
    market_data_config: Option<PathBuf>,
) -> Result<Vec<LiveInput>> {
    let reader = HistoricalMarketDataReader::new(
        Some(market_data_root.to_path_buf()),
        market_data_config,
    )?;

    let mut merged: Vec<(Timestamp, u8, LiveInput)> = Vec::new();
    for instrument in feed_instruments {
        let packets = reader.load_packets(instrument, start_ns, end_ns)?;
        for packet in packets {
            merged.push((packet.timestamp(), 0, LiveInput::MarketData(packet)));
        }
    }

    let positions = KuruVaultReplaySource::load_position_snapshots(
        vault_dir,
        vault_instrument,
        start_ns,
        end_ns,
    )?;
    for snapshot in positions {
        let ts = snapshot.timestamp;
        merged.push((ts, 1, LiveInput::PositionSnapshot(snapshot)));
    }

    // Stable sort by (timestamp, source-priority): MarketData precedes
    // PositionSnapshot on ties since positions are typically observed *after*
    // the trade that caused them.
    merged.sort_by_key(|(ts, prio, _)| (*ts, *prio));
    Ok(merged.into_iter().map(|(_, _, input)| input).collect())
}
