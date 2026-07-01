# Plan: Migrate kuru-mm-rust HFT strategy into algo-trading framework

## Context

`kuru-mm-rust` (staging) is a production multi-venue HFT market-making strategy quoting Kuru spot (onchain) hedged against perp venues (Lighter, Hyperliquid). It works, but:

- It has no backtesting framework — strategy logic can only be exercised live.
- Its event bus is `tokio::broadcast` channels carrying a single fat `Event` enum (market data, OMS events, config updates, RPC events, telemetry) — coupling everything to async tokio.
- Multi-venue support exists but is hand-rolled inside one giant `MultiVenueStrategy` struct.
- Recent commits (`e641e06`, `88188db`, `8786ed9`, `d576cdc`, `fe25d30`) added critical safety mechanisms (silence detection, stale-target drop, inactive cancel-all, OMS recovery) — these were *fixes for production incidents* and must not regress.

`algo-trading` is a newer Rust framework designed for HFT — deterministic, single-threaded `StrategyEngine`, signal DAG, `Actor`/`ExecutionVenue` traits, post-trade records, historical Avro replay. It has cleaner abstractions but is missing: exchange simulator, multi-venue execution routing, async live harness, non-market-data inputs, per-venue safety machinery, additional venue adapters (Lighter, Hyperliquid), reference price feeds, Monad WS feed.

Goal: a single strategy implementation runnable in either backtest or live by config switch, multi-venue/multi-instrument by construction, with the full safety net from kuru-mm-rust enforced inside the framework — not in the strategy class itself.

## Guiding principles

1. **The sync `StrategyEngine` is load-bearing and stays sync.** Determinism, replayability, the entire backtest investment depend on the engine being a pure function `(input) -> cycle`. Async lives in the harness, never inside engine logic.
2. **Strategy class = same struct, same code, same JSON config, in both modes.** Live/backtest split lives only at three boundaries: input source, `ExecutionVenue` impls, and `PostTradeSink` impls.
3. **Multi-venue by routing, not by engine awareness.** Instruments already encode venue prefix (`KURU.MONUSDC`, `LIGHTER.MON-PERP`); a `VenueRouter` implements `ExecutionVenue` and dispatches per-instrument. The engine never knows there's more than one venue.
4. **Safety mechanisms (rate limits, silence detection, staleness, reconciliation) live in the venue adapter layer.** The engine receives policy-level `VenueHealthEvent`s; the *mechanism* (token bucket, timers, REST recon) is the adapter's responsibility.
5. **Non-market-data inputs flow through a `LiveInput` enum at the harness level.** Do not pollute `MarketDataPacket`, which has a tight invariant (single timestamp, drives the signal DAG, ends with end-of-packet flush).

## Target architecture

```text
                  Live mode                         Backtest mode
            ┌─────────────────────┐         ┌─────────────────────────┐
            │ tokio I/O tasks     │         │ Recorded LiveInput      │
            │ (WS, REST, RPC,     │         │ iterator (journal or    │
            │  Mongo, Slack)      │         │ historical Avro joiner) │
            └──────────┬──────────┘         └────────────┬────────────┘
                       │                                 │
                       │ mpsc::Sender<LiveInput>         │ in-process iterator
                       ▼                                 ▼
            ┌─────────────────────────────────────────────────────┐
            │                  LiveInput stream                   │
            │   MarketData | OrderEvent | PositionSnapshot |      │
            │   ReferencePrice | GasBalance | ConfigUpdate |      │
            │   Tick | VenueHealth | Reconciliation               │
            └─────────────────────────┬───────────────────────────┘
                                      │
                                      ▼
            ┌─────────────────────────────────────────────────────┐
            │            StrategyEngine (sync, deterministic)     │
            │   on_market_data_packet / on_order_event /          │
            │   on_position_snapshot / on_reference_price /       │
            │   on_tick / on_venue_health / on_reconciliation     │
            └─────────────────────────┬───────────────────────────┘
                                      │ OrderRequests
                                      ▼
            ┌─────────────────────────────────────────────────────┐
            │      VenueRouter : ExecutionVenue                   │
            │   dispatches by request.instrument → VenueId        │
            └────┬────────────┬─────────────┬──────────────┬──────┘
                 ▼            ▼             ▼              ▼
            ┌────────┐   ┌────────┐    ┌─────────┐    ┌────────┐
            │ Kuru   │   │ Lighter│    │ HyperL  │    │ Sim    │
            │ Adapter│   │ Adapter│    │ Adapter │    │ Venue  │
            │        │   │        │    │         │    │ (BT)   │
            │  rate  │   │  rate  │    │  rate   │    │ match- │
            │  limit │   │  limit │    │  limit  │    │  ing   │
            │  recon │   │  recon │    │  recon  │    │ engine │
            │  silnc │   │  silnc │    │  silnc  │    │        │
            │  stale │   │  stale │    │  stale  │    │        │
            └────────┘   └────────┘    └─────────┘    └────────┘
```

The diagram makes the discipline visible: the engine is *identical* in both modes; the only swaps happen at the top (input source) and bottom (venue adapters). The strategy struct is the same struct.

## Strategy unification — what flips between modes

| Layer | Live | Backtest |
|---|---|---|
| Harness | `algo_mm_live::LiveHarness` (tokio, MPSC, real network) | `algo_mm_backtest::BacktestHarness` (sync, journal/Avro iterator) |
| Market data source | WS clients (Kuru WS, Lighter WS, Binance/HL ref feeds) | `HistoricalMarketDataReader` |
| `ExecutionVenue` impls | `KuruExecutionVenue<RealClient>`, `LighterExecutionVenue`, `HyperliquidExecutionVenue` | `SimulatedVenue<PriceTimePriorityEngine>` per instrument |
| Position source | Adapters emit `PositionSnapshot` from fills + chain WS + REST recon | Simulator emits `PositionSnapshot` from simulated fills + chain replay |
| Reference price source | Live WS feeds (Binance, Coinbase, HL, OKX) | Recorded reference price ticks |
| `PostTradeSink` | JSONL + Influx + Slack | JSONL only |
| Config source | Mongo tailer + file watcher | JSON file (no hot reload) |

**Everything else is the same code.** `StrategyEngine`, `StrategyRuntime`, every `Actor`, every `Signal`, `OrderManager`, `VenueRouter`, the `RuntimeConfig` schema, every `ActionRecord` / `FillRecord` field. The user request — "switching modes = changing a config file" — is satisfied by a `mode: live|backtest` field that selects the harness wiring function.

## Multi-venue / multi-instrument extensibility

**`VenueRouter`** (new) implements `ExecutionVenue` and dispatches by `request.instrument`:

```rust
// crates/engine/src/venue_router.rs
pub struct VenueRouter {
    venues: HashMap<VenueId, Box<dyn VenueExecutionAdapter>>,
    instrument_to_venue: HashMap<InstrumentId, VenueId>,
}

impl ExecutionVenue for VenueRouter {
    fn submit(&mut self, r: SubmitOrderRequest) -> Result<(), ExecutionError> {
        let venue_id = self.instrument_to_venue.get(&r.instrument)
            .ok_or_else(|| ExecutionError::new(format!("no venue for {}", r.instrument)))?;
        self.venues.get_mut(venue_id).unwrap().submit(r)
    }
    fn cancel(&mut self, r: CancelOrderRequest) -> Result<(), ExecutionError> { /* mirror */ }
    fn poll(&mut self) -> Vec<OrderEvent> {
        self.venues.values_mut().flat_map(|v| v.poll()).collect()
    }
}
```

**Why a router, not a multi-venue engine.** Making `StrategyEngine` aware of `Vec<Venue>` would explode the type surface (cycles become per-venue), break the single-timestamp packet invariant, and gain nothing the kuru-mm-rust strategy doesn't already get from per-instrument routing. The router keeps existing single-venue users (today's Kuru bot) zero-cost: their `KuruExecutionVenue` becomes a `VenueRouter` with one entry.

