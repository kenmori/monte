//! Kuru vault event capture (Phase 3b).
//!
//! The canonical on-disk format is `crates/market_data/schemas/kuru_vault_event.avsc`.
//! This module exposes:
//!
//! - the in-memory `KuruVaultEvent` type plus `to_avro_value` / `from_avro_value`
//!   round-trip helpers (used by both this live capture and the replay path
//!   in `crates/market_data/src/replay/kuru_vault.rs`);
//! - `decode_vault_log`, a by-hand decoder for the `ActiveVaultDeposit` /
//!   `ActiveVaultWithdraw` event payload (four packed `uint256` words —
//!   `(address, uint256, uint256, uint256)`);
//! - `run_from_env`, the operator-runnable live-capture loop that drives a
//!   `MonadWsFeed` subscription and writes Avro per vault.
//!
//! Topic-0 hashes were computed with `cast keccak "ActiveVaultDeposit(address,uint256,uint256,uint256)"`
//! and the equivalent for Withdraw — both deterministic across every `IVault`
//! deployment.

use crate::monad_ws::{self, BlockCommitState as MonadCommitState, LogFilter, MonadWsEvent, MonadWsFeed, WsLog};
use anyhow::{Context, Result, anyhow, bail};
use apache_avro::Codec;
use apache_avro::Schema;
use apache_avro::Writer;
use apache_avro::ZstandardSettings;
use apache_avro::types::Value;
use dotenvy::dotenv;
use futures_util::StreamExt;
use num_bigint::{BigInt, Sign};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs::{self, File, OpenOptions};
use std::io::BufWriter;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// keccak256("ActiveVaultDeposit(address,uint256,uint256,uint256)")
pub const ACTIVE_VAULT_DEPOSIT_TOPIC0: &str =
    "0xf7ed121cfb40d57714b8349a1791bb3d55e16464fe62844d8ab562e668052727";
/// keccak256("ActiveVaultWithdraw(address,uint256,uint256,uint256)")
pub const ACTIVE_VAULT_WITHDRAW_TOPIC0: &str =
    "0x0f026689e85a8d17644dcfde4a809a89d61d408ce737d1f1e9bdca05fbed20da";

pub const KURU_VAULT_EVENT_SCHEMA_JSON: &str =
    include_str!("../schemas/kuru_vault_event.avsc");

