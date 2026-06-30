//! Kuru vault replay path (Phase 3c).
//!
//! Reads `KuruVaultEvent`s from Avro files written by Phase 3b's live capture
//! (see `crates/market_data/src/kuru_vault.rs`), folds Deposit and Withdraw
//! deltas into a running per-instrument base-token position, and emits
//! `PositionSnapshot`s in timestamp order.
//!
//! Net quantity semantics: `net_quantity = cumulative_deposit_base -
//! cumulative_withdraw_base` (in display base-token units). This is the
//! observable position **change** since the first event in the replay range,
//! not an absolute balance. Recovering absolute balance requires a cold-start
//! REST sync, which Phase 6 wires through `Reconciliation`.

use crate::kuru_vault::{KuruVaultEvent, KuruVaultEventKind, kuru_vault_event_schema};
use algo_mm_core::{InstrumentId, PositionSnapshot, Timestamp};
use anyhow::{Context, Result};
use apache_avro::Reader;
use std::cmp::Ordering;
use std::fs::File;
use std::path::{Path, PathBuf};

pub struct KuruVaultReplaySource;

impl KuruVaultReplaySource {
    /// Read every `*.avro` file under `vault_dir`, decode events, filter by
    /// `[start_ns, end_ns)` on `event_time_ns()` and `instrument`, and emit
    /// `PositionSnapshot`s in chronological order.
    pub fn load_position_snapshots(
        vault_dir: &Path,
        instrument: &InstrumentId,
        start_ns: Timestamp,
        end_ns: Timestamp,
    ) -> Result<Vec<PositionSnapshot>> {
        let events = read_vault_events_from_dir(vault_dir)?;
        Ok(fold_events_into_snapshots(
            events,
            instrument,
            start_ns,
            end_ns,
        ))
    }
}

/// Fold an iterator of vault events into a running `PositionSnapshot`
/// timeline for a single instrument. Public to the module so the
/// integration test can drive synthetic events directly without writing to
/// disk.
pub(crate) fn fold_events_into_snapshots(
    mut events: Vec<KuruVaultEvent>,
    instrument: &InstrumentId,
    start_ns: Timestamp,
    end_ns: Timestamp,
) -> Vec<PositionSnapshot> {
    // Stable sort by (block_time_s, event_time_ms, log_index) so events with
    // tied block timestamps still emit in a deterministic order.
    events.sort_by(|a, b| {
        a.block_time_s
            .cmp(&b.block_time_s)
            .then(a.event_time_ms.cmp(&b.event_time_ms))
            .then(a.log_index.cmp(&b.log_index))
    });

    let mut net_quantity = 0.0f64;
    let mut snapshots = Vec::new();
    for event in events {
        if event.instrument.as_str() != instrument.as_str() {
            continue;
        }
        let event_ns = event_time_ns(&event);
        match event_ns_window(event_ns, start_ns, end_ns) {
            Ordering::Less => continue,    // before window
            Ordering::Greater => break,    // past window (sorted)
            Ordering::Equal => {}
        }
        match &event.event {
            KuruVaultEventKind::Deposit(d) => net_quantity += d.base_amount_token,
            KuruVaultEventKind::Withdraw(w) => net_quantity -= w.base_amount_token,
        }
        snapshots.push(PositionSnapshot {
            timestamp: event_ns as Timestamp,
            instrument: instrument.clone(),
            net_quantity,
        });
    }
    snapshots
}

/// Block-time-first nanosecond timestamp for the event. `block_time_s` is
/// authoritative; `event_time_ms` is a sub-second tiebreaker.
fn event_time_ns(event: &KuruVaultEvent) -> i64 {
    let block_ns = event.block_time_s.saturating_mul(1_000_000_000);
    // event_time_ms is the capture-time clock; project it into the
    // sub-second slot of block_time_s. If event_time_ms straddles a second
    // boundary vs block_time_s we still take block_time_s as the floor.
    let sub_second_ns =
        (event.event_time_ms % 1_000).saturating_mul(1_000_000);
    block_ns.saturating_add(sub_second_ns)
}

fn event_ns_window(event_ns: i64, start_ns: Timestamp, end_ns: Timestamp) -> Ordering {
    // `Timestamp` is u64; saturate into i64 to avoid an overflow wrap when
    // callers pass `u64::MAX` as a "no upper bound" sentinel.
    let start_i64: i64 = start_ns.try_into().unwrap_or(i64::MAX);
    let end_i64: i64 = end_ns.try_into().unwrap_or(i64::MAX);
    if event_ns < start_i64 {
        Ordering::Less
    } else if event_ns >= end_i64 {
        Ordering::Greater
    } else {
        Ordering::Equal
    }
}

fn read_vault_events_from_dir(vault_dir: &Path) -> Result<Vec<KuruVaultEvent>> {
    if !vault_dir.exists() {
        return Ok(Vec::new());
    }
    let mut paths: Vec<PathBuf> = std::fs::read_dir(vault_dir)
        .with_context(|| format!("failed to read vault dir {}", vault_dir.display()))?
        .filter_map(|entry| entry.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|ext| ext == "avro"))
        .collect();
    paths.sort();

    let schema = kuru_vault_event_schema();
    let mut events = Vec::new();
    for path in paths {
        let file =
            File::open(&path).with_context(|| format!("opening {}", path.display()))?;
        let reader = Reader::with_schema(schema, file)
            .with_context(|| format!("creating Avro reader for {}", path.display()))?;
        for value in reader {
            let value = value.with_context(|| format!("reading Avro value from {}", path.display()))?;
            let event = KuruVaultEvent::from_avro_value(&value)
                .with_context(|| format!("decoding KuruVaultEvent from {}", path.display()))?;
            events.push(event);
        }
    }
    Ok(events)
}