**Multi-instrument is already largely supported** by the engine (`BTreeMap<InstrumentId, BookEvent>`, per-instrument `Feed`). Gaps to fix:
- `StrategyRunner` currently takes `V: ExecutionVenue` as a single type — refactor to `Box<dyn ExecutionVenue>` so a router can be substituted.
- `actors/src/multi_venue/quoter.rs` only supports one quote level. Replace with a per-venue, per-level quoter design where each `Actor` instance owns one `(venue, level)` pair, and a `Portfolio` signal exposes aggregate position. The existing actor model handles this fine — it's just configuration.

## Data parity — every input has a backtest source

`kuru-mm-rust` consumes these inputs; each must have an equivalent producer for backtest.

| Input | Live producer | Backtest producer | Algo-trading entry point |
|---|---|---|---|
| Kuru spot orderbook | Monad WS → `MonadWsEvent` → orderbook delta | Avro replay of Kuru depth | `on_market_data_packet` (Snapshot/Level) |
| Perp venue orderbook (Lighter) | Lighter WS book stream | Avro replay | `on_market_data_packet` |
| Perp venue orderbook (HL) | HL REST poll | Avro replay | `on_market_data_packet` |
| Public trades (all venues) | WS trade stream | Avro replay | `on_market_data_packet` (PublicTrade) |
| Own fills | Venue OMS adapter | Simulator | `on_order_event` (Filled) |
| Kuru vault position deltas | Monad WS vault logs | Avro replay of vault logs | `on_position_snapshot` |
| Perp venue position | OMS state + REST recon | Simulator + recorded recon | `on_position_snapshot` |
| Reference prices (Binance/Coinbase/HL/OKX) | Live WS feeds | Recorded reference ticks | `on_reference_price` |
| Gas balance | RPC poll | Recorded snapshots (or sim defaults) | `on_gas_balance` (engine-internal state) |
| Config updates | Mongo tailer | None (loaded at start) | `on_config_update` |
| Tick (3s heartbeat) | Tokio interval | Synthesized by harness at fixed cadence | `on_tick` |
| Venue health events | Adapter timers | Simulator can synthesize for fault injection | `on_venue_health` |
| Reconciliation snapshots | Adapter periodic REST | Simulator periodic state dump | `on_reconciliation` |

**The single most important rule:** if it influences strategy logic in live, it must come through a `LiveInput` variant that the backtest can also produce. No backdoors, no "well in live we also have X but the backtest doesn't see it." A parity test (see §Verification) enforces this.

## Safety machinery — moves into the venue adapter layer

Each safety guard moves from kuru-mm-rust's `MultiVenueStrategy` / `venue_oms_executor` into the `VenueExecutionAdapter` trait, where every venue gets it for free. The strategy receives policy-level events.

| Guard | Today (kuru-mm-rust) | Tomorrow (algo-trading) |
|---|---|---|
| **Stale target drop (500ms)** | `venue_oms_executor.rs` `drop_stale_target_work` | Adapter compares `SubmitOrderRequest.timestamp` vs adapter clock; drops + emits `VenueHealthEvent::StaleTargetDropped` |
| **Silence detection (60s)** | `PerpVenueOmsHealth`, `KuruSpotQuoteHealth` in `strategy.rs` | Adapter tracks `last_outbound_at`, `last_inbound_at`; timer raises `VenueHealthEvent::Silent { since }` |
| **Silence recovery** | `force_perp_venue_oms_recovery` in strategy | Engine's `on_venue_health` handler emits `OrderIntent::CancelAllForActor` for actors on that venue |
| **Rate limiting (Lighter)** | `perp_clients/lighter/rate_limit.rs` (token buckets, 17.65ms / 150ms / 10s cooldown) | Port verbatim into `venues/src/lighter/rate_limit.rs`; adapter blocks internally and exposes `VenueHealthEvent::RateLimited` for halt logic |
| **Reconciliation (10s)** | `venue_oms_executor.reconcile` | Adapter method `reconcile() -> Reconciliation`; harness drives it on a timer and feeds back via `LiveInput::Reconciliation` |
| **Inactive cancel-all (3s)** | Strategy main-loop interval | Harness `Tick` → strategy state `strategy_active=false` → engine emits `CancelAllForActor` for all actors |
| **Stream fill dedup** | `deduped_trade_ids` HashSet | Adapter-internal; never exposes duplicate fills |
| **Startup cleanup** | Strategy bootstrap | `LiveHarness::start()` calls `cancel_all()` on every adapter before opening event loop |
| **Graceful shutdown** | Panic hook + signal handlers | Harness owns SIGTERM/panic → `cancel_all()` on every adapter |
| **Channel lag** | `broadcast::RecvError::Lagged` warning | MPSC + bounded channel → backpressure visible as queue depth metric; adapter emits `VenueHealthEvent::QueueBackup` when its inbound channel passes threshold |
| **Halt on persistent rate limit** | (not implemented today — gap) | Adapter `cooldown_count` exceeds threshold → `VenueHealthEvent::PersistentRateLimit` → engine sets `StrategyMode::Stopped` |
| **Halt on stale market data** | (partial — kuru lib tracks last update) | Signal validity already propagates (`SignalSnapshot::is_valid`); harness `Tick` invalidates signals whose last-update is older than threshold |
| **Halt on persistent disconnection** | (gap) | Adapter tracks consecutive reconnect failures → `VenueHealthEvent::Disconnected` → engine halts that venue |

## New traits and types

### crates/execution — extends ExecutionVenue

> **As-built note (Phases 0–2):** the `VenueExecutionAdapter` trait lives in
> `crates/execution`, but the value types (`Reconciliation`, `VenueHealthEvent`,
> `VenueOrderSnapshot`, plus the `VenueHealth` aggregate added in Phase 2)
> were relocated to `crates/core` mid-Phase-2 to break a latent
> `actors → execution → actors` dep cycle introduced by the new
> `Actor::on_venue_health` hook. `crates/execution` re-exports them so existing
> call sites are unchanged. The trait also gained `Any` as a supertrait in
> Phase 1 to enable typed downcast through `VenueRouter::adapter::<A>`.

```rust
pub trait VenueExecutionAdapter: ExecutionVenue + Any + Send {
    fn venue_id(&self) -> &VenueId;
    fn instruments(&self) -> &[InstrumentId];

    fn cancel_all(&mut self, reason: &str) -> Result<(), ExecutionError>;
    fn reconcile(&mut self) -> Result<Reconciliation, ExecutionError>;
    fn poll_health(&mut self) -> Vec<VenueHealthEvent>;

    // Capability advertising
    fn supports_replace(&self) -> bool { false }
    fn max_actions_per_second(&self) -> Option<f64> { None }
}

// Lives in `crates/core` (re-exported from `crates/execution`).
pub struct Reconciliation {
    pub timestamp: Timestamp,
    pub venue_id: VenueId,
    pub open_orders: Vec<VenueOrderSnapshot>,
    pub position: Option<PositionSnapshot>,
}

// Lives in `crates/core` (re-exported from `crates/execution`).
pub enum VenueHealthEvent {
    Silent           { venue: VenueId, since: Timestamp },
    SilenceRecovered { venue: VenueId },
    RateLimited      { venue: VenueId, cooldown_until: Timestamp },
    PersistentRateLimit { venue: VenueId, hits_in_window: u32 },
    StaleTargetDropped { venue: VenueId, client_order_id: ClientOrderId, age_ns: u64 },
    QueueBackup      { venue: VenueId, depth: usize },
    Disconnected     { venue: VenueId },
    Reconnected      { venue: VenueId },
}

// Aggregate venue-health state folded from VenueHealthEvent stream.
// Added in Phase 2; lives in `crates/core`, stored in
// `StrategyState.venue_health: BTreeMap<VenueId, VenueHealth>`.
pub enum VenueHealth {
    Healthy,
    Degraded { reason: String, since: Timestamp },
    Halted   { reason: String, since: Timestamp },
}
```