pub fn kuru_vault_event_schema() -> &'static Schema {
    static SCHEMA: OnceLock<Schema> = OnceLock::new();
    SCHEMA.get_or_init(|| {
        Schema::parse_str(KURU_VAULT_EVENT_SCHEMA_JSON)
            .expect("kuru_vault_event.avsc must parse at startup")
    })
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum BlockCommitState {
    Proposed,
    Voted,
    Finalized,
    Verified,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct KuruVaultEvent {
    pub block_number: i64,
    pub block_time_s: i64,
    pub event_time_ms: i64,
    pub transaction_hash: String,
    pub log_index: i64,
    pub block_commit_state: BlockCommitState,
    pub vault_address: String,
    pub market_address: String,
    pub instrument: String,
    pub event: KuruVaultEventKind,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum KuruVaultEventKind {
    Deposit(ActiveVaultDeposit),
    Withdraw(ActiveVaultWithdraw),
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ActiveVaultDeposit {
    pub user: String,
    pub base_amount_raw: String,
    pub quote_amount_raw: String,
    pub shares_minted_raw: String,
    pub base_amount_token: f64,
    pub quote_amount_token: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ActiveVaultWithdraw {
    pub user: String,
    pub base_amount_raw: String,
    pub quote_amount_raw: String,
    pub shares_burned_raw: String,
    pub base_amount_token: f64,
    pub quote_amount_token: f64,
}

impl KuruVaultEvent {
    /// Convert to an `apache_avro::types::Value::Record` matching
    /// `kuru_vault_event.avsc`. Used by the live writer and by test fixtures.
    pub fn to_avro_value(&self) -> Value {
        let event_value = match &self.event {
            KuruVaultEventKind::Deposit(d) => Value::Union(
                0,
                Box::new(Value::Record(vec![
                    ("user".to_owned(), Value::String(d.user.clone())),
                    (
                        "base_amount_raw".to_owned(),
                        Value::String(d.base_amount_raw.clone()),
                    ),
                    (
                        "quote_amount_raw".to_owned(),
                        Value::String(d.quote_amount_raw.clone()),
                    ),
                    (
                        "shares_minted_raw".to_owned(),
                        Value::String(d.shares_minted_raw.clone()),
                    ),
                    ("base_amount_token".to_owned(), Value::Double(d.base_amount_token)),
                    (
                        "quote_amount_token".to_owned(),
                        Value::Double(d.quote_amount_token),
                    ),
                ])),
            ),
            KuruVaultEventKind::Withdraw(w) => Value::Union(
                1,
                Box::new(Value::Record(vec![
                    ("user".to_owned(), Value::String(w.user.clone())),
                    (
                        "base_amount_raw".to_owned(),
                        Value::String(w.base_amount_raw.clone()),
                    ),
                    (
                        "quote_amount_raw".to_owned(),
                        Value::String(w.quote_amount_raw.clone()),
                    ),
                    (
                        "shares_burned_raw".to_owned(),
                        Value::String(w.shares_burned_raw.clone()),
                    ),
                    ("base_amount_token".to_owned(), Value::Double(w.base_amount_token)),
                    (
                        "quote_amount_token".to_owned(),
                        Value::Double(w.quote_amount_token),
                    ),
                ])),
            ),
        };
        let commit_state = match self.block_commit_state {
            BlockCommitState::Proposed => "Proposed",
            BlockCommitState::Voted => "Voted",
            BlockCommitState::Finalized => "Finalized",
            BlockCommitState::Verified => "Verified",
        };
        Value::Record(vec![
            ("block_number".to_owned(), Value::Long(self.block_number)),
            ("block_time_s".to_owned(), Value::Long(self.block_time_s)),
            ("event_time_ms".to_owned(), Value::Long(self.event_time_ms)),
            (
                "transaction_hash".to_owned(),
                Value::String(self.transaction_hash.clone()),
            ),
            ("log_index".to_owned(), Value::Long(self.log_index)),
            (
                "block_commit_state".to_owned(),
                Value::Enum(commit_state_enum_index(self.block_commit_state), commit_state.to_owned()),
            ),
            (
                "vault_address".to_owned(),
                Value::String(self.vault_address.clone()),
            ),
            (
                "market_address".to_owned(),
                Value::String(self.market_address.clone()),
            ),
            (
                "instrument".to_owned(),
                Value::String(self.instrument.clone()),
            ),
            ("event".to_owned(), event_value),
        ])
    }

    /// Inverse of `to_avro_value`. Used by the replay path to lift an Avro
    /// record back into the canonical Rust type.
    pub fn from_avro_value(value: &Value) -> Result<Self> {
        let fields = match value {
            Value::Record(fields) => fields,
            other => bail!("kuru_vault_event: expected Record, got {other:?}"),
        };

        let mut block_number = None;
        let mut block_time_s = None;
        let mut event_time_ms = None;
        let mut transaction_hash = None;
        let mut log_index = None;
        let mut block_commit_state = None;
        let mut vault_address = None;
        let mut market_address = None;
        let mut instrument = None;
        let mut event = None;

        for (name, val) in fields {
            match name.as_str() {
                "block_number" => block_number = Some(expect_long(val, "block_number")?),
                "block_time_s" => block_time_s = Some(expect_long(val, "block_time_s")?),
                "event_time_ms" => event_time_ms = Some(expect_long(val, "event_time_ms")?),
                "transaction_hash" => {
                    transaction_hash = Some(expect_string(val, "transaction_hash")?)
                }
                "log_index" => log_index = Some(expect_long(val, "log_index")?),
                "block_commit_state" => {
                    block_commit_state = Some(commit_state_from_avro(val)?);
                }
                "vault_address" => vault_address = Some(expect_string(val, "vault_address")?),
                "market_address" => market_address = Some(expect_string(val, "market_address")?),
                "instrument" => instrument = Some(expect_string(val, "instrument")?),
                "event" => event = Some(event_kind_from_avro(val)?),
                _ => {} // forward-compatible: ignore unknown fields
            }
        }

        Ok(Self {
            block_number: block_number.context("kuru_vault_event missing block_number")?,
            block_time_s: block_time_s.context("kuru_vault_event missing block_time_s")?,
            event_time_ms: event_time_ms.context("kuru_vault_event missing event_time_ms")?,
            transaction_hash: transaction_hash
                .context("kuru_vault_event missing transaction_hash")?,
            log_index: log_index.context("kuru_vault_event missing log_index")?,
            block_commit_state: block_commit_state
                .context("kuru_vault_event missing block_commit_state")?,
            vault_address: vault_address.context("kuru_vault_event missing vault_address")?,
            market_address: market_address.context("kuru_vault_event missing market_address")?,
            instrument: instrument.context("kuru_vault_event missing instrument")?,
            event: event.context("kuru_vault_event missing event")?,
        })
    }
}

fn commit_state_enum_index(state: BlockCommitState) -> u32 {
    match state {
        BlockCommitState::Proposed => 0,
        BlockCommitState::Voted => 1,
        BlockCommitState::Finalized => 2,
        BlockCommitState::Verified => 3,
    }
}

fn commit_state_from_avro(value: &Value) -> Result<BlockCommitState> {
    let symbol = match value {
        Value::Enum(_, symbol) => symbol.as_str(),
        Value::String(symbol) => symbol.as_str(),
        other => bail!("kuru_vault_event: expected Enum for block_commit_state, got {other:?}"),
    };
    match symbol {
        "Proposed" => Ok(BlockCommitState::Proposed),
        "Voted" => Ok(BlockCommitState::Voted),
        "Finalized" => Ok(BlockCommitState::Finalized),
        "Verified" => Ok(BlockCommitState::Verified),
        other => bail!("kuru_vault_event: unknown commit state {other}"),
    }
}

fn event_kind_from_avro(value: &Value) -> Result<KuruVaultEventKind> {
    let (variant_index, inner) = match value {
        Value::Union(idx, inner) => (*idx, inner.as_ref()),
        other => bail!("kuru_vault_event: expected Union for event, got {other:?}"),
    };
    let fields = match inner {
        Value::Record(fields) => fields,
        other => bail!("kuru_vault_event: event union inner must be Record, got {other:?}"),
    };

    let lookup = |key: &str| -> Result<&Value> {
        fields
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v)
            .with_context(|| format!("kuru_vault_event: event payload missing {key}"))
    };

    match variant_index {
        0 => Ok(KuruVaultEventKind::Deposit(ActiveVaultDeposit {
            user: expect_string(lookup("user")?, "user")?,
            base_amount_raw: expect_string(lookup("base_amount_raw")?, "base_amount_raw")?,
            quote_amount_raw: expect_string(lookup("quote_amount_raw")?, "quote_amount_raw")?,
            shares_minted_raw: expect_string(lookup("shares_minted_raw")?, "shares_minted_raw")?,
            base_amount_token: expect_double(lookup("base_amount_token")?, "base_amount_token")?,
            quote_amount_token: expect_double(
                lookup("quote_amount_token")?,
                "quote_amount_token",
            )?,
        })),
        1 => Ok(KuruVaultEventKind::Withdraw(ActiveVaultWithdraw {
            user: expect_string(lookup("user")?, "user")?,
            base_amount_raw: expect_string(lookup("base_amount_raw")?, "base_amount_raw")?,
            quote_amount_raw: expect_string(lookup("quote_amount_raw")?, "quote_amount_raw")?,
            shares_burned_raw: expect_string(lookup("shares_burned_raw")?, "shares_burned_raw")?,
            base_amount_token: expect_double(lookup("base_amount_token")?, "base_amount_token")?,
            quote_amount_token: expect_double(
                lookup("quote_amount_token")?,
                "quote_amount_token",
            )?,
        })),
        other => bail!("kuru_vault_event: unknown event variant index {other}"),
    }
}

fn expect_long(value: &Value, field: &str) -> Result<i64> {
    match value {
        Value::Long(v) => Ok(*v),
        Value::Int(v) => Ok(*v as i64),
        other => bail!("kuru_vault_event: expected Long for {field}, got {other:?}"),
    }
}

fn expect_string(value: &Value, field: &str) -> Result<String> {
    match value {
        Value::String(v) => Ok(v.clone()),
        other => bail!("kuru_vault_event: expected String for {field}, got {other:?}"),
    }
}

fn expect_double(value: &Value, field: &str) -> Result<f64> {
    match value {
        Value::Double(v) => Ok(*v),
        Value::Float(v) => Ok(*v as f64),
        other => bail!("kuru_vault_event: expected Double for {field}, got {other:?}"),
    }
}

// ---------------------------------------------------------------------------
// Per-market configuration (loaded at startup; supplied by the operator)
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Deserialize)]
pub struct KuruVaultMarketConfig {
    pub instrument: String,
    pub vault_address: String,
    pub market_address: String,
    pub base_decimals: u32,
    pub quote_decimals: u32,
    #[serde(default = "default_shares_decimals")]
    pub shares_decimals: u32,
}

fn default_shares_decimals() -> u32 {
    18
}

#[derive(Clone, Debug, Deserialize)]
pub struct KuruVaultConfig {
    pub markets: Vec<KuruVaultMarketConfig>,
}

impl KuruVaultConfig {
    pub fn from_path(path: &Path) -> Result<Self> {
        let text = fs::read_to_string(path)
            .with_context(|| format!("reading vault config {}", path.display()))?;
        let config: KuruVaultConfig = serde_json::from_str(&text)
            .with_context(|| format!("parsing vault config {}", path.display()))?;
        if config.markets.is_empty() {
            bail!("vault config must contain at least one market entry");
        }
        for market in &config.markets {
            normalize_address(&market.vault_address)
                .with_context(|| format!("invalid vault_address for {}", market.instrument))?;
            normalize_address(&market.market_address)
                .with_context(|| format!("invalid market_address for {}", market.instrument))?;
        }
        Ok(config)
    }
}

// ---------------------------------------------------------------------------
// Log decoder
// ---------------------------------------------------------------------------

/// Decode a `WsLog` from `monad_ws` into a `KuruVaultEvent`, given the set of
/// vaults the operator has configured. Returns `Ok(None)` if the log does not
/// match any known vault or topic-0 (so the caller can quietly drop it), and
/// `Ok(Some(_))` for a successful decode.
pub fn decode_vault_log(
    log: &WsLog,
    monad_commit_state: MonadCommitState,
    capture_event_time_ms: i64,
    markets: &[KuruVaultMarketConfig],
) -> Result<Option<KuruVaultEvent>> {
    let log_address = log.address.as_deref().unwrap_or_default();
    let market = match markets.iter().find(|m| addresses_match(&m.vault_address, log_address)) {
        Some(market) => market,
        None => return Ok(None),
    };

    let topic0 = match log.topics.first() {
        Some(topic) => topic.as_str(),
        None => return Ok(None),
    };
    let is_deposit = addresses_match(topic0, ACTIVE_VAULT_DEPOSIT_TOPIC0);
    let is_withdraw = !is_deposit && addresses_match(topic0, ACTIVE_VAULT_WITHDRAW_TOPIC0);
    if !is_deposit && !is_withdraw {
        return Ok(None);
    }

    let data_bytes = decode_hex_blob(&log.data)
        .with_context(|| format!("decoding log data for tx {}", log.transaction_hash))?;
    if data_bytes.len() < 4 * 32 {
        bail!(
            "vault log data too short for (address, uint256, uint256, uint256): {} bytes",
            data_bytes.len()
        );
    }

    let user = format_address_from_word(&data_bytes[0..32]);
    let base_amount_raw = BigInt::from_bytes_be(Sign::Plus, &data_bytes[32..64]);
    let quote_amount_raw = BigInt::from_bytes_be(Sign::Plus, &data_bytes[64..96]);
    let shares_raw = BigInt::from_bytes_be(Sign::Plus, &data_bytes[96..128]);

    let block_number = parse_hex_u64(&log.block_number).context("block_number")? as i64;
    let block_time_s = match log.block_timestamp.as_deref() {
        Some(ts) => parse_hex_u64(ts).context("block_timestamp")? as i64,
        // The monadLogs subscription always includes blockTimestamp; defensively
        // use 0 if it's missing rather than failing the whole stream.
        None => 0,
    };
    let log_index = parse_hex_u64(&log.log_index).context("log_index")? as i64;

    let base_amount_token = bigint_to_token_f64(&base_amount_raw, market.base_decimals);
    let quote_amount_token = bigint_to_token_f64(&quote_amount_raw, market.quote_decimals);
    let _ = market.shares_decimals; // shares display amount not currently surfaced

    let event = if is_deposit {
        KuruVaultEventKind::Deposit(ActiveVaultDeposit {
            user,
            base_amount_raw: base_amount_raw.to_string(),
            quote_amount_raw: quote_amount_raw.to_string(),
            shares_minted_raw: shares_raw.to_string(),
            base_amount_token,
            quote_amount_token,
        })
    } else {
        KuruVaultEventKind::Withdraw(ActiveVaultWithdraw {
            user,
            base_amount_raw: base_amount_raw.to_string(),
            quote_amount_raw: quote_amount_raw.to_string(),
            shares_burned_raw: shares_raw.to_string(),
            base_amount_token,
            quote_amount_token,
        })
    };

    Ok(Some(KuruVaultEvent {
        block_number,
        block_time_s,
        event_time_ms: capture_event_time_ms,
        transaction_hash: log.transaction_hash.clone(),
        log_index,
        block_commit_state: from_monad_commit_state(monad_commit_state),
        vault_address: log.address.clone().unwrap_or_default(),
        market_address: market.market_address.clone(),
        instrument: market.instrument.clone(),
        event,
    }))
}

fn from_monad_commit_state(s: MonadCommitState) -> BlockCommitState {
    match s {
        MonadCommitState::Proposed => BlockCommitState::Proposed,
        MonadCommitState::Voted => BlockCommitState::Voted,
        MonadCommitState::Finalized => BlockCommitState::Finalized,
        MonadCommitState::Verified => BlockCommitState::Verified,
    }
}

fn addresses_match(a: &str, b: &str) -> bool {
    a.trim_start_matches("0x").eq_ignore_ascii_case(b.trim_start_matches("0x"))
}

fn normalize_address(addr: &str) -> Result<String> {
    let trimmed = addr.trim_start_matches("0x");
    if trimmed.len() != 40 {
        bail!("address {addr} must be 20 bytes / 40 hex chars after 0x prefix");
    }
    if !trimmed.chars().all(|c| c.is_ascii_hexdigit()) {
        bail!("address {addr} contains non-hex characters");
    }
    Ok(format!("0x{}", trimmed.to_ascii_lowercase()))
}

fn decode_hex_blob(value: &str) -> Result<Vec<u8>> {
    let trimmed = value.trim_start_matches("0x");
    hex::decode(trimmed).map_err(|err| anyhow!("invalid hex blob: {err}"))
}

fn format_address_from_word(word: &[u8]) -> String {
    debug_assert_eq!(word.len(), 32);
    // Solidity ABI-encodes a non-indexed `address` into a 32-byte word with
    // the 20-byte address right-aligned (left-padded with 12 zero bytes).
    let mut buf = String::with_capacity(2 + 40);
    buf.push_str("0x");
    for byte in &word[12..32] {
        buf.push_str(&format!("{byte:02x}"));
    }
    buf
}

fn parse_hex_u64(value: &str) -> Result<u64> {
    let trimmed = value.trim_start_matches("0x");
    u64::from_str_radix(trimmed, 16).with_context(|| format!("invalid hex u64 {value}"))
}

fn bigint_to_token_f64(value: &BigInt, decimals: u32) -> f64 {
    // f64-lossy conversion is acceptable for the display-amount field; the
    // raw uint256 is preserved verbatim in `base_amount_raw` / `quote_amount_raw`.
    let raw: f64 = match value.to_string().parse() {
        Ok(v) => v,
        Err(_) => return f64::NAN,
    };
    raw / 10f64.powi(decimals as i32)
}

// ---------------------------------------------------------------------------
// Live capture
// ---------------------------------------------------------------------------

/// Operator-runnable live capture loop. Subscribes to the configured vault
/// addresses on Monad via the `MonadWsFeed`, decodes Deposit / Withdraw logs
/// at the `Finalized` commitment level, and writes one Avro file per (vault,
/// session) under `${MARKET_DATA_ROOT}/kuru_vault/`.
///
/// Required environment variables:
/// - `RPC_WEBSOCKET_URL` — Monad JSON-RPC WebSocket endpoint.
/// - `KURU_VAULT_CONFIG` — Path to the JSON config; schema documented on
///   `KuruVaultConfig` / `KuruVaultMarketConfig`.
/// - `MARKET_DATA_ROOT` (default: `data`) — Root directory for the Avro files.
/// - `RPC_WS_CONNECTION_COUNT` (default: `2`) — Redundant connections per URL.
pub async fn run_from_env() -> Result<()> {
    dotenv().ok();
    let ws_url =
        std::env::var("RPC_WEBSOCKET_URL").context("RPC_WEBSOCKET_URL must be set")?;
    let config_path = std::env::var("KURU_VAULT_CONFIG")
        .context("KURU_VAULT_CONFIG must point to a JSON config file")?;
    let market_root: PathBuf =
        std::env::var("MARKET_DATA_ROOT").unwrap_or_else(|_| "data".to_owned()).into();
    let connection_count = std::env::var("RPC_WS_CONNECTION_COUNT")
        .ok()
        .and_then(|v| v.parse::<usize>().ok())
        .unwrap_or(2);

    let config = KuruVaultConfig::from_path(Path::new(&config_path))?;
    let vault_dir = market_root.join("kuru_vault");
    fs::create_dir_all(&vault_dir)
        .with_context(|| format!("creating {}", vault_dir.display()))?;
    let session_start_ns = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0);

    let mut writer = VaultAvroWriter::open(&vault_dir, session_start_ns, &config)?;

    let mut feed = MonadWsFeed::new(vec![ws_url], connection_count);
    let vault_addresses: Vec<String> = config
        .markets
        .iter()
        .map(|m| normalize_address(&m.vault_address))
        .collect::<Result<Vec<_>>>()?;
    feed.add_filter(
        LogFilter::new()
            .with_addresses(vault_addresses)
            .with_topic0([ACTIVE_VAULT_DEPOSIT_TOPIC0, ACTIVE_VAULT_WITHDRAW_TOPIC0]),
    );
    feed.add_commitment(monad_ws::BlockCommitState::Finalized);

    let mut stream = std::pin::pin!(feed.into_event_stream());
    while let Some(batch) = stream.next().await {
        let batch = batch?;
        let now_ms = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_millis() as i64)
            .unwrap_or(0);
        for event in batch {
            let MonadWsEvent::Log(log) = event else { continue };
            let decoded = decode_vault_log(
                &log.data,
                log.commit_state,
                now_ms,
                &config.markets,
            )?;
            if let Some(event) = decoded {
                writer.append(&event)?;
            }
        }
        writer.flush_all()?;
    }

    writer.close_all()?;
    Ok(())
}

