# Phase 0.5 — Kuru adapter gap analysis

Feeder doc for Phase 5 (`LiveHarness` wrapping `KuruExecutionVenue`). Produced from a read-only inventory of:

- algo-trading: `crates/venues/src/kuru/mod.rs` (1674 lines, single file, 16 tests + `FakeKuruClient` mock).
- kuru-mm-rust:
  - `src/lib/execution/src/kuru_quote_executor.rs` (1554 lines) — the production executor.
  - `src/lib/txn-manager/src/lib.rs` (2067 lines) + `gas_manager.rs` (207 lines) — RBF + gas + tx tracking.
  - `src/lib/operator/src/lib.rs` — nonce + gas-balance state.
  - `src/lib/common/src/types.rs` (`QuoteState`, `InflightQuotes`) — per-nonce sibling tracking.
  - `src/lib/kuru/src/` — `sol!` contract bindings, vault accessors.
  - `src/main/tx-replacement/` — experimental gas-auction benchmark, **not production code** (skipped).

## 1. The architectural delta — most important finding

The two implementations sit at different abstraction layers. This is the single decision Phase 5 turns on.

**algo-trading's `KuruExecutionVenue`** (and the surrounding `crates/execution` framework) is **per-order**:

```rust
pub trait KuruExecutionClient {
    fn submit_limit(&mut self, req: KuruLimitOrderRequest) -> Result<(), KuruClientError>;
    fn submit_ioc(&mut self, req: KuruIocOrderRequest) -> Result<(), KuruClientError>;
    fn cancel_order(&mut self, req: KuruCancelOrderRequest) -> Result<(), KuruClientError>;
    fn poll_events(&mut self) -> Vec<KuruOrderEvent>;
}
```
One method call → one order intent. The strategy emits N individual `SubmitOrderRequest`s per quote cycle.

**kuru-mm-rust's `KuruQuoteExecutor::execute_quote_intent(KuruQuoteIntent)`** is **per-ladder atomic**: it accepts an entire bid/ask ladder, encodes the whole thing as one `cancelAllAndReplace` calldata blob, and submits **one EIP-2930 transaction** for the whole quote cycle. Per-order semantics do not exist at the chain layer for Kuru — the contract's atomic primitive is "wipe my book and post this ladder."

Consequences:
- **Nonce, RBF, gas estimation, mempool tracking all happen at the per-cycle level**, not per-order. There is one tx in flight per quote cycle, identified by its nonce.
- The production `gas_upper` formula bills gas as a function of total order count in the ladder, not per individual order.
- `Replace-by-fee` triggers when the strategy wants to update its ladder before the previous cycle's tx confirmed — same target_block, higher gas, new tx replaces old one.
- Cancellation of an individual order is not a primitive — you cancel by submitting a smaller ladder.

**Phase 5 must reconcile this.** Three options, ordered by complexity:

| Option | Approach | Cost | Behaviour fidelity to production |
|---|---|---|---|
| **A. Batch-on-tick** | Keep per-order trait; live impl buffers all submit/cancel calls within a tick window and emits one `cancelAllAndReplace` tx | Low-medium (trait stays; buffering inside impl) | **Lossy** — strategy can't cleanly express "this ladder, atomically." Tick boundary becomes load-bearing. |
| **B. Per-ladder trait** | Extend `KuruExecutionClient` with `submit_quote_ladder(ladder) -> Result<()>`; engine emits `OrderIntent::QuoteLadder` from a multi-level quoter actor | Medium (trait change + quoter actor change) | **High** — matches production semantics 1:1. Engine still per-instrument; actor emits the ladder. |
| **C. Dual interface** | Both A and B available; live Kuru impl uses ladder path, simulator/backtest uses per-order path | High (two paths to maintain) | High (live), but adds drift risk and a parity-test maintenance burden |