### crates/strategy — `LiveInput` (added in Phase 4)

> **As-built note:** the `LiveInput` enum is owned by `crates/strategy` (file
> `crates/strategy/src/live_input.rs`), not by `crates/live`. Reason: Phase 4's
> `BacktestHarness` consumes `LiveInput` and lands before `crates/live` exists;
> placing the enum in `crates/strategy` lets both harness crates import a
> common type with the smallest blast radius, since strategy already owns
> every engine entry point that `LiveInput` dispatches to.

```rust
// crates/strategy/src/live_input.rs
pub enum LiveInput {
    MarketData(MarketDataPacket),
    OrderEvent(OrderEvent),
    PositionSnapshot(PositionSnapshot),
    ReferencePrice(ReferencePriceTick),
    GasBalance(GasBalanceUpdate),
    ConfigUpdate(StrategyConfig),
    Tick(Timestamp),
    VenueHealth(VenueHealthEvent),
    Reconciliation(Reconciliation),
}
```

### crates/live — new crate (Phase 5g)

```rust
pub struct LiveHarness<S: PostTradeSink> {
    runner: StrategyRunner<VenueRouter, S>,
    rx: mpsc::Receiver<LiveInput>, // imports algo_mm_strategy::LiveInput
    journal: Option<JournalWriter>,
    tick_interval: Duration,
}

impl<S: PostTradeSink> LiveHarness<S> {
    pub async fn run(mut self) -> Result<(), HarnessError> { /* drain rx, journal, dispatch */ }
}
```

### crates/backtest — new crate (hosts the simulator)

```rust
pub trait MatchingEngine {
    fn on_book_update(&mut self, instrument: &InstrumentId, update: &BookUpdate) -> Vec<OrderEvent>;
    fn on_trade_update(&mut self, instrument: &InstrumentId, update: &TradeUpdate) -> Vec<OrderEvent>;
    fn on_order_request(&mut self, request: &OrderRequest, timestamp: Timestamp) -> Vec<OrderEvent>;
}

pub struct SimulatedVenue<M: MatchingEngine> { /* impls VenueExecutionAdapter */ }

pub struct BacktestHarness<S: PostTradeSink> {
    runner: StrategyRunner<VenueRouter, S>,
    input_stream: Box<dyn Iterator<Item = LiveInput>>,
}
```

### crates/strategy — engine entry points

```rust
impl StrategyEngine {
    // existing
    pub fn on_market_data_packet(&mut self, packet: MarketDataPacket) -> Result<StrategyEngineCycle, _>;
    pub fn on_order_event(&mut self, event: OrderEvent) -> Result<StrategyEngineOrderEventCycle, _>;

    // new
    pub fn on_position_snapshot(&mut self, snap: PositionSnapshot) -> Result<StrategyEngineCycle, _>;
    pub fn on_reference_price(&mut self, tick: ReferencePriceTick) -> Result<StrategyEngineCycle, _>;
    pub fn on_tick(&mut self, ts: Timestamp) -> Result<StrategyEngineCycle, _>;
    pub fn on_venue_health(&mut self, ev: VenueHealthEvent) -> Result<StrategyEngineCycle, _>;
    pub fn on_reconciliation(&mut self, r: Reconciliation) -> Result<Vec<StrategyEngineCycle>, _>;
    pub fn on_config_update(&mut self, cfg: StrategyConfig) -> Result<StrategyEngineCycle, _>;
    pub fn on_gas_balance(&mut self, b: GasBalanceUpdate) -> Result<StrategyEngineCycle, _>;
}
```

`StrategyState` gains: `latest_position: PositionSnapshot`, `reference_prices: BTreeMap<InstrumentId, ReferencePriceTick>`, `gas_balance: Option<f64>`, `venue_health: HashMap<VenueId, VenueHealth>`. These are read by signals/actors but the engine logic stays small.

The `Actor` trait gets optional hooks: `on_position_changed`, `on_venue_health`. Most actors don't override these.

## Phased work order

Decisions taken (from clarifying questions):

- **First milestone: Kuru-only deterministic backtest end-to-end.** Drives the phase ordering — backtest path before live wiring, perp venues deferred until the abstraction is proven on the easiest case.
- **Hot config reload: local file watcher.** Drop the MongoDB dep entirely; bot reads a JSON config and a file watcher emits `LiveInput::ConfigUpdate`.
- **Existing algo-trading Kuru adapter: investigate before scoping.** Add an explicit Phase 0.5 to compare against `KuruQuoteExecutor` and identify porting work.
- **Quoter at MVP: single-level only.** Match today's `MultiVenueConstantEdgeQuoter`; defer multi-level to a follow-up phase. Acknowledged this means MVP backtest does not match kuru-mm-rust's multi-level production quoting — the diff is expected and the post-MVP multi-level phase reconciles it.

Each phase is independently testable. Estimates assume one engineer working alone.

## Fast path to live testing (post-Phase 4)

**Goal:** the earliest defensible moment we can run `Strategy:mvceq-weth-1bp` (or a similar Kuru-only single-level directional quoter) live on Monad with real capital, at conservative notional.

**Required for first live test — do these, in this order:**

| Order | Substage | Est. |
|---|---|---|
| 1 | **5a** RPC bootstrap (`OperatorState` + `Provider`) | 3–5 days |
| 2 | **5b** Onchain event decoding (`sol!` bindings) | 2–3 days |
| 3 | **5c** `TxnManager` core (gas + signing + broadcast) | 5–7 days |
| 4 | **5d** `QuoteState` + RBF + confirmation-timeout breaker | 4–6 days |
| 5 | **5e** `KuruLiveClient: KuruExecutionClient` end-to-end | 4–5 days |
| 6 | **5f** Real `VenueExecutionAdapter for KuruExecutionVenue` | 3–5 days |
| 7 | **6-lite** Minimum viable safety: `SilenceMonitor` + `Reconciler` wired into `KuruExecutionVenue` | 2–3 days |
| 8 | **7-lighter** Extract Lighter live-stream API from existing `crates/market_data/src/lighter.rs` (already 1133 LOC of WS capture); wire to `LiveInput::ReferencePrice` | 1–2 days |
| 9 | **5g** `crates/live` + `LiveHarness` + journal writer + parity CI gate | 5–7 days |
| 10 | **Testnet live test**: post + cancel a small quote ladder end-to-end, verify OrderManager sanity, observe fills | 1–2 days |
| 11 | **Small-notional mainnet live test**: same strategy, capital-capped position limits, monitored | 1–2 days initial + operator-driven soak |

**Total: ~30–45 engineer-days to first mainnet live test.**

Rationale for the reorder vs. the sequential Phase 5→6→7→... plan:

- **Phase 6 split into "6-lite" and "6-full."** For directional Kuru-only trading with capped notional, the *essential* safety guards are (a) silence detection so a stuck WS or RPC dropout doesn't leave stale orders resting for minutes, and (b) reconciliation so we can verify on-chain state matches OrderManager state on start-up and every N minutes. `RateLimiter`, `StalenessGuard`, `FillDeduper` are important but not blocking — Kuru's own confirmation-timeout circuit breaker (5d) plus small notional gives enough runway to add these incrementally post-go-live.
- **Phase 7 subset for Lighter only.** The MVP strategy uses Lighter midpoint as its only reference. Binance / Coinbase / OKX / Hyperliquid feeds are additive and can land whenever a strategy needs them. Since `crates/market_data/src/lighter.rs` already parses the Lighter WS in full, this substage is nearly zero net-new code — just expose a live-stream API and wire the emitter into the `LiveHarness`.
- **5g moved after 6-lite and 7-lighter.** Wiring the harness makes sense once the client can actually do something on-chain (5f), safety essentials are in place (6-lite), and the reference feed is producing valid signals (7-lighter). Doing 5g before these means the harness runs an unsafely-wired live client against a fair-value signal that's still coming from replay files.