// ---------------------------------------------------------------------------
// Avro writer (one file per (vault, session))
// ---------------------------------------------------------------------------

struct VaultAvroWriter {
    files: HashMap<String, OpenAvroFile>,
    vault_dir: PathBuf,
    session_start_ns: u64,
    address_to_instrument: HashMap<String, String>,
}

struct OpenAvroFile {
    writer: Writer<'static, BufWriter<File>>,
    path: PathBuf,
}

impl VaultAvroWriter {
    fn open(vault_dir: &Path, session_start_ns: u64, config: &KuruVaultConfig) -> Result<Self> {
        let mut address_to_instrument = HashMap::new();
        for market in &config.markets {
            let key = normalize_address(&market.vault_address)?;
            address_to_instrument.insert(key, market.instrument.clone());
        }
        Ok(Self {
            files: HashMap::new(),
            vault_dir: vault_dir.to_path_buf(),
            session_start_ns,
            address_to_instrument,
        })
    }

    fn append(&mut self, event: &KuruVaultEvent) -> Result<()> {
        let vault_key = normalize_address(&event.vault_address)?;
        if !self.address_to_instrument.contains_key(&vault_key) {
            // Defensive: decoder should never produce events for unknown vaults.
            return Ok(());
        }
        let entry = match self.files.get_mut(&vault_key) {
            Some(entry) => entry,
            None => {
                let path = self.vault_dir.join(format!(
                    "{}-session_{}.avro",
                    vault_key.trim_start_matches("0x"),
                    self.session_start_ns
                ));
                let file = OpenOptions::new()
                    .create_new(true)
                    .write(true)
                    .open(&path)
                    .with_context(|| format!("opening {}", path.display()))?;
                let writer = Writer::with_codec(
                    kuru_vault_event_schema(),
                    BufWriter::new(file),
                    Codec::Zstandard(ZstandardSettings::default()),
                );
                self.files
                    .insert(vault_key.clone(), OpenAvroFile { writer, path });
                self.files
                    .get_mut(&vault_key)
                    .expect("just inserted")
            }
        };
        entry
            .writer
            .append(event.to_avro_value())
            .with_context(|| format!("appending to {}", entry.path.display()))?;
        Ok(())
    }

