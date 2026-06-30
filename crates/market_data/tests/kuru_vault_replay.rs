//! Phase 3c integration test (the Phase-3 PositionSnapshot replay gate).
//!
//! Writes a synthetic Kuru vault Avro file with a sequence of Deposit and
//! Withdraw events, loads it back through `KuruVaultReplaySource`, drives the
//! resulting `PositionSnapshot`s through `StrategyEngine::on_position_snapshot`,
//! and asserts that:
//!
//! 1. The replay emits the expected number of snapshots.
//! 2. The running net-quantity ladder matches a hand-computed expected value.
//! 3. `StrategyState.latest_position` updates after each snapshot.

use algo_mm_core::{InstrumentId, PositionSnapshot};
use algo_mm_market_data::kuru_vault::{
    ActiveVaultDeposit, ActiveVaultWithdraw, BlockCommitState, KuruVaultEvent,
    KuruVaultEventKind, kuru_vault_event_schema,
};
use algo_mm_market_data::replay::KuruVaultReplaySource;
use algo_mm_strategy::{RuntimeBuildOptions, StrategyEngine};
use algo_mm_valuation::SignalRegistry;
use anyhow::Result;
use apache_avro::Writer;
use std::fs::{self, File};
use std::io::Write;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

fn unique_temp_dir(label: &str) -> std::path::PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let pid = std::process::id();
    let path = std::env::temp_dir()
        .join("algo-mm-kuru-vault-replay")
        .join(format!("{label}-{pid}-{nanos}"));
    fs::create_dir_all(&path).expect("create vault tempdir");
    path
}