**Not required for first live test — do after go-live:**

- **6-full**: `RateLimiter`, `StalenessGuard`, `FillDeduper`, `QueueBackup` metrics, engine `on_venue_health` policy responses, fault-injection modes in `SimulatedVenue`. Layered in as we harden the live setup.
- **Phase 7 (rest)**: Binance / Coinbase / OKX / Hyperliquid reference feeds. Added when a strategy needs them.
- **Phase 8**: Lighter perp adapter (execution, not just feed). Required for a delta-neutral market maker with a hedge leg — the current `mvceq-weth-1bp` config is Kuru-directional and doesn't need it.
- **Phase 9**: Hyperliquid perp adapter.
- **Phase 10**: Multi-level quoter + Influx / Slack. `MultiVenueConstantEdgeQuoter`'s single-level output is enough to prove the pipeline; multi-level is a fidelity boost, not a correctness gate.
- **Phase 11**: Formalized cutover / shadow diff vs kuru-mm-rust production. Only meaningful once there's production on both sides to diff.

**Risk gating for the aggressive path:**

- Substages 5a–5e all have testnet integration tests; do not proceed to 5f/5g until 5e passes on testnet.
- The first mainnet run uses `max_position` and `quantity` sized at ~5× smaller than current production kuru-mm-rust to bound worst-case loss on any race we haven't tested.
- Operator watches the run live for the first 24h; deploy `algo_mm_bot --live` behind a kill switch (config file has a `halt: true` flag the watcher can flip).
- Journal writer (5g) records every `LiveInput`; if anything goes sideways, we replay via `strategy_backtest` and diff to find where the state machine went off-script.

### Phase 0 — pre-work, no behavior change (1–2 days) — **shipped**
- Add `VenueId` type to `crates/core`.
- Define `VenueExecutionAdapter` trait in `crates/execution` (required structural methods `venue_id` / `instruments` / `cancel_all` / `reconcile` / `poll_health`; default impls for capability hints `supports_replace` / `max_actions_per_second`). No existing impls — `KuruExecutionVenue` compiles unchanged.
- Add `VenueHealthEvent`, `Reconciliation`, `VenueOrderSnapshot`, plus a minimal `PositionSnapshot` stub. **As-built:** all four landed in `crates/core` instead of `crates/execution` to break a latent `actors → execution → actors` dep cycle that surfaced in Phase 2; `crates/execution` re-exports them.
- (Added Phase 2): `VenueHealth` aggregate state, also in `crates/core`, folded from `VenueHealthEvent`s and stored in `StrategyState.venue_health`.

**Testable:** existing test suite green.

### Phase 0.5 — Kuru adapter gap analysis (1–2 days, investigation only)
- Read `crates/venues/src/kuru/mod.rs` and any submodules in full.
- Compare against `kuru-mm-rust`'s `KuruQuoteExecutor` (nonce management, replace-by-fee, gas estimation, RPC client, signer integration) and `src/main/tx-replacement/`.
- Produce a written gap list: "covered", "stubbed", "missing".
- Output is a feeder doc for Phase 4 scope.

**Testable:** the gap list itself; no code changes.

### Phase 1 — VenueRouter (3–5 days) — **shipped**
- Implement `VenueRouter` in `crates/execution/src/venue_router.rs`. **As-built deviation:** plan originally said `crates/engine`, but `crates/engine` had no `algo-mm-execution` dep and didn't need one; the router is pure execution-layer routing and lives next to the trait it implements.
- Refactor `StrategyRunner` to keep generic with `V: ExecutionVenue`; `VenueRouter` is the typical V (`StrategyRunner<VenueRouter, S>`).
- Update `KuruRuntime` to wire `VenueRouter` with one entry pointing at Kuru.
- **(Pulled forward from Phase 6):** add a minimal `impl VenueExecutionAdapter for KuruExecutionVenue<C>` with real `venue_id` / `instruments` and no-op `cancel_all` / `reconcile` / `poll_health` marked `TODO(Phase 6)`. Required so the router can hold Kuru behind `Box<dyn VenueExecutionAdapter>`.
- **(Pulled forward from Phase 5):** add an `Any` supertrait to `VenueExecutionAdapter` so the router exposes typed downcast (`adapter::<KuruExecutionVenue<C>>(&venue_id)`).
- **(Pulled forward from Phase 5, Phase 0.5 follow-up):** add the `submit_quote_ladder` seam to `KuruExecutionClient` plus `KuruQuoteLevel` / `KuruQuoteLadderRequest` value types. No engine wiring yet — the per-order trait methods are preserved. Phase 5's live `KuruLiveClient` will implement this method end-to-end.

**Testable:** existing Kuru tests + new unit tests with two fake `VenueExecutionAdapter`s, verify instrument-based dispatch + per-venue `cancel_all` + typed downcast.

### Phase 2 — Engine entry points for non-MD inputs (3–5 days)
- Add `on_position_snapshot`, `on_reference_price`, `on_tick`, `on_venue_health`, `on_reconciliation`, `on_config_update`, `on_gas_balance`.
- Add corresponding `StrategyState` fields.
- New built-in `ReferencePrice` signal type in `crates/valuation`.
- Add `on_position_changed` / `on_venue_health` default hooks on `Actor`.

**Testable:** unit tests per entry point producing correct cycles. No live wiring yet.

### Phase 3 — Monad WS feed + chain position source (5–7 days) — **shipped (coexist mode)**
Originally Phase 8. Pulled forward because Kuru-only backtest needs Monad replay.

- Port `src/lib/monad-ws-feed/` into `crates/market_data/src/monad_ws.rs`. **As-built deviation:** plan said `crates/feeds/src/monad_ws`, but `crates/feeds/` doesn't exist; standing up a new crate for ~500 lines was over-scoped. Ported without `alloy` / `async-stream` / `lru` deps (sandbox-driven; replaced with serde-only WsLog/WsHeader, inline `BoundedLruSet`, `futures::stream::unfold`).
- Emit `MarketDataPacket` (orderbook deltas) and `PositionSnapshot` (vault deltas from chain logs). As-built, the live capture for *orderbook* events stays on the existing `crates/market_data/src/kuru.rs` HTTP-polling path; only *vault* events use the new WS feed (coexist mode, per operator decision). **Phase 3d** (migrate orderbook capture to WS) is explicitly deferred.
- Add Avro schema (`crates/market_data/schemas/kuru_vault_event.avsc`) + library capture (`crates/market_data/src/kuru_vault.rs`) + writer binary (`crates/market_data_archive/src/bin/kuru_vault_data_writer.rs`). **As-built deviation:** plan said `crates/market_data_backfill`, but the existing per-exchange convention places library code in `crates/market_data/` and runnable binaries in `crates/market_data_archive/`.
- Topic-0 constants computed via `cast keccak` and hardcoded (no on-tree keccak/ABI crate).
- Add `KuruVaultReplaySource::load_position_snapshots` in `crates/market_data/src/replay/kuru_vault.rs` — folds Deposit/Withdraw deltas into per-instrument `PositionSnapshot` stream.
- **Note:** `LiveInput` itself is owned by Phase 4 (in `crates/strategy`), not Phase 3. Phase 3 emits raw `MarketDataPacket` / `PositionSnapshot`; Phase 4's `HistoricalMarketDataReader::load_replay_inputs` aggregates them into a sorted `Vec<LiveInput>`.

**Testable:** unit + integration tests cover the decoder, schema round-trip, and `PositionSnapshot` time-window replay (4 integration tests in `crates/market_data/tests/kuru_vault_replay.rs`). The byte-equal-vs-kuru-mm-rust gate from the original plan requires recorded production data and remains operator-driven (tracked as a Phase-4 follow-up).