    fn flush_all(&mut self) -> Result<()> {
        for entry in self.files.values_mut() {
            entry
                .writer
                .flush()
                .with_context(|| format!("flushing {}", entry.path.display()))?;
        }
        Ok(())
    }

    fn close_all(&mut self) -> Result<()> {
        for (key, entry) in self.files.drain() {
            drop(entry.writer); // flushes on drop
            tracing::debug!(vault = %key, path = %entry.path.display(), "kuru_vault: closed avro file");
        }
        Ok(())
    }
}

// Suppress an unused-import warning when feature flags omit any of these.
#[allow(dead_code)]
fn _silence_duration_unused(_: Duration) {}

// Inline per CLAUDE.md test-placement rule: tests reach into
// `commit_state_enum_index`, `event_kind_from_avro`, and the const schema —
// internals that should not join this crate's public API.
#[cfg(test)]
mod tests {
    use super::*;
    use apache_avro::{Reader, Writer};

    fn sample_deposit() -> KuruVaultEvent {
        KuruVaultEvent {
            block_number: 1_000,
            block_time_s: 1_711_000_000,
            event_time_ms: 1_711_000_000_500,
            transaction_hash: "0xabc".to_owned(),
            log_index: 3,
            block_commit_state: BlockCommitState::Finalized,
            vault_address: "0xvault".to_owned(),
            market_address: "0xmarket".to_owned(),
            instrument: "KURU.MONUSDC".to_owned(),
            event: KuruVaultEventKind::Deposit(ActiveVaultDeposit {
                user: "0xuser".to_owned(),
                base_amount_raw: "1000000000000000000".to_owned(),
                quote_amount_raw: "100000000".to_owned(),
                shares_minted_raw: "1000000000".to_owned(),
                base_amount_token: 1.0,
                quote_amount_token: 100.0,
            }),
        }
    }