// Inline per CLAUDE.md test-placement rule: tests need
// `fold_events_into_snapshots` and `event_time_ns`, both `pub(crate)`/private
// helpers that should not join this crate's public API. The wider
// `KuruVaultReplaySource` API is integration-tested from
// `crates/market_data/tests/kuru_vault_replay.rs`.
#[cfg(test)]
mod tests {
    use super::*;
    use crate::kuru_vault::{
        ActiveVaultDeposit, ActiveVaultWithdraw, BlockCommitState, KuruVaultEventKind,
    };

    fn deposit(block_time_s: i64, base: f64, log_index: i64) -> KuruVaultEvent {
        KuruVaultEvent {
            block_number: 100 + log_index,
            block_time_s,
            event_time_ms: block_time_s * 1_000,
            transaction_hash: format!("0xtx{log_index}"),
            log_index,
            block_commit_state: BlockCommitState::Finalized,
            vault_address: "0xvault".to_owned(),
            market_address: "0xmarket".to_owned(),
            instrument: "KURU.MONUSDC".to_owned(),
            event: KuruVaultEventKind::Deposit(ActiveVaultDeposit {
                user: "0xuser".to_owned(),
                base_amount_raw: "0".to_owned(),
                quote_amount_raw: "0".to_owned(),
                shares_minted_raw: "0".to_owned(),
                base_amount_token: base,
                quote_amount_token: 0.0,
            }),
        }
    }

    fn withdraw(block_time_s: i64, base: f64, log_index: i64) -> KuruVaultEvent {
        KuruVaultEvent {
            block_number: 100 + log_index,
            block_time_s,
            event_time_ms: block_time_s * 1_000,
            transaction_hash: format!("0xtx{log_index}"),
            log_index,
            block_commit_state: BlockCommitState::Finalized,
            vault_address: "0xvault".to_owned(),
            market_address: "0xmarket".to_owned(),
            instrument: "KURU.MONUSDC".to_owned(),
            event: KuruVaultEventKind::Withdraw(ActiveVaultWithdraw {
                user: "0xuser".to_owned(),
                base_amount_raw: "0".to_owned(),
                quote_amount_raw: "0".to_owned(),
                shares_burned_raw: "0".to_owned(),
                base_amount_token: base,
                quote_amount_token: 0.0,
            }),
        }
    }

    #[test]
    fn fold_events_emits_running_net_quantity() {
        let instrument = InstrumentId::from("KURU.MONUSDC");
        let events = vec![
            deposit(100, 5.0, 1),
            deposit(101, 3.0, 1),
            withdraw(102, 2.0, 1),
            deposit(103, 1.5, 1),
        ];
        let snapshots = fold_events_into_snapshots(events, &instrument, 0, u64::MAX);
        let values: Vec<f64> = snapshots.iter().map(|s| s.net_quantity).collect();
        assert_eq!(values, vec![5.0, 8.0, 6.0, 7.5]);
    }

    #[test]
    fn fold_events_filters_by_instrument() {
        let instrument = InstrumentId::from("KURU.MONUSDC");
        let mut foreign = deposit(100, 10.0, 1);
        foreign.instrument = "KURU.OTHER".to_owned();
        let events = vec![foreign, deposit(101, 5.0, 1)];
        let snapshots = fold_events_into_snapshots(events, &instrument, 0, u64::MAX);
        assert_eq!(snapshots.len(), 1);
        assert_eq!(snapshots[0].net_quantity, 5.0);
    }

    #[test]
    fn fold_events_filters_by_time_window() {
        let instrument = InstrumentId::from("KURU.MONUSDC");
        let events = vec![
            deposit(100, 1.0, 1),
            deposit(200, 2.0, 1),
            deposit(300, 4.0, 1),
            deposit(400, 8.0, 1),
        ];
        // Window covers block_time_s 150..=350 (ns: 150_000_000_000 to 350_000_000_000).
        let snapshots = fold_events_into_snapshots(
            events,
            &instrument,
            150_000_000_000,
            350_000_000_000,
        );
        let values: Vec<f64> = snapshots.iter().map(|s| s.net_quantity).collect();
        // First in-window event yields net=2.0 (cumulative); second yields net=6.0.
        // Events before 150s and from 350s onward are excluded; the 4th event
        // (400s) is excluded; the 3rd event (300s) IS in [150, 350).
        assert_eq!(values, vec![2.0, 6.0]);
    }

    #[test]
    fn fold_events_sorts_by_block_time_then_log_index() {
        let instrument = InstrumentId::from("KURU.MONUSDC");
        // Construct out of order: log_index 2 first, then log_index 1, same block.
        let mut later = deposit(100, 3.0, 2);
        let mut earlier = deposit(100, 7.0, 1);
        later.transaction_hash = "0xlater".to_owned();
        earlier.transaction_hash = "0xearlier".to_owned();
        let snapshots =
            fold_events_into_snapshots(vec![later, earlier], &instrument, 0, u64::MAX);
        // After stable sort, log_index 1 (earlier, +7.0) comes before log_index 2 (+3.0).
        let values: Vec<f64> = snapshots.iter().map(|s| s.net_quantity).collect();
        assert_eq!(values, vec![7.0, 10.0]);
    }
}