### Phase 4 — Exchange simulator (5–7 days)
- New crate `crates/backtest`.
- `LiveInput` enum in `crates/strategy/src/live_input.rs` + `StrategyRunner::on_input` dispatch. (Pulled from Phase 5 — Phase 4's `BacktestHarness` consumes `LiveInput` and so needs the type first.)
- `HistoricalMarketDataReader::load_replay_inputs` helper that merges `load_packets` + `KuruVaultReplaySource::load_position_snapshots` into a chronologically-sorted `Vec<LiveInput>`. (Deferred from Phase 3.)
- Price-time-priority `PriceTimePriorityEngine: MatchingEngine`. **Phase 4 MVP fills by book-crossing only:** strategy resting orders fill when the recorded best ask/bid crosses their price; IOC orders fill against the current book up to `limit_price`. Queue priority, trade-driven fills, and gas modeling are Phase 6 refinements.
- `SimulatedVenue<M>: VenueExecutionAdapter` — real `cancel_all` (clears the engine's resting books) and `reconcile` (returns current resting snapshot); `poll_health` returns `vec![]`. **Fault injection modes (`InjectSilence`, `InjectRateLimit`, `InjectDisconnection`, `InjectStaleData`) move to Phase 6** alongside the safety machinery — Phase 4 ships the trait surface only.
- New `strategy_backtest` binary at `crates/backtest/src/bin/strategy_backtest.rs` using `BacktestHarness` with simulated venues.

**Testable:** unit tests for the matching engine and `SimulatedVenue` adapter trait surface; integration test driving a `Quoter`-only strategy through synthetic book updates and asserting quote-ladder + order-event propagation. The **byte-equal-vs-kuru-mm-rust gate** (originally listed as the Phase 4 milestone) requires a recorded production day and remains an operator-driven follow-up; not a sandbox CI test.

### Phase 5 — Live Kuru wiring: `KuruLiveClient` + `LiveHarness` + journaling (~4–6 weeks)

**Scope expanded from the original 5–7 days.** The original Phase 5 paragraph collapsed harness+journal into one bullet and hid the on-chain client behind "porting work from Phase 0.5's gap list." That gap list, captured in `phase_0_5_findings.md` §§4–6, is the majority of Phase 5's real work — nonce management, RPC provider, `sol!` event decoding, gas estimation, EIP-2930 signing, replace-by-fee, and confirmation-timeout circuit breaker. Split into substages 5a–5g so each is independently shippable and verifiable.

**Already shipped, pulled forward into earlier phases (do not re-do):**
- `LiveInput` enum with `ConfigUpdate(StrategyConfig)` variant — Phase 4, `crates/strategy/src/live_input.rs`.
- `StrategyRunner::on_input` dispatch — Phase 4, `crates/strategy/src/runner.rs`.
- `submit_quote_ladder` seam on `KuruExecutionClient` + `KuruQuoteLevel` / `KuruQuoteLadderRequest` value types — Phase 1, `crates/venues/src/kuru/mod.rs:763`.
- `Any` supertrait on `VenueExecutionAdapter` for typed downcast — Phase 1.
- Minimal `VenueExecutionAdapter` impl on `KuruExecutionVenue` (no-op `cancel_all` / `reconcile` / `poll_health`, marked `TODO(Phase 6)`) — Phase 1. **Note:** the plan attributed these TODOs to Phase 6, but they're 5f work — Phase 6 is the *safety machinery* layered on top, not the initial real implementations.

Substages below follow `phase_0_5_findings.md` §6. Estimates are one engineer working alone.

#### 5a — RPC bootstrap: `OperatorState` + `Provider` (~3–5 days)
- Port `OperatorState` from `kuru-mm-rust::src/lib/kuru/`: alloy `Provider` setup, `get_transaction_count`, `get_balance` polling.
- Verbatim constants from findings §7: `NONCE_RESET_TIMEOUT` 120ms, `GAS_BALANCE_REFRESH_TIMEOUT` 250ms, `GAS_BALANCE_REFRESH_INTERVAL` 30s, `IDLE_NONCE_SYNC_INTERVAL` 5s, `NONCE_SYNC_TIMEOUT_WARN_INTERVAL` 5s.
- Signer source: `PrivateKeySigner` loaded from a file path in the runtime config (findings §9 Q3 resolution: file path, not env var — matches algo-trading's no-MongoDB config surface).

**Testable:** integration test hits Monad testnet RPC, verifies nonce advance + balance read; unit tests with a mock `Provider`.

#### 5b — Onchain event decoding: `sol!` bindings (~2–3 days)
- Port `IOrderBook` and `IVault` alloy `sol!` bindings from `kuru-mm-rust::src/lib/kuru/`.
- `MonadWsEvent::Log` → `KuruOrderEvent` decoder path.
- Reuse Phase 3b's topic-0 hash constants where possible (`kuru_vault.rs` already carries the vault topics).

**Testable:** unit tests against captured production logs (the same fixtures used in kuru-mm-rust); byte-equal decoder output vs kuru-mm-rust on the shared corpus.

#### 5c — `TxnManager` core: gas estimation + signing + broadcast (~5–7 days)
- Port `TxnManager::construct_tx`: EIP-2930 access-list assembly, gas estimation piecewise formula.
- Verbatim constants (findings §7): `BASE_GAS_LIMIT` 100k, `GAS_PER_ORDER` 150k, `SAFETY_BUFFER_PERCENT` 115, `MAX_GAS_LIMIT` 10M, `MIN_GAS_LIMIT` 50k, `FALLBACK_BASE_GAS_PRICE` 104 gwei, `BACKRUN_TX_GAS_BUMP` 100k.
- Broadcast + receipt poll: `BROADCAST_RPC_TIMEOUT` 500ms, `RECEIPT_POLL_INTERVAL` 250ms, `RECEIPT_POLL_OVERALL_TIMEOUT` 2000ms.
- **Fix during port** (findings §8):
  - `construct_tx` returns `Result` instead of `.unwrap()`ing the access-list RPC call (fragility §8.1).
  - `processed_finalized_balance_logs` / `recent_tx_hashes` use `lru::LruCache` instead of `HashSet+VecDeque` (§8.4).
- **FastLane deferred** (findings §9 Q2) to a clearly-named follow-up phase after 5g; 5c–5g target the non-FastLane path only.

**Testable:** single testnet tx end-to-end (post + cancel); port kuru-mm-rust's price-precision + gas-math unit tests verbatim.

#### 5d — `QuoteState` + RBF + confirmation-timeout breaker (~4–6 days)
- Port `QuoteState` (inflight tx tracking, dedup on `RECENT_TX_HASH_CACHE_SIZE` = 8192, `FINALIZED_BALANCE_LOG_CACHE_SIZE` = 4096) and `TxnManager::should_send_replacement_tx` (RBF logic).
- Verbatim constants (§7): `RBF_BUMP_WEI` +1, `RBF_REPLACEMENT_CAP` 2×, `CONFIRMATION_TIMEOUT_CIRCUIT_BREAKER` 5 consecutive timeouts.
- **Add tests missing from kuru-mm-rust** (findings §8.3): stuck-tx behavior, nonce-resync, circuit-breaker trips. Use `SimulatedVenue`'s Phase 4 latency queue as scaffolding — the 200ms static latency + trade-driven matching + the OrderManager race tolerance already committed make these tests tractable in a way they weren't in kuru-mm-rust.

**Testable:** unit + integration for stuck-tx / RBF; simulator-driven test where a submit gets stuck past `CONFIRMATION_TIMEOUT_CIRCUIT_BREAKER`, the client bumps, then breaks.

#### 5e — `KuruLiveClient: KuruExecutionClient` end-to-end (~4–5 days)
- New `crates/venues/src/kuru/live_client.rs` composing 5a–5d.
- Implement all four trait methods: `submit_limit`, `submit_ioc`, `cancel_order`, `submit_quote_ladder`. The ladder method is where "one tx batches multiple quote levels" wins over per-order submission — this is the payoff for the Phase 1 seam.
- `poll_events` reads from a `MonadWsFeed` (Phase 3a) decoded via 5b.
- **Resolve findings §9 Q1** (per-ladder trait shape: bids+asks Vec, replace_existing flag, and whether per-level post-only / TIF is needed) before this substage's PR merges; the trait is public.

**Testable:** `KuruExecutionVenue<KuruLiveClient>` passes all existing `venues::kuru::mod.rs` tests plus new ladder tests. Testnet integration test: post a 5-level bid/ask ladder, observe fills, cancel-all — assert byte-identical `KuruOrderEvent` stream to a kuru-mm-rust twin against the same testnet quotes.

#### 5f — Real `VenueExecutionAdapter for KuruExecutionVenue` (~3–5 days)
Replace the Phase 1 no-op stubs (`kuru/mod.rs:995-1019`):
- `cancel_all(reason)` → issue cancel txs for every open order via `KuruLiveClient::open_orders_snapshot`.
- `reconcile()` → REST query for open orders + vault balance snapshot, produce `Reconciliation { venue_orders, position }`.
- `poll_health()` → emit `VenueHealthEvent`s from internal timers (relies on 5d state; hooks the Phase 6 `SilenceMonitor` in one place).

**Testable:** integration test with `SimulatedVenue`'s fault-injection paths (Phase 6) verifying `cancel_all` emits `CancelAccepted` per resting order and `reconcile` reports correct state after external position deltas.

#### 5g — `crates/live` + `LiveHarness` + journal writer (~5–7 days)
- New crate `crates/live`.
- `LiveHarness` with tokio MPSC drain loop; consumes `LiveInput` from adapter senders, drives `StrategyRunner::on_input`.
- Journal writer (NDJSON, matching the existing `JsonlPostTradeWriter` style) recording every consumed `LiveInput` with an ingest timestamp.
- Local file watcher (`notify` crate) → emits `LiveInput::ConfigUpdate` on config file change. No MongoDB.
- Tick interval driving `LiveInput::Tick(Timestamp)`.
- Extend the `algo_mm_bot` binary (`crates/runtime/src/bin/algo_mm_bot.rs`) with a `--live` mode that assembles `LiveHarness<KuruExecutionVenue<KuruLiveClient>>`. Today's `NoopKuruClient` stays as `--dry-run`.

**Parity test — non-negotiable CI gate.** `LiveHarness` records a journal; `BacktestHarness` replays it. `StrategyEngineCycle` + `ActionRecord` streams must be byte-identical. This is verification layer (a) from §Verification and the cornerstone gate for every subsequent phase.

**Overall Phase 5 exit criteria:**
- `algo_mm_bot --live --config foo.json` boots `StrategyRunner<VenueRouter, JsonlPostTradeWriter>` with `KuruExecutionVenue<KuruLiveClient>` routed behind it.
- A testnet run posts + cancels + fills a real quote ladder without OrderManager errors, with realistic (~200ms) round-trip.
- Parity CI test green on the same journal replayed through backtest and live harnesses.
- Findings §9 open questions resolved: per-ladder trait shape (5e), signer source (5a — file path), FastLane (deferred), `active_commit_state` (5b — dual state kept for parity), `position_limits` (deferred to Phase 10 with `KuruQuoteIntent`).

### Phase 6 — Safety machinery in adapters (7–10 days total, split for fast-path)

Split into **6a (lite, live-test blocker)** and **6b (full, post-live)** per the Fast Path §. New crate `crates/safety` in either case — 6a establishes the crate; 6b adds the remaining helpers.

#### 6a — Minimum viable safety (~2–3 days) — required for first live test

Just the two guards without which a Kuru-only live run is reckless even at small notional:

- `SilenceMonitor` — trip if `poll_events` returns empty for > N seconds *while* on-chain gas balance suggests the RPC is reachable (silences ≠ disconnections). Ports the `KuruSpotQuoteHealth` silence timer from kuru-mm-rust.
- `Reconciler` — periodic snapshot diff between OrderManager's view and the REST-queried on-chain open orders + vault balance. Every N seconds and on startup. Triggers `cancel_all` + strategy `Halt` mode if drift exceeds threshold.
- Wired into `KuruExecutionVenue` via the Phase 5f `poll_health` / `reconcile` hook points.
- Engine `on_venue_health` for `Silent` and `ReconciliationDrift` events only (policy: cancel-all + `Halt`). Other health events log-only for now.

**Testable:** unit tests per guard; integration test with `SimulatedVenue` faking a silence (deferred `InjectSilence` mode from 6b is not required for these unit tests — the harness can freeze `poll_events`).

#### 6b — Full safety machinery (~5–7 days) — post-live

Everything else that the original Phase 6 called for:

- `StalenessGuard` — `TARGET_ORDER_STALE_THRESHOLD` drop logic from kuru-mm-rust.
- `RateLimiter` — Kuru side is simpler than Lighter's per-tx limiter but not zero (RPC rate limits, receipt-poll budget). Deferred until we've observed real-world hit rates.
- `FillDeduper` — `deduped_trade_ids` port. Kuru's tx-hash cache in 5d already dedups per-tx; a strategy-level dedup adds belt-and-suspenders across restarts.
- `QueueBackup` metric — bounded MPSC with depth telemetry; adapters emit `QueueBackup` past threshold.
- Full engine `on_venue_health` policy matrix (cancel-all on Silent, halt on PersistentRateLimit, etc.).
- **Fault injection modes in `SimulatedVenue`:** `InjectSilence`, `InjectRateLimit`, `InjectDisconnection`, `InjectStaleData`. Trait surface shipped in Phase 4; modes land here so integration tests can exercise the guards. The Phase 4 static-latency queue and OrderManager race tolerance (PendingCancel↔Accepted/Filled) are the required precursors for these modes to produce realistic timing under load.

**Testable:** per-guard unit tests; integration tests injecting silence/429/stale-target/queue-backup scenarios and asserting strategy response. Mirror the existing kuru-mm-rust tests.

### Phase 7 — Reference market feeds (3–5 days total, split for fast-path)

Split into **7a (Lighter only, live-test blocker)** and **7b (rest, post-live)** per the Fast Path §. Destination for both: `crates/market_data/src/reference/` — the Phase 3 Monad WS placement rationale carries over.

#### 7a — Lighter reference feed (~1–2 days) — required for first live test

`crates/market_data/src/lighter.rs` already exists (1133 LOC of WS capture with a `run_from_env()` writer entrypoint) — the reference-feed work is not "port a client" but rather **extract a live-stream API** from what's already there:

- Refactor the existing WS parse loop into a `LighterReferenceStream` that produces `LiveInput::ReferencePrice` items instead of writing Avro.
- Wire the stream into `LiveHarness` alongside `KuruExecutionVenue`'s feed.
- `ReferencePrice` signals (added in Phase 2) consume the ticks.

**Testable:** unit test decoding a recorded Lighter WS frame → `ReferencePriceTick`; integration test showing `LinearCombination:fair` (the WETH strategy's fair-value signal) becomes valid within N ms of harness start.

#### 7b — Remaining reference feeds (~2–3 days) — post-live

Same pattern as 7a, applied to `crates/market_data/src/{binance,coinbase,hyperliquid,okx}.rs` (all already exist as writer binaries). Land whenever a strategy needs them. **Not blocking** for `mvceq-weth-1bp` which uses Lighter only.

### Phase 8 — Lighter perp *execution* adapter (7–10 days) — post-live

Note: this is the *execution* adapter, distinct from Phase 7a's *reference-feed* extraction (which uses the same Lighter WS but for read-only midpoint data).

- Port Lighter REST + WS client (`src/lib/execution/src/perp_clients/lighter/`) into `crates/venues/src/lighter`.
- Port the rate limiter verbatim (750ms REST, 17.65ms tx normal / 150ms emergency, 10s cooldown on 429, the Premium-budget constants).
- Implement `LighterExecutionVenue: VenueExecutionAdapter`, mirroring Phase 5e/5f's `KuruLiveClient` + `KuruExecutionVenue` split: rate-limited client behind `LighterExecutionClient`-style trait, adapter methods (`cancel_all`, `reconcile`, `poll_health`) backed by real Lighter REST + WS.
- Register with `VenueRouter` alongside Kuru; per-instrument routing already works (Phase 1).
- **When needed:** as soon as a strategy adds a hedge leg. `mvceq-weth-1bp` is Kuru-directional and does not need this.

**Testable:** Lighter unit tests against recorded API responses; dual-venue dry-run in shadow mode (no real orders). Parity CI test (Phase 5g) now covers both venues via the router.

### Phase 9 — Hyperliquid perp adapter (3–5 days) — post-live

- Port REST client, simpler than Lighter (no per-tx rate limiter, no gas semantics).
- Same `VenueExecutionAdapter` pattern established by Phase 5f (Kuru) and Phase 8 (Lighter).
- Register with `VenueRouter`.

### Phase 10 — Multi-level quoter + telemetry / alerting (5–7 days) — post-live

- Extend `MultiVenueConstantEdgeQuoter` (or add a sibling actor) to support multiple quote levels per venue. One Actor per `(venue, level)`; a shared `Portfolio` signal exposes aggregate position so per-level skew math matches kuru-mm-rust.
- Adopt `KuruQuoteIntent::position_limits` (findings §9 Q5 deferral) — cancel-only / capital-constrained quoting throttles quotes when vault inventory nears the configured limit. Match kuru-mm-rust production.
- Influx sink added alongside JSONL `PostTradeSink`.
- Slack alerts triggered by `VenueHealthEvent::Silent`, `PersistentRateLimit`, `Disconnected`, drawdown mode changes, config changes.

**Testable:** multi-level shadow run reproduces kuru-mm-rust's production quote ladder within expected tolerance. Phase 4's trade-driven matching + 200ms latency model give the multi-level quoter realistic backtest behavior *before* it goes live — validate the multi-level math end-to-end in `strategy_backtest` first.

### Phase 11 — Cutover (1–2 weeks of shadow + paper trading) — post-live

Formalized diff against kuru-mm-rust production. Distinct from the Fast Path's "first live test" milestone — Phase 11 is the *comparison* against production, which requires production to still be running.

- Run algo-trading live in shadow mode: real feeds, real strategy, `ShadowExecutionVenue` that no-ops `submit`/`cancel` while logging actions.
- Daily action-diff vs kuru-mm-rust running production.
- Once diffs are within bounded tolerance for multiple days, cut over per venue / per market.
- **Precursors** (all required, in this order): Phase 5g (harness + parity CI gate), Phase 6a (lite safety) + Phase 6b (full safety — running real feeds continuously without the full guard set is imprudent), Phase 7a (Lighter feed), Phase 8 (Lighter execution — only if the shadowed strategy has a hedge leg). Phase 10 optional but strongly encouraged so the shadow diff includes production's actual multi-level ladder.

## Critical files

### To modify
- `/Users/kevinz/gm/algo-trading/crates/execution/src/lib.rs` — add `VenueExecutionAdapter`, `VenueHealthEvent`, `Reconciliation`.
- `/Users/kevinz/gm/algo-trading/crates/strategy/src/engine.rs` — new entry points for non-MD inputs.
- `/Users/kevinz/gm/algo-trading/crates/strategy/src/state.rs` — `latest_position`, `reference_prices`, `gas_balance`, `venue_health`.
- `/Users/kevinz/gm/algo-trading/crates/strategy/src/runner.rs` — accept router; dispatch non-MD inputs from harness.
- `/Users/kevinz/gm/algo-trading/crates/runtime/src/lib.rs` — multi-venue wiring; backtest vs live selection.
- `/Users/kevinz/gm/algo-trading/crates/actors/src/lib.rs` — optional `on_position_changed`, `on_venue_health` hooks; remove single-level limitation on `MultiVenueConstantEdgeQuoter` (replace with multi-level via per-actor config).
- `/Users/kevinz/gm/algo-trading/crates/config/src/lib.rs` — `mode: Live | Backtest` field, multi-venue config, reference-feed config.
- `/Users/kevinz/gm/algo-trading/crates/venues/src/kuru/mod.rs` — implement `VenueExecutionAdapter`, plug in safety helpers.

### To add
- `/Users/kevinz/gm/algo-trading/crates/execution/src/venue_router.rs` — **shipped (Phase 1)**. Plan originally said `crates/engine/`; lives in `crates/execution/` next to the traits it implements.
- `/Users/kevinz/gm/algo-trading/crates/backtest/` — **shipped (Phase 4)**: matching engine (trade-driven post-Phase-4 refactor), simulated venue with static-latency queue, backtest harness, `strategy_backtest` + `inspect_trades` binaries.
- `/Users/kevinz/gm/algo-trading/crates/strategy/src/live_input.rs` — **shipped (Phase 4)**. `LiveInput` enum with 9 variants; consumed by both backtest and live harnesses.
- `/Users/kevinz/gm/algo-trading/crates/venues/src/kuru/live_client.rs` — Phase 5e. `KuruLiveClient: KuruExecutionClient` composing 5a–5d.
- `/Users/kevinz/gm/algo-trading/crates/live/` — new crate, Phase 5g: `LiveHarness`, journal writer, config file watcher. `algo_mm_bot --live` mode assembled here.
- `/Users/kevinz/gm/algo-trading/crates/safety/` — new crate. Phase 6a stands up the crate + `SilenceMonitor` + `Reconciler` (live-test blockers). Phase 6b adds `StalenessGuard`, `RateLimiter`, `FillDeduper`, `QueueBackup` metrics, plus `SimulatedVenue` fault-injection modes (`InjectSilence`, `InjectRateLimit`, `InjectDisconnection`, `InjectStaleData`) — Phase 4 shipped the adapter trait surface, 6b ships the modes.
- `crates/market_data/src/reference/lighter.rs` — Phase 7a. Extracts a `LighterReferenceStream` from the existing `crates/market_data/src/lighter.rs` (1133 LOC of WS capture) and emits `LiveInput::ReferencePrice`.
- `crates/market_data/src/reference/{binance,coinbase,hyperliquid,okx}.rs` — Phase 7b (post-live). Same pattern as 7a against the existing writer binaries.
- `/Users/kevinz/gm/algo-trading/crates/venues/src/lighter/{mod,rate_limit,client,stream}.rs` — Phase 8.
- `/Users/kevinz/gm/algo-trading/crates/venues/src/hyperliquid/mod.rs` — Phase 9.
- `/Users/kevinz/gm/algo-trading/crates/market_data/src/monad_ws.rs` — **shipped (Phase 3a)**. Plan originally said `crates/feeds/src/monad_ws.rs`; lives in `crates/market_data/` next to the existing exchange capture code.
- `/Users/kevinz/gm/algo-trading/crates/market_data/src/kuru_vault.rs` + `crates/market_data/schemas/kuru_vault_event.avsc` + `crates/market_data_archive/src/bin/kuru_vault_data_writer.rs` — **shipped (Phase 3b)**.
- `/Users/kevinz/gm/algo-trading/crates/market_data/src/replay/kuru_vault.rs` — **shipped (Phase 3c)**.
- `/Users/kevinz/gm/algo-trading/crates/post_trade/src/influx.rs` — Phase 10.
- `/Users/kevinz/gm/algo-trading/crates/post_trade/src/slack.rs` — Phase 10.

## What to port vs leave behind from kuru-mm-rust

### Port (load-bearing, hard to recreate)
- `KuruQuoteExecutor` nonce management + replace-by-fee (from `src/lib/kuru/` and `src/main/tx-replacement/`).
- Lighter rate limiter constants and state machine (`src/lib/execution/src/perp_clients/lighter/rate_limit.rs`).
- Silence detection state (`PerpVenueOmsHealth`, `KuruSpotQuoteHealth`).
- Stale-target drop logic (`drop_stale_target_work`, `TARGET_ORDER_STALE_THRESHOLD`).
- Reconciliation loop and snapshot diffing (`venue_oms_executor.reconcile`).
- Stream fill dedup (`deduped_trade_ids`).
- Monad WS event parsing → orderbook deltas + vault position deltas.
- Reference market feed clients (Binance/Coinbase/HL/OKX/Lighter).
- Quoter math (`MultiVenueQuoter`).
- Position manager combining logic (kuru vault + perp venue offsets).

### Leave behind (replaced by algo-trading equivalents)
- `tokio::broadcast` event bus → MPSC `LiveInput`.
- The unified `Event` and `Action` enums → split into `LiveInput` plus existing `OrderRequest`/`ActionRecord`.
- `engine::Strategy` trait + `Executor` trait → replaced by algo-trading's `StrategyEngine` + `VenueExecutionAdapter`.
- The 3-channel `tokio::select!` loop in `MultiVenueStrategy::run` → replaced by harness drain loop.
- `position_manager` as a separate task graph → collapsed into adapters that emit `PositionSnapshot` into `LiveInput`.
- MongoDB-specific config loading → kept behind a `ConfigSource` trait so backtest can use JSON files.
- Influx as a direct dependency of the strategy → moved behind `PostTradeSink`.

## Verification strategy

Three layers, each gating the next. None are optional.

### (a) Determinism / parity replay — the cornerstone
The `LiveHarness` writes a journal of every `LiveInput` it consumes (timestamp + payload). The backtest harness can replay that journal and **must produce byte-identical** `StrategyEngineCycle`s and `ActionRecord`s. If a live run can't be deterministically replayed, the migration is wrong. Journal writer + parity gate land in **Phase 5g** and protect every subsequent phase.

Phase 4's backtest layer already enforces determinism on the *replay* side: ordered iteration everywhere (`BTreeMap` for the resting book), deterministic fill IDs (`sim-fill-N` counter), no HashMap iteration in the engine hot path. The Phase 4 OrderManager race-tolerance work (PendingCancel absorbs late Accepted/CancelRejected under latency) is a precondition — without it, byte-identical replay of a run that had cancel-vs-fill races would panic on the first race.

### (b) Golden backtest diff against kuru-mm-rust
Capture one production day from kuru-mm-rust (event journal + actions emitted). Replay events through algo-trading. Diff actions. Accept differences only when explainable (clock-driven 3s tick alignment, etc.); RNG-free portions should be exact. This catches porting bugs in actors, quoter math, and signal calculations.

### (c) Shadow-mode live trading
Before any cutover, run algo-trading subscribed to the same live feeds, computing intents and writing action journals — but with a `ShadowExecutionVenue` that no-ops `submit`/`cancel`. Daily diff: shadow actions vs kuru-mm-rust production actions. Track per-instrument drift over a week. Cut over only when drift is bounded and explainable.

### Per-component tests
- Unit tests for each new engine entry point (`on_position_snapshot` etc.) and each safety helper (silence/staleness/rate-limit/reconcile/fill-dedup) — port the existing kuru-mm-rust tests.
- Integration test: dual-venue with two simulated venues, one quoter per venue, verify routing + per-venue cancel-all + per-venue health propagation.
- Soak test: 24h of recorded data through the live harness running in a loop; watch for memory drift, channel backup, panic safety (graceful shutdown must still cancel all orders on every adapter).
- Fault injection test: simulator deliberately stops emitting fills for 90s → expect `VenueHealthEvent::Silent` → expect strategy issues `CancelAllForActor` → expect adapter clears orders.

## Considerations not in the original brief

- **Clock abstraction.** Backtest uses event timestamps; live uses wall clock. Centralize behind a `Clock` trait owned by `StrategyEngine` so adapter timer logic (silence, staleness) reads from the same clock as the engine. In backtest, advancing the clock is deterministic; in live, it's `Instant::now()`.
- **Fault injection in the simulator.** Add explicit modes (`InjectSilence`, `InjectRateLimit`, `InjectDisconnection`, `InjectStaleData`) to validate strategy response in backtest. Today these only get exercised in production incidents. **Phase 4 shipped the `SimulatedVenue` trait surface** — the modes themselves are Phase 6 work, alongside the safety machinery they exercise. The static-latency queue and the OrderManager race tolerance already committed give the modes realistic timing without additional plumbing.
- **Backtest matching semantics — trade-driven, not book-crossing.** The Phase 4 MVP originally used book-crossing fills (strategy resting order fills when recorded best bid/ask crosses its price). The chain-log replay produced sustained crossed-book states from temporally-inconsistent bid/ask updates, causing runaway fake fills (WETHUSDC 2026-06-29 1hr window: 213 artifact fills, +50 WETH position). Refactored to **trade-driven**: fills come from recorded `TradeUpdate`s only, budgeted FIFO across qualifying resting orders. `sanitize_crossed_book` clears external state when `bid >= ask` so IOCs prefer to expire over crossing a stale snapshot. Documented in `strategy_backtest`'s end-of-run diagnostics (`trades_observed`, `fills_emitted`, `crossed_book_clears`).
- **Backtest static action latency.** `SimulatedVenue::with_latency_ns` queues strategy submit/cancel requests and drains them into the matching engine only when a book/trade update at the effective timestamp arrives. Default 200ms in `strategy_backtest`; disabled (0) in unit tests that need instantaneous behavior. Realistic for chain venues; makes cancel-vs-fill and cross-race-window semantics honest. Outbound latency (fill events → strategy) and per-request-type jitter remain Phase 6 refinements.
- **Replay determinism vs floating-point.** Avoid summing fills in non-deterministic order. Use ordered iteration (BTreeMap, already standard in algo-trading); avoid HashMap in any path that feeds back into engine state.
- **Channel capacity tuning.** Current kuru-mm-rust uses 8192 broadcast capacity. With MPSC + bounded channel, sizing should reflect peak burst rate (estimate from telemetry). Add per-channel queue-depth metrics.
- **Per-venue circuit breakers.** Define explicit thresholds for halt vs degrade: PersistentRateLimit hits > N in window → halt that venue but continue others. Recover automatically only on `SilenceRecovered`/`Reconnected`; require operator intervention on `PersistentRateLimit`.
- **Order ID coordination.** `OrderManager` generates `client_order_id` from a single nonce. For multi-venue under high throughput, ensure no collisions across venues — the current format includes `strategy_id|actor_id|side|nonce` so this is fine, but verify under load.
- **Replay-the-day for safety changes.** Whenever a safety guard is changed, replay the previous N days of journals through the new code as a regression check. This is the algo-trading equivalent of staging.
- **Backtest fidelity caveats — document them.** A simulator can never perfectly reproduce live (latency, partial fills, adversarial flow). State explicitly which behaviors are not simulated so research conclusions are interpreted correctly.
- **Configuration validation.** Extend `crates/config/src/validation.rs` to validate multi-venue configs: every instrument referenced has a venue, every venue is supported, rate-limit parameters are sane, drawdown thresholds finite.
- **Post-trade record extension.** Add `venue_id` field to `ActionRecord` and `FillRecord` so multi-venue runs are analyzable.

## Open questions (still to resolve)

1. **Cutover style** — per-venue (Kuru first, then Lighter, then HL), per-market (one market end-to-end, then next), or by config flag (run both bots, gradually shift traffic)? Decide before Phase 11.
2. **Influx / Slack schemas** — keep current measurement schemas verbatim or rationalize? The existing `strategy_state` measurement is already multi-venue-aware; reusing it would preserve dashboards. Decide before Phase 10.
3. **Backtest fidelity scope** — does the simulator need to model gas costs, transaction inclusion uncertainty, or chain reorgs for Kuru? Default assumption: no — model as instantaneous fills with fixed latency. Revisit if backtest PnL diverges from production attribution.
4. **Drawdown mode wiring across venues** — `StrategyMode::Stopped` today applies globally. Multi-venue may want per-venue halt (e.g. halt Lighter, keep Kuru live). Decide on `Mode` granularity before Phase 8.