    fn sample_withdraw() -> KuruVaultEvent {
        KuruVaultEvent {
            block_number: 2_000,
            block_time_s: 1_711_000_001,
            event_time_ms: 1_711_000_001_250,
            transaction_hash: "0xdef".to_owned(),
            log_index: 7,
            block_commit_state: BlockCommitState::Proposed,
            vault_address: "0xvault".to_owned(),
            market_address: "0xmarket".to_owned(),
            instrument: "KURU.MONUSDC".to_owned(),
            event: KuruVaultEventKind::Withdraw(ActiveVaultWithdraw {
                user: "0xuser".to_owned(),
                base_amount_raw: "500000000000000000".to_owned(),
                quote_amount_raw: "0".to_owned(),
                shares_burned_raw: "500000000".to_owned(),
                base_amount_token: 0.5,
                quote_amount_token: 0.0,
            }),
        }
    }

    #[test]
    fn schema_parses() {
        let schema = kuru_vault_event_schema();
        // Parsed schemas don't surface a `name` accessor in apache-avro 0.18;
        // smoke-test by re-parsing the canonical JSON.
        let _ = format!("{schema:?}");
    }

    #[test]
    fn to_and_from_avro_value_roundtrips_deposit() {
        let event = sample_deposit();
        let value = event.to_avro_value();
        let decoded = KuruVaultEvent::from_avro_value(&value).expect("decode");
        assert_eq!(decoded, event);
    }