**Recommendation: Option B**, deferred decision until immediately before Phase 5. Reasoning is in §5 below — short version is that the multi-level quoter (Phase 10) was always going to demand ladder semantics anyway, and Option A makes the backtest-vs-live parity test (the migration's cornerstone gate) materially harder to satisfy.

## 2. Covered — what algo-trading already has

These are usable as-is or with minor extension. Don't reinvent.

| Capability | Where (algo-trading) | Notes |
|---|---|---|
| `KuruMarket` config (instrument, market_address, symbol) | `kuru/mod.rs:18–47` | Mirrors production's `KuruExecutionConfig`'s identity fields. |
| Submit/Cancel request validation | `kuru/mod.rs:952–1040` | `to_kuru_limit_order` / `to_kuru_ioc_order` / `to_kuru_cancel_order` — instrument check, finite/positive numeric guards. |
| Side-aware quote/base size conversion for IOC | `kuru/mod.rs:981–1016` | Buy: size = price×qty (quote); Sell: size = qty (base). Matches Kuru ABI. |
| `KuruOrderEvent` → `OrderEvent` normalization | `kuru/mod.rs:492–555` | Already maps every variant (Accepted/Rejected/CancelAccepted/CancelRejected/Filled/Expired). |
| Event batching via `pending_events: VecDeque` | `kuru/mod.rs:876–916` | `poll()` drains a backing queue; matches the production "drain on next event tick" pattern. |
| REST + WS market data clients | `kuru/mod.rs:754–874` | `KuruHttpMarketDataClient`, `KuruWebSocketMarketDataStream`, depth snapshot/update parsing. Production has the equivalents elsewhere; algo-trading's are cleaner. |
| Depth update validation (event_type + symbol) | `kuru/mod.rs:1061–1092` | Production parses but doesn't enforce these as strictly. |
| Test scaffolding via `FakeKuruClient` | `kuru/mod.rs:1219–1258` | The mock is the de-facto trait contract; backtest's `SimulatedVenue` (Phase 4) can use the same shape. |
| `ExecutionVenue` trait surface | `crates/execution/src/lib.rs` | Engine consumes via this; only thing missing is the safety/health methods (`VenueExecutionAdapter`, added in Phase 0). |

## 3. Stubbed — exists as a seam, no production implementation

These are deliberate seams in algo-trading. Phase 5 needs to provide concrete impls behind them.

| Seam | Trait/Type | What it stands in for | Who fills it in Phase 5 |
|---|---|---|---|
| Chain interaction | `KuruExecutionClient` trait (`kuru/mod.rs:740–745`) | The live executor that talks to Monad | A new `KuruLiveClient` impl that wraps the ported `TxnManager` + `OperatorState` + `RpcExecutor` |
| Venue-level safety | `VenueExecutionAdapter` trait (`crates/execution/src/lib.rs`, added Phase 0) | `cancel_all`, `reconcile`, `poll_health` | Implementing it on `KuruExecutionVenue<KuruLiveClient>` |
| Event sourcing | `KuruExecutionVenue::pending_events` | Order/fill events coming back from chain | `KuruLiveClient` drains the production `MonadWsEvents::Log` decoded stream into `KuruOrderEvent`s |
| Position source | `PositionSnapshot` (stub in `core/src/lib.rs`, added Phase 0) | Vault posted+resting balances | Phase 3's Monad WS feed (vault deltas) — separate work, not part of Phase 5's executor port |

## 4. Missing — entirely absent from algo-trading, must be ported

These have no algo-trading equivalent. Every one is load-bearing for live operation. **All numbers below are from production code and must be ported verbatim unless explicitly reconsidered.**

### 4.1 Transaction submission machinery

| Capability | Production source | Notes for port |
|---|---|---|
| Alloy `Provider` integration | `KuruExecutionResources` (`kuru_quote_executor.rs:50–56`) | HTTP-only providers, pool of broadcasters. No WS used for submission. |
| Multi-broadcaster fan-out | `RpcExecutor::broadcast_tx` (`rpc_executor.rs`) | Parallel `send_raw_transaction` to N providers, first-success semantics. Bring `RpcExecutor` over largely intact. |
| EIP-2930 tx construction + access list | `TxnManager::construct_tx` (`txn-manager/src/lib.rs:1531–1560`) | **Known fragility** at `:1344` — access list construction `.unwrap()`s on failure. **Fix during port** to return a `Result`. |
| Tx signing | `TxnManager::sign_tx` (`:1758–1771`) | `alloy::signers::local::PrivateKeySigner::sign_transaction` + `EIP-2718` envelope encoding. |
| Receipt polling | `RpcExecutor` (250ms poll interval, 2s overall timeout, `rpc_executor.rs:207`+) | If no receipt by timeout → emit `RpcExecutorEvent::ConfirmationTimeout`. |

### 4.2 Nonce management — `OperatorState`

| Capability | Production source | Port constant |
|---|---|---|
| Canonical nonce store | `OperatorState.nonce: u64` (`operator/src/lib.rs:20`) | `Arc<RwLock<OperatorState>>` — keep the lock model. |
| Initial fetch | `OperatorState::new` (`operator/src/lib.rs:36–50`) | `provider.get_transaction_count(address)` at startup. |
| Monotonic ratchet | `mark_nonce_consumed` (`operator/src/lib.rs:66–71`) | `if self.nonce < consumed + 1 { self.nonce = consumed + 1 }` — saturating, never decreases. |
| Force resync from chain | `sync_nonce` (`operator/src/lib.rs:73`) | Called on broadcast-nonce-too-low and on idle 5s heartbeat. |
| Idle resync timer | `IDLE_NONCE_SYNC_INTERVAL` (`kuru_quote_executor.rs:115`) | **5 seconds** between idle resyncs. |
| Nonce-sync RPC timeout | `NONCE_RESET_TIMEOUT` (`kuru_quote_executor.rs:111`) | **120 ms** — short, because it's a critical-path guard. |
| Timeout-warning rate-limit | `NONCE_SYNC_TIMEOUT_WARN_INTERVAL` (`kuru_quote_executor.rs:116`) | **5 seconds** — suppresses log spam on persistent RPC issues. |
| Multi-tx-per-nonce gap recovery | `QuoteState.nonce_to_inflight_quotes: HashMap<u64, Vec<InflightQuotes>>` (`common/types.rs:258–277`) | Sibling tracking — required for RBF where the same nonce sees multiple tx hashes. |

### 4.3 Replace-by-fee — `TxnManager::should_send_replacement_tx`

This is the highest-risk piece to port. The math is small but the corner cases are real. Port verbatim.

| Behaviour | Production source | Constant |
|---|---|---|
| Trigger | Same `target_block` as inflight quote, proposed gas_price ≤ inflight gas_price | `txn-manager/src/lib.rs:733–796` |
| Bump amount | **+1 wei** (saturating add) | `:757` |
| Hard cap on bumped price | `RiskManager::cap_gas_price` (per-chain max, ~500 gwei) | `:757` (call) + `risk-manager` crate |
| Replacement-vs-original cap | New gas price > **2× original** ⇒ skip RBF | `:764–767` |
| No-progress guard | If RiskManager cap prevents the +1 wei bump from raising the price at all ⇒ skip RBF | `:760–761` |
| Across-block behavior | Different `target_block` ⇒ don't replace, submit fresh | `:771–774` |

### 4.4 Gas estimation — `gas_upper` piecewise formula

Live values from `txn-manager/src/lib.rs`. The test at `:1972–1999` documents 9 expected gas-limit values. Port the function exactly.

| Constant | Value | Line |
|---|---|---|
| `BASE_GAS_LIMIT` | `100_000` | `:626` |
| `GAS_PER_ORDER` | `150_000` | `:627` |
| `SAFETY_BUFFER_PERCENT` | `115` (15% buffer) | `:628` |
| `MAX_GAS_LIMIT` | `10_000_000` | `:629` |
| `MIN_GAS_LIMIT` | `50_000` | `:630` |
| `base_gas_price_kuru` fallback | `104_000_000_000` wei (104 gwei) | `:209` |
| Gas estimation timeout (single eth_estimateGas mode) | `for_gas_estimation` flag returns `10_000_000` upfront | `:633` |
| Cancel-all gas formula | `100_000 + (level_count × 150_000)`, then ×1.15 buffer | `:637–639` |
| `gas_upper` piecewise (T = total trades / quotes in ladder) | T=0: 280k×level_count; T=1: 395k; T=2: 480k; T=3: 632.5k; T=4: 785k; T=5: 870k; T=6: 955k; T>6: 955k + 85k×(T−6) | `:124–149`, test at `:1972–1999` |
| Backrun tx gas bump | `100_000` if backrunner appended | `:1506` |

Gas price (separate from limit) is computed dynamically from arbitrage profit:

| Behaviour | Production source |
|---|---|
| Profit bid fraction | `bid_fraction` (config, e.g. 0.5) `:579–588` |
| Profit bid cap | `bid_cap_usd` (config, e.g. $100) `:603–606` |
| Taker fee deduction | configured taker_fee_bps `:595–601` |
| Referral fee deduction | hardcoded **1.6 bps** `:595–601` |
| Adjustable gas buffer | `gas_buffer: AtomicU64` `:226` |
| Adjustable gas price buffer | `gas_price_buffer: AtomicU64` `:227` |
| Take-side extra buffer | `take_gas_buffer` (cfg, default 0) `:228` |
| Background gas-price polling | `spawn_gas_price_tracking_task` every **5 s** | `gas_manager.rs:182–207` |

### 4.5 Inflight tx tracking — `QuoteState`

| Capability | Production source | Port note |
|---|---|---|
| `tx_hash → nonce` map | `QuoteState.tx_hash_to_nonce: HashMap<TxHash, u64>` (`common/types.rs:258`) | Required to map "tx confirmed" → "advance nonce." |
| `nonce → Vec<InflightQuotes>` | `QuoteState.nonce_to_inflight_quotes` (`common/types.rs:258`) | Per-nonce sibling list. Cleared on finalization. |
| `latest_inflight_quotes` | `QuoteState.latest_inflight_quotes: Option<InflightQuotes>` (`common/types.rs:258`) | Single "most recently broadcast" pointer for RBF decisions. |
| `active_quotes` | `QuoteState.active_quotes: Option<InflightQuotes>` (`common/types.rs:258`) | Last confirmed-on-chain quote, used as the engine's view of "what's on the book." |
| Confirmation timeout circuit-breaker | `consecutive_confirmation_timeouts >= 5` → `quote_state.clear()` + `sync_nonce_from_chain` + `cancel_all` | `kuru_quote_executor.rs:586–600` |
| Recent-tx-hash LRU cache | `recent_tx_hashes: HashSet<TxHash>` + `recent_tx_hash_order: VecDeque<TxHash>`, **8192** entries | `kuru_quote_executor.rs:93, 117` |
| Finalized-balance-log dedup | `processed_finalized_balance_logs: HashSet<(TxHash, u64)>`, **4096** entries | `kuru_quote_executor.rs:96, 118` |
| Active commit state | `BlockCommitState::Proposed` vs `Finalized` (chooses when nonce is consumed) | `kuru_quote_executor.rs:40–48` |

### 4.6 Onchain event decoding — `sol!` bindings

| Capability | Production source | Port note |
|---|---|---|
| `IOrderBook` event ABI bindings | `sol! { contract IOrderBook { event OrderCreated, OrderCanceled, Trade } }` (`kuru/src/orderbook_contract.rs:8–68`) | Required to decode WS logs into `KuruOrderEvent`s. Port the `sol!` block verbatim. |
| `IVault` getter ABI | `IVault::getPostedBalances`, `IVault::getRestingBalances` (`kuru/src/vault.rs:75, 82`) | Used to seed `PositionSnapshot` at startup and on reconcile. |
| `IOrderBook::getMarketParams` | called in `KuruQuoteExecutor::initialize` (`:160`) | Yields price_precision, size_precision, tick_size, min/max size, taker/maker fees. **Must be called on startup to populate `KuruMarket`-equivalent config.** |

### 4.7 Optional / configurable

| Capability | Production source | Port priority |
|---|---|---|
| FastLane relay wrapping (MEV-protected submission) | `TxnManager::wrap_quote_tx_for_fastlane_relay` (`:293`) and config flags | **Defer to post-MVP** — needed for parity with prod but not blocking for shadow mode. Keep the seam (a boolean wrap step) so it can be turned on later. |
| Gas-balance refresh background task | `refresh_operator_gas_balance` every 30 s, timeout 250 ms | `kuru_quote_executor.rs:112, 113, 265` |
| InfluxDB telemetry | `monitoring` + `influxdb2` deps inside `RpcExecutor` | Replace with algo-trading's `PostTradeSink` in Phase 10. Drop from Phase 5 port. |

## 5. Why Option B (per-ladder trait) is the right call

Three reasons:

1. **Production semantics are atomic-ladder. The simulator (Phase 4) must reproduce that.** If algo-trading retains the per-order trait, the simulator has to decide on its own when to "flush" buffered orders into a synthetic ladder snapshot. That's a fidelity gap the parity test (live journal ↔ backtest replay) will surface immediately. Option B makes the snapshot point explicit and identical across modes.

2. **The multi-level quoter (Phase 10) needs ladder semantics anyway.** Today's `MultiVenueConstantEdgeQuoter` is single-level, but the migration plan §"Phased work order" Phase 10 calls for porting `MultiVenueQuoter` which emits multi-level ladders. If Phase 5 chooses Option A, Phase 10 must either invent ladder semantics on top of per-order or break the abstraction late. Phase 5 doing it once is cheaper.

3. **`OrderIntent::QuoteLadder` is a small surface area.** It's a struct containing `Vec<(price, base_qty)>` per side, plus an optional `replace_existing: bool`. The actor model handles this cleanly — one quoter actor emits one `QuoteLadder` per cycle.

The cost: extending `KuruExecutionClient`, adding a `OrderIntent::QuoteLadder` variant, and writing the `KuruExecutionVenue::submit` dispatch (per-order intents → "build a synthetic single-order ladder" for tests / simulator; per-ladder intents → "pass straight through"). The per-order path stays for tests and for any future single-order venue.

## 6. Recommended Phase 5 scope

Given the gap analysis, Phase 5 should be split into substages so each is independently verifiable:

| Stage | Scope | Verifies |
|---|---|---|
| **5a** | Port `OperatorState` + RPC `Provider` setup; verify `get_transaction_count` and `get_balance` against Monad RPC | Nonce + gas balance bootstrap works |
| **5b** | Port `IOrderBook` / `IVault` `sol!` bindings + decoders; route `MonadWsEvent::Log` → `KuruOrderEvent` | Event decoding identical to production (compare on recorded logs) |
| **5c** | Port `TxnManager` core (gas estimation, EIP-2930 construction, signing); skip RBF and FastLane | Submit a single tx end-to-end (testnet) |
| **5d** | Port `QuoteState` + RBF (`should_send_replacement_tx`) + confirmation-timeout circuit breaker | RBF and recovery behave like production on stuck-tx scenarios |
| **5e** | Wire `KuruLiveClient: KuruExecutionClient` + extend trait with `submit_quote_ladder` (Option B) | `KuruExecutionVenue<KuruLiveClient>` passes all existing kuru/mod.rs tests + new ladder tests |
| **5f** | Implement `VenueExecutionAdapter for KuruExecutionVenue` — `cancel_all`, `reconcile` (vault rebal + open orders REST), `poll_health` | Phase 0 trait now backed by a real adapter; safety helpers (Phase 6) can build on top |
| **5g** | LiveHarness integration + journal writer + parity-replay CI test | The cornerstone gate from migration plan §Verification (a) |

Stages 5a–5d can be code-only, no harness wiring. 5e–5g are integration.

## 7. Hard-to-recreate constants — port verbatim

Single reference list. All from kuru-mm-rust. Any future change must be deliberate.

```
NONCE_RESET_TIMEOUT                     120 ms
GAS_BALANCE_REFRESH_TIMEOUT             250 ms
GAS_BALANCE_REFRESH_INTERVAL             30 s
IDLE_NONCE_SYNC_INTERVAL                  5 s
NONCE_SYNC_TIMEOUT_WARN_INTERVAL          5 s
RECENT_TX_HASH_CACHE_SIZE              8192
FINALIZED_BALANCE_LOG_CACHE_SIZE       4096

BASE_GAS_LIMIT                       100_000
GAS_PER_ORDER                        150_000
SAFETY_BUFFER_PERCENT                    115   (i.e. ×1.15)
MAX_GAS_LIMIT                     10_000_000
MIN_GAS_LIMIT                         50_000
FALLBACK_BASE_GAS_PRICE      104_000_000_000   wei (104 gwei)
BACKRUN_TX_GAS_BUMP                  100_000
FASTLANE_TARGET_BLOCK_BUFFER               5   blocks

RBF_BUMP_WEI                              +1
RBF_REPLACEMENT_CAP                       2×   (vs original)
CONFIRMATION_TIMEOUT_CIRCUIT_BREAKER       5   consecutive timeouts

REFERRAL_FEE                            1.6   bps (hardcoded)

BROADCAST_RPC_TIMEOUT                   500   ms
RECEIPT_POLL_INTERVAL                   250   ms
RECEIPT_POLL_OVERALL_TIMEOUT           2000   ms

GAS_PRICE_TRACK_INTERVAL                  5   s
```

## 8. Known fragilities flagged for fix during port

Don't reproduce these as-is — fix while porting.

1. **`TxnManager::construct_tx` access-list `.unwrap()`** (`txn-manager/src/lib.rs:1344`) — production TODO comment acknowledges this panics on RPC failure. Change to return `Result<...>` and surface the error through `KuruClientError`.
2. **Direct strategy coupling** — `KuruQuoteExecutor` knows about `StrategyFairValueContext`, `OrderManager`, and emits `Action`s directly into the broadcast bus. Behind the `KuruExecutionClient` seam this dependency disappears; the live client must compute gas pricing from a config-supplied fair-value source, not from a strategy struct it holds a ref to.
3. **No RBF or stuck-tx tests in kuru-mm-rust** — the only tx-manager tests are price-precision rounding and gas-limit arithmetic. **Add stuck-tx + nonce-resync + circuit-breaker tests in Phase 5d** (the simulator's fault-injection modes make this tractable).
4. **`processed_finalized_balance_logs` and `recent_tx_hashes`** use `HashSet + VecDeque` for LRU. Port to a clean `LruCache` (the `lru` crate is already a workspace dep).

## 9. Open questions to resolve before Phase 5 starts

1. **Per-ladder trait shape**: confirm Option B (§1 above). Specifically: is `OrderIntent::QuoteLadder { bids: Vec<(price, qty)>, asks: Vec<(price, qty)>, replace_existing: bool }` the right surface, or do we want a richer intent (e.g. per-level post-only flags, per-side TIF)?
2. **FastLane on day one or post-MVP?** Production uses FastLane for MEV protection. Carrying it through Phase 5 doubles the surface to test. Recommend: skip in 5a–5g, add as a clearly-named follow-up phase that just toggles a wrap step in `KuruLiveClient`.
3. **Signer source**: production loads `PrivateKeySigner` from env. Confirm algo-trading's config flow (no `MongoDB`) does the same — likely a file path to a hex-encoded key under the per-strategy config.
4. **`active_commit_state` (`Proposed` vs `Finalized`)** — production uses `Proposed` for fast nonce advancement and `Finalized` for balance reconciliation. Confirm this dual-state pattern carries over, or if backtest's simulator should always treat events as Finalized.
5. **`KuruQuoteIntent`'s `position_limits`** (cancel-only or capital-constrained quoting) — does the algo-trading multi-level quoter (Phase 10) need this field on day one, or is it a Phase 10+ refinement? Production has it; it's used to throttle quotes when vault inventory is approaching limits.

## 10. Out of scope for Phase 0.5 (and Phase 5)

Listed so it's clear which production code is **not** part of this port:

- `src/lib/cefi-feeds/` — reference price feeds (Binance/Coinbase/HL/OKX/Lighter). Phase 7.
- `src/lib/execution/src/perp_clients/` — Lighter, Hyperliquid perp adapters. Phases 8–9.
- `src/lib/quoters/` — multi-venue/multi-level quoter math. Phase 10.
- `src/lib/risk-manager/` — gas price cap source-of-truth (will need a small port for RBF cap; otherwise out of scope).
- `src/main/multi-venue-strategy/` — the live strategy main loop. Replaced wholesale by algo-trading's `LiveHarness`.
- `src/main/vault/` — vault management binary. Out of scope.
- `src/main/tx-replacement/` — experimental gas-auction benchmark, **not production code**. Out of scope entirely.
- MongoDB-backed config — already excluded by the migration plan (Phase 5 uses local JSON + file watcher).