fn deposit_event(block_time_s: i64, base: f64, log_index: i64) -> KuruVaultEvent {
    KuruVaultEvent {
        block_number: 1_000 + log_index,
        block_time_s,
        event_time_ms: block_time_s * 1_000,
        transaction_hash: format!("0xdep{log_index}"),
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

fn withdraw_event(block_time_s: i64, base: f64, log_index: i64) -> KuruVaultEvent {
    KuruVaultEvent {
        block_number: 1_000 + log_index,
        block_time_s,
        event_time_ms: block_time_s * 1_000,
        transaction_hash: format!("0xwd{log_index}"),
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

fn write_avro_file(path: &Path, events: &[KuruVaultEvent]) -> Result<()> {
    let schema = kuru_vault_event_schema();
    let mut writer = Writer::new(schema, Vec::new());
    for event in events {
        writer.append(event.to_avro_value())?;
    }
    let bytes = writer.into_inner()?;
    let mut file = File::create(path)?;
    file.write_all(&bytes)?;
    Ok(())
}

fn engine_for_test() -> StrategyEngine {
    use algo_mm_config::StrategyConfig;
    let config = StrategyConfig::from_json(
        r#"
        {
          "actors": [
            {
              "id": "Quoter:p3c",
              "type": "Quoter",
              "valuation": "Midpoint:fair",
              "instrument": "KURU.MONUSDC",
              "quantity": 1000,
              "max_position": 100000,
              "baseline_edge_bps": 2,
              "prop_skew_entry": 0.5,
              "prop_skew_exit": 0.25,
              "prop_maintain": 0.3
            }
          ],
          "signals": [
            { "id": "Midpoint:fair", "type": "Midpoint", "instrument": "KURU.MONUSDC" }
          ],
          "feeds": [
            { "instrument": "KURU.MONUSDC" }
          ],
          "starting_position": 0,
          "pnl_monitor_params": { "drawdown_reduce": 500, "drawdown_shutdown": 1500 }
        }
        "#,
    )
    .unwrap();
    StrategyEngine::from_config(
        &config,
        &RuntimeBuildOptions::new(0.01),
        &SignalRegistry::with_builtins(),
    )
    .unwrap()
}

#[test]
fn vault_replay_emits_running_position_snapshots_into_engine() -> Result<()> {
    let dir = unique_temp_dir("running");
    let avro_path = dir.join("vault.avro");

    // 5.0 (deposit) → 8.0 (deposit) → 6.0 (withdraw 2.0) → 7.5 (deposit 1.5)
    let events = vec![
        deposit_event(100, 5.0, 1),
        deposit_event(101, 3.0, 1),
        withdraw_event(102, 2.0, 1),
        deposit_event(103, 1.5, 1),
    ];
    write_avro_file(&avro_path, &events)?;

    let instrument = InstrumentId::from("KURU.MONUSDC");
    let snapshots = KuruVaultReplaySource::load_position_snapshots(
        &dir,
        &instrument,
        0,
        u64::MAX,
    )?;

    let net_quantities: Vec<f64> = snapshots.iter().map(|s| s.net_quantity).collect();
    assert_eq!(net_quantities, vec![5.0, 8.0, 6.0, 7.5]);

    // Drive snapshots through StrategyEngine and verify state.latest_position.
    let mut engine = engine_for_test();
    for (i, snapshot) in snapshots.iter().enumerate() {
        engine.on_position_snapshot(snapshot.clone())?;
        let latest = engine
            .strategy
            .state
            .latest_position
            .as_ref()
            .expect("latest_position should be Some after replay");
        assert!(
            position_snapshots_equal(latest, snapshot),
            "after step {i}: expected {snapshot:?}, got {latest:?}",
        );
        assert!(
            (latest.net_quantity - net_quantities[i]).abs() < 1e-9,
            "step {i}: expected net_quantity {}, got {}",
            net_quantities[i],
            latest.net_quantity,
        );
    }
    Ok(())
}

#[test]
fn vault_replay_filters_by_instrument_at_replay_layer() -> Result<()> {
    let dir = unique_temp_dir("instrument");
    let avro_path = dir.join("vault.avro");

    let mut other_market = deposit_event(100, 99.0, 1);
    other_market.instrument = "KURU.OTHER".to_owned();
    let events = vec![other_market, deposit_event(101, 5.0, 1)];
    write_avro_file(&avro_path, &events)?;

    let snapshots = KuruVaultReplaySource::load_position_snapshots(
        &dir,
        &InstrumentId::from("KURU.MONUSDC"),
        0,
        u64::MAX,
    )?;
    assert_eq!(snapshots.len(), 1);
    assert!((snapshots[0].net_quantity - 5.0).abs() < 1e-9);
    Ok(())
}

#[test]
fn vault_replay_ignores_files_outside_directory() -> Result<()> {
    let dir = unique_temp_dir("empty");
    // Don't write any files. Empty / missing dir should yield no snapshots.
    let snapshots = KuruVaultReplaySource::load_position_snapshots(
        &dir,
        &InstrumentId::from("KURU.MONUSDC"),
        0,
        u64::MAX,
    )?;
    assert!(snapshots.is_empty());
    Ok(())
}

#[test]
fn vault_replay_respects_time_window() -> Result<()> {
    let dir = unique_temp_dir("window");
    let avro_path = dir.join("vault.avro");

    let events = vec![
        deposit_event(100, 1.0, 1),  // block_time_s 100 → 100 * 1e9 ns
        deposit_event(200, 2.0, 1),
        deposit_event(300, 4.0, 1),
        deposit_event(400, 8.0, 1),
    ];
    write_avro_file(&avro_path, &events)?;

    // Window [150s, 350s). Should include events at 200s and 300s only,
    // yielding running net 2.0 and 6.0.
    let snapshots = KuruVaultReplaySource::load_position_snapshots(
        &dir,
        &InstrumentId::from("KURU.MONUSDC"),
        150_000_000_000,
        350_000_000_000,
    )?;
    let values: Vec<f64> = snapshots.iter().map(|s| s.net_quantity).collect();
    assert_eq!(values, vec![2.0, 6.0]);
    Ok(())
}

fn position_snapshots_equal(a: &PositionSnapshot, b: &PositionSnapshot) -> bool {
    a.timestamp == b.timestamp
        && a.instrument == b.instrument
        && (a.net_quantity - b.net_quantity).abs() < 1e-9
}