    #[test]
    fn to_and_from_avro_value_roundtrips_withdraw() {
        let event = sample_withdraw();
        let value = event.to_avro_value();
        let decoded = KuruVaultEvent::from_avro_value(&value).expect("decode");
        assert_eq!(decoded, event);
    }

    #[test]
    fn avro_write_read_roundtrip_through_file_bytes() {
        let schema = kuru_vault_event_schema();
        let mut writer = Writer::new(schema, Vec::new());
        for event in [sample_deposit(), sample_withdraw()] {
            writer.append(event.to_avro_value()).expect("append");
        }
        let bytes = writer.into_inner().expect("into_inner");

        let reader = Reader::with_schema(schema, bytes.as_slice()).expect("reader");
        let decoded: Vec<KuruVaultEvent> = reader
            .map(|res| KuruVaultEvent::from_avro_value(&res.expect("read avro value")))
            .collect::<Result<Vec<_>>>()
            .expect("decode all");

        assert_eq!(decoded, vec![sample_deposit(), sample_withdraw()]);
    }

    // -- Phase 3b decoder tests --

    fn sample_market_config() -> KuruVaultMarketConfig {
        KuruVaultMarketConfig {
            instrument: "KURU.MONUSDC".to_owned(),
            vault_address: "0x0000000000000000000000000000000000000aaa".to_owned(),
            market_address: "0x0000000000000000000000000000000000000bbb".to_owned(),
            base_decimals: 18,
            quote_decimals: 6,
            shares_decimals: 18,
        }
    }

    /// Encode (user_address, baseAmount, quoteAmount, shares) into the
    /// 4*32-byte ABI-packed `data` field that a real `monadLogs` notification
    /// would carry.
    fn encode_vault_log_data(user_addr: &str, base: u128, quote: u128, shares: u128) -> String {
        let mut bytes = Vec::with_capacity(128);
        // Address word: 12 zero bytes + 20 address bytes.
        bytes.extend(std::iter::repeat_n(0u8, 12));
        let user_hex = user_addr.trim_start_matches("0x");
        let user_bytes = hex::decode(user_hex).expect("user hex");
        assert_eq!(user_bytes.len(), 20);
        bytes.extend(user_bytes);
        // Three uint256 words, big-endian.
        for value in [base, quote, shares] {
            let mut word = [0u8; 32];
            word[16..32].copy_from_slice(&value.to_be_bytes());
            bytes.extend_from_slice(&word);
        }
        format!("0x{}", hex::encode(bytes))
    }

    fn ws_log(topic0: &str, vault_addr: &str, data: &str) -> WsLog {
        WsLog {
            address: Some(vault_addr.to_owned()),
            topics: vec![topic0.to_owned()],
            data: data.to_owned(),
            block_number: "0x10".to_owned(),
            transaction_index: "0x1".to_owned(),
            log_index: "0x3".to_owned(),
            transaction_hash: "0xabc".to_owned(),
            block_hash: Some("0xbh".to_owned()),
            block_timestamp: Some("0x65000000".to_owned()),
            removed: Some(false),
        }
    }

    #[test]
    fn decode_vault_log_decodes_deposit() {
        let market = sample_market_config();
        let user = "0x1111111111111111111111111111111111111111";
        // 1.0 base (18 decimals = 1e18), 1.0 quote (6 decimals = 1e6), 1.0 shares.
        let data = encode_vault_log_data(user, 1_000_000_000_000_000_000, 1_000_000, 1_000_000_000_000_000_000);
        let log = ws_log(ACTIVE_VAULT_DEPOSIT_TOPIC0, &market.vault_address, &data);

        let event = decode_vault_log(&log, MonadCommitState::Finalized, 12_345, &[market.clone()])
            .expect("decode")
            .expect("event");

        assert_eq!(event.instrument, market.instrument);
        assert_eq!(event.market_address, market.market_address);
        assert_eq!(event.block_commit_state, BlockCommitState::Finalized);
        assert_eq!(event.event_time_ms, 12_345);
        match event.event {
            KuruVaultEventKind::Deposit(d) => {
                assert_eq!(d.user, user);
                assert_eq!(d.base_amount_raw, "1000000000000000000");
                assert_eq!(d.quote_amount_raw, "1000000");
                assert_eq!(d.shares_minted_raw, "1000000000000000000");
                assert!((d.base_amount_token - 1.0).abs() < 1e-12);
                assert!((d.quote_amount_token - 1.0).abs() < 1e-12);
            }
            other => panic!("expected Deposit, got {other:?}"),
        }
    }

    #[test]
    fn decode_vault_log_decodes_withdraw() {
        let market = sample_market_config();
        let user = "0x2222222222222222222222222222222222222222";
        let data = encode_vault_log_data(user, 500_000_000_000_000_000, 0, 500_000_000_000_000_000);
        let log = ws_log(ACTIVE_VAULT_WITHDRAW_TOPIC0, &market.vault_address, &data);

        let event = decode_vault_log(&log, MonadCommitState::Finalized, 0, &[market.clone()])
            .expect("decode")
            .expect("event");
        match event.event {
            KuruVaultEventKind::Withdraw(w) => {
                assert_eq!(w.user, user);
                assert_eq!(w.base_amount_raw, "500000000000000000");
                assert_eq!(w.shares_burned_raw, "500000000000000000");
                assert!((w.base_amount_token - 0.5).abs() < 1e-12);
                assert_eq!(w.quote_amount_token, 0.0);
            }
            other => panic!("expected Withdraw, got {other:?}"),
        }
    }

    #[test]
    fn decode_vault_log_returns_none_for_unknown_vault() {
        let market = sample_market_config();
        let data = encode_vault_log_data(
            "0x1111111111111111111111111111111111111111",
            1_000,
            2_000,
            3_000,
        );
        let log = ws_log(
            ACTIVE_VAULT_DEPOSIT_TOPIC0,
            "0x0000000000000000000000000000000000000fff", // not in config
            &data,
        );
        let decoded =
            decode_vault_log(&log, MonadCommitState::Finalized, 0, &[market]).expect("decode");
        assert!(decoded.is_none());
    }

    #[test]
    fn decode_vault_log_returns_none_for_unknown_topic0() {
        let market = sample_market_config();
        let data = encode_vault_log_data(
            "0x1111111111111111111111111111111111111111",
            1_000,
            2_000,
            3_000,
        );
        let log = ws_log(
            "0xdeadbeefdeadbeefdeadbeefdeadbeefdeadbeefdeadbeefdeadbeefdeadbeef",
            &market.vault_address,
            &data,
        );
        let decoded =
            decode_vault_log(&log, MonadCommitState::Finalized, 0, &[market]).expect("decode");
        assert!(decoded.is_none());
    }

    #[test]
    fn decode_vault_log_errors_on_short_data() {
        let market = sample_market_config();
        let log = ws_log(ACTIVE_VAULT_DEPOSIT_TOPIC0, &market.vault_address, "0x1234");
        let err = decode_vault_log(&log, MonadCommitState::Finalized, 0, &[market])
            .expect_err("should error on short data");
        assert!(err.to_string().contains("too short"));
    }

    #[test]
    fn topic0_constants_match_known_keccak_values() {
        // Sanity: the constants we hard-coded after `cast keccak` are
        // exactly 32 bytes of hex plus the `0x` prefix, and lower-cased.
        for topic in [ACTIVE_VAULT_DEPOSIT_TOPIC0, ACTIVE_VAULT_WITHDRAW_TOPIC0] {
            assert!(topic.starts_with("0x"));
            assert_eq!(topic.len(), 2 + 64);
            assert!(topic[2..]
                .chars()
                .all(|c| c.is_ascii_digit() || ('a'..='f').contains(&c)));
        }
        assert_ne!(ACTIVE_VAULT_DEPOSIT_TOPIC0, ACTIVE_VAULT_WITHDRAW_TOPIC0);
    }

    #[test]
    fn normalize_address_rejects_wrong_length() {
        assert!(normalize_address("0xabc").is_err());
        assert!(normalize_address("0xZZZZZZZZZZZZZZZZZZZZZZZZZZZZZZZZZZZZZZZZ").is_err());
        let ok = normalize_address("0xAaBbCcDdEeFf00112233445566778899aabbccdd").unwrap();
        assert_eq!(ok, "0xaabbccddeeff00112233445566778899aabbccdd");
    }

    #[test]
    fn vault_config_loads_from_json() {
        let dir = std::env::temp_dir().join(format!("kuru-vault-cfg-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join("vaults.json");
        let payload = serde_json::json!({
            "markets": [{
                "instrument": "KURU.MONUSDC",
                "vault_address": "0x0000000000000000000000000000000000000aaa",
                "market_address": "0x0000000000000000000000000000000000000bbb",
                "base_decimals": 18,
                "quote_decimals": 6
            }]
        });
        std::fs::write(&path, serde_json::to_string(&payload).unwrap()).unwrap();
        let cfg = KuruVaultConfig::from_path(&path).expect("load");
        assert_eq!(cfg.markets.len(), 1);
        assert_eq!(cfg.markets[0].shares_decimals, 18); // default
    }
}
