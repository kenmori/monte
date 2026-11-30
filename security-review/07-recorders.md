# Recorders and market data parsers

This file has the findings with the prefix `REC` of the security review of commit `471d225f`. [README.md](README.md) has the summary, the method, and the meaning of each field.

| ID | Severity | Status | Finding |
| --- | --- | --- | --- |
| [REC-01](#rec-01) | High | Verified | On-chain recorders accept finality, headers, and logs from one RPC endpoint and publish them as valid with no independent check |
| [REC-02](#rec-02) | High | Not verified | A Crystal fill that comes before its placement log leaves a phantom order in the published book |
| [REC-03](#rec-03) | High | Not verified | The Databento live session uses TCP with no encryption and no gateway authentication |
| [REC-04](#rec-04) | Medium | Verified | A dust swap makes the UNIV3 and UNIV4 recorder publish a trade at a price that the attacker selects |
| [REC-05](#rec-05) | Medium | Verified | Binance and Bybit minute book images stamp a frozen book with the current time and release the stale-feed hold |
| [REC-06](#rec-06) | Medium | Verified | The feed age check for off-chain venues uses only the recorder receive time, so a delayed venue stream stays valid |
| [REC-07](#rec-07) | Medium | Verified | Dust liquidity positions make the UNIV3 and UNIV4 recorder read and store every initialized tick, on the recording task |
| [REC-08](#rec-08) | Medium | Verified | The Bybit recorder publishes block trades and RPI trades as order-book trades, and the Engine clears each level that the trade price crosses |
| [REC-09](#rec-09) | Medium | Verified | The on-chain recorder core keeps each row of the open window in memory, and an on-chain participant sets the row count |
| [REC-10](#rec-10) | Medium | Not verified | A Perpl clearing or position-close log in a taker request makes the recorder remove a different maker order that is filled in part |
| [REC-11](#rec-11) | Medium | Not verified | A backfill from the ClickHouse mirror records mirror rows as chain data with no cross-check |
| [REC-12](#rec-12) | Medium | Not verified | The Crystal book walk runs on the recording task, and resting orders set its duration |
| [REC-13](#rec-13) | Medium | Not verified | One log that a venue cannot decode stops the on-chain recorder for all markets, and each restart reads the log again |
| [REC-14](#rec-14) | Low | Verified | A caller-chosen Perpl expiryBlock at or above 2^63 makes a segment unreadable for replay |
| [REC-15](#rec-15) | Low | Verified | A first live run of the Perpl or Crystal recorder starts from an empty book, and consumers accept the incomplete book as valid |
| [REC-16](#rec-16) | Low | Verified | A look-alike contract or token gets the canonical instrument ID, because names come from token symbols and KURU markets have no registry check |
| [REC-17](#rec-17) | Low | Verified | A silent monadNewHeads websocket stops on-chain recording with no error and no restart |
| [REC-18](#rec-18) | Low | Verified | KURU2 recorder publishes the fill of an order that is not in its book without the order ID, and the strategy process then does not record the fill |
| [REC-19](#rec-19) | Low | Verified | RPC and ClickHouse answers have no size limit, so a malicious endpoint can use all recorder memory |
| [REC-20](#rec-20) | Low | Verified | Recorders and data tools load .env from the working directory or a parent directory, and accept generic and clear-text endpoint settings |
| [REC-21](#rec-21) | Low | Verified | Recorders do not check venue sequence numbers, so a lost book message leaves a wrong book valid |
| [REC-22](#rec-22) | Low | Verified | The OKX recorder does not check prevSeqId or checksum, and no later book image corrects the book |
| [REC-23](#rec-23) | Low | Verified | The Perpl recorder does not compare its live book with the chain |
| [REC-24](#rec-24) | Low | Verified | The rotating writer takes the segment window from the row timestamp with no check against the local clock, and Databento rows carry the vendor timestamp |
| [REC-25](#rec-25) | Low | Verified | The websocket helper has no handshake or idle time limit and no TCP keepalive, and some recorders have no silence limit |
| [REC-26](#rec-26) | Low | Verified | Venue text goes into error logs without a size limit and without an escape |
| [REC-27](#rec-27) | Low | Verified | Venue websocket messages, REST replies, and writer queues have no byte limit, and recorder units have no memory limit |
| [REC-28](#rec-28) | Low | Verified | A native ID from the recorded instruments file becomes a directory name without a path check |
| [REC-29](#rec-29) | Low | Verified | After a restart the Binance recorder publishes trades before it has a book and sends no book-lost marker |
| [REC-30](#rec-30) | Low | Verified | Diagnostic keys from caller-chosen values grow with no limit and go to the log, the spool, and Postgres |
| [REC-31](#rec-31) | Low | Verified | KURU2 recorder publishes more size than the venue shows for orders with minSizeAfterBlock, and a failed book check only writes a log line |
| [REC-32](#rec-32) | Low | Verified | Order-keyed recorders scan all resting orders for each record and write all orders and bands in each snapshot, with no limit |
| [REC-33](#rec-33) | Low | Verified | Perpl checkpoint and archive files have no integrity check, and temporary files have fixed names |
| [REC-34](#rec-34) | Low | Verified | The Binance snapshot fetcher has no request budget and does not obey Retry-After |
| [REC-35](#rec-35) | Low | Verified | The Lighter recorder can publish a level update as a full book snapshot |
| [REC-36](#rec-36) | Low | Verified | The OKX recorder drops the subscribe venue snapshot when its venue time is older than the start lookback |
| [REC-37](#rec-37) | Low | Verified | UNIV3 and UNIV4 recorder panics when a swap moves a pool to the minimum tick, then fails again at each restart |
| [REC-38](#rec-38) | Info | Verified | The ClickHouse client does not escape the backslash in SQL string literals |
| [REC-39](#rec-39) | Info | Verified | UNIV4 selects the pool of a log by the pool ID topic only and does not compare the log address with the pool manager |
| [REC-40](#rec-40) | Info | Verified | Venue book fields are accepted without a presence check or a range check |

<a id="rec-01"></a>
### REC-01 · High · On-chain recorders accept finality, headers, and logs from one RPC endpoint and publish them as valid with no independent check

- Severity: High. Status: Verified. Category: trust-in-external-data.
- Components: KURU2, UNIV3, and UNIV4 recorders (crates/market_data/src/kuru2, crates/market_data/src/clmm) with the shared on-chain engine
- Locations: `crates/market_data/src/onchain/source.rs:143`, `crates/market_data/src/onchain/engine.rs:643`, `crates/market_data/src/kuru2/venue.rs:226`, `crates/market_data/src/kuru2/book.rs:327`, `crates/market_data/src/clmm/venue.rs:369`, `crates/market_data/src/clmm/venue.rs:378`, `crates/market_data/src/kuru2/archive.rs:115`, `crates/market_data/src/onchain/resolve.rs:134`

**Attacker.** A malicious or compromised RPC provider. An attacker on the network path, if the operator sets an http or ws URL. A wrong ClickHouse mirror, for the backfill that makes the first KURU2 book snapshot.

**Preconditions.** The attacker controls the responses of the endpoint in RPC_URL (or KURU2_RPC_HTTP_URL). The default endpoint is the public endpoint https://rpc.monad.xyz. A strategy trades KURU2 and reads its maker fills from the KURU2 live stream. The documentation gives this as the design (docs/venues/order-entry/kuru2.md:82).

**Attack path.**

1. The KURU2 recorder calls RpcLogSource::logs (crates/market_data/src/onchain/source.rs:134). It sends eth_getLogs and accepts the result.
2. The RPC returns a TradesPacked log. The log has the address of a recorded market. The record has the order ID of a resting order of the strategy.
3. Engine::apply takes the block hash and the timestamp from the log itself (block_ref_from_logs, engine.rs:643 and engine.rs:785).
4. Kuru2Venue::apply_block (kuru2/venue.rs:196) matches only log.address, decodes the log, and calls Kuru2Book::apply.
5. Kuru2Book::apply_trade (kuru2/book.rs:321) makes a Kuru2TradeOrderUpdate. The order ID and the maker account ID come from the record. The engine publishes the update on the live stream.
6. The strategy process matches the update to its order by instrument and venue order ID (crates/runtime/src/lib.rs:149) and records a fill.
7. The same RPC supplies the pool state that PoolVenue::seed and PoolVenue::verify accept (clmm/venue.rs:286 and :369), the market definitions (scales and decimals), and the getL2Book check.

**Impact.** The attacker forges or removes maker fills. The position of the strategy becomes wrong. The attacker forges the book and the trades of KURU2, UNIV3, and UNIV4. A strategy then quotes on false data. Fund loss is possible. The archive keeps the false data, and a KURU2 restart seeds its book from that archive.

**Evidence.**

- `crates/market_data/src/onchain/source.rs:143`: `` `let request = || self.rpc.rpc::<Vec<RpcLog>>("eth_getLogs", json!([&filter]));` crates/market_data/src/onchain/engine.rs:643 `let block = match block_ref_from_logs(number, &logs) {` crates/market_data/src/kuru2/book.rs:327-328 `order_id: record.order_id,` `maker_account_id: record.user_id,` crates/market_data/src/clmm/venue.rs:378 `book.reset(chain)?;` (the state from the RPC replaces the state from events) crates/market_data/src/kuru2/archive.rs:115 `.unwrap_or_else(|_| "https://rpc.monad.xyz".to_owned()),` crates/runtime/src/lib.rs:156-157 `&order.instrument == update.instrument()` `&& order.venue_order_id.as_ref() == Some(venue_order_id)` ``

**Existing mitigations.** The default URLs use TLS. ensure_rpc_chain checks the chain ID (clmm/run.rs:27), but the same RPC gives the answer. Each venue matches the log address or pool ID to the recorded instruments. The proposed channel compares receipt blooms with the header bloom (onchain/proposed_logs.rs:91-100), for completeness only and from the same RPC. The recorder records finalized blocks only. This review found no second data source in the recorder path.

**Recommendation.** Use two independent endpoints. One of them can be an own node. Compare the logs of each finalized block before publication. Refuse http and ws URLs unless an explicit setting permits them. Do not use a public shared endpoint as the default for a recorder that supplies fills. In the strategy process, reconcile KURU2 fills and position with on-chain account state through a different endpoint. Compare ClickHouse backfill data with an RPC sample before a snapshot from it becomes the seed.

**Verification.** 3 of 3 verifier checks confirm the weakness. 3 reviewers reported it independently. Correction from a verifier: 1. Attack path, step 5. Add a condition. The recorder emits a fill update only when its book holds the order ID and the record is not passive (crates/market_data/src/kuru2/book.rs:280-296). For an unknown order, it emits a public trade only, and the strategy records no fill. The RPC also supplies the `BookUpdatesPacked` record that rests the order. Thus the condition does not stop the attacker. `apply_trade` starts at book.rs:268. Line 321 is the constructor call. 2. Attack path, step 6. Add the acceptance rules. The forged record must have the side of the order and a quantity not more than the remaining quantity (crates/execution/src/transitions.rs:157-168). A record that fails these rules returns an error, and the strategy process stops. That is a denial of service. No code compares the fill price or the fee with the order. The attacker thus also controls the PnL that the drawdown rules use (`drawdown_reduce`, `drawdown_shutdown`). 3. Existing mitigations. The sentence "The recorder records finalized blocks only" is correct only for segments and for the `default` channel. The same recorder publishes the proposed channel from proposed blocks (crates/market_data/src/onchain/run.rs:182-187). A strategy with `onchain_blocks: proposed` takes its KURU2 maker fills from that channel (crates/config/src/lib.rs:100-103; crates/runtime/src/bin/algo_mm_bot.rs:2101-2104). A resync does not retract the trades of an abandoned proposal. The trades of the finalized blocks that the resync replaces do not reach the channel (crates/market_data/src/onchain/speculative.rs:27-28 and :336-343; docs/reference/market-data-spec/onchain-engine.md:189-193). Maker fills can thus be wrong on that channel also with an honest RPC. 4. Impact. Make the limits clear. The attacker cannot sign or withdraw. The loss is a trading loss. The strategy trades on a false position, a false PnL, or a false book. The account balance and the optional order caps limit the loss. A removed fill has one partial detector. When a receipt refuses a cancel as `order already filled` and no fill arrives in 60 s, the strategy process starts a graceful shutdown (crates/runtime/src/bin/algo_mm_bot/live.rs:487-499). That receipt comes from the `RPC_URL` of the strategy process (crates/venues/src/kuru/mod.rs:1516-1518). A forged fill has no detector. The position stays wrong until the next start reads the account. 5. Recommendation. Make the control in the strategy process the primary control. Compare the position with the AccountCore base balance at a regular interval. Go to `Stopped` mode on a difference. Use an endpoint that the recorder does not use. The balance read already exists each 30 s (crates/runtime/src/wallet_telemetry.rs:108-147), but no code compares it with the position. This control also covers the receipts path of the strategy process and the NATS hop. It adds no latency to the live stream. A comparison of two endpoints before publication adds latency to each block of the `default` channel. Do that comparison after publication, and hold the Feed invalid on a difference. Also reject a market data fill whose price differs from the price of the order. Keep the other recommendations of the finding. 6. Component. `RpcLogSource` and the engine are shared code. The same trust applies to the other on-chain recorders that use the engine (docs/reference/market-data-spec/onchain-engine.md:3-5). Correction from a verifier: 1. Attack path, step 5. Add a condition. The recorder makes a fill update only for a record that is not passive and for an order ID that its book holds (crates/market_data/src/kuru2/book.rs:280-296). For an unknown order, it publishes a trade only, and the strategy records no fill. The condition does not stop the attacker, because the RPC also supplies the `BookUpdatesPacked` record that rests an order. `apply_trade` starts at book.rs:268. Line 321 is the constructor call. 2. Attack path, step 6. Add the acceptance rules: same side as the order, and quantity not more than the remaining quantity (crates/execution/src/transitions.rs:157-168). A record that fails a rule returns an error, and the strategy process stops (crates/runtime/src/bin/algo_mm_bot/live.rs:177-186). This is a denial-of-service variant. No code compares the fill price with the order price (transitions.rs:129). Thus the attacker also sets the PnL of the forged fill. 3. Existing mitigations. The sentence "The recorder records finalized blocks only" is correct only for segments and for the `default` channel. The proposed channel publishes proposed blocks from `eth_getBlockReceipts` of the same RPC (crates/market_data/src/onchain/run.rs:183-187 and :258, crates/market_data/src/onchain/proposed_logs.rs:58-61). The bloom check uses the bloom values that the RPC sends. It does not calculate a bloom from the logs (proposed_logs.rs:91-100). A strategy uses this channel only with `onchain_blocks: proposed` (crates/config/src/lib.rs:95-104, crates/runtime/src/bin/algo_mm_bot.rs:2101-2104). A resync does not retract a trade (crates/market_data/src/onchain/speculative.rs:27-28). 4. Impact. State the limits. The attacker cannot sign and cannot withdraw. The loss is a trading loss. The strategy trades on a false position, a false PnL, or a false book. One forged fill is not more than the remaining quantity of one order, but the attacker can do it again for each new order. The account balance and the order caps limit the loss. The position stays wrong until a restart reads the account (crates/runtime/src/venue_position.rs:47-50). A removed fill has the one partial detector at crates/runtime/src/bin/algo_mm_bot/live.rs:487-499. A forged fill has no detector. 5. Severity by attacker. RPC provider: high. Network path: medium, because the operator must set an http or ws URL. ClickHouse mirror: medium, because the operator must set `CLICKHOUSE_URL` and `END_BLOCK` (crates/market_data/src/kuru2/archive.rs:132-143). 6. Locations. Add crates/market_data/src/kuru2/book.rs:287, crates/execution/src/transitions.rs:129, crates/runtime/src/bin/algo_mm_bot/kuru_live.rs:243-264, crates/market_data/src/onchain/proposed_logs.rs:91-100, and crates/market_data/src/evm_rpc.rs:46-56. 7. Recommendation. Keep the recommendation of the finding. Add three controls. In the strategy process, compare the position with the base balance of the account at a regular interval, through an endpoint that the recorder does not use, and stop on a difference. Compare the price of a market data fill with the price of the order, and stop on a difference. Make a `getL2Book` difference or a CLMM state difference hold the Feed invalid, not only print a message. Change docs/quickstart.md:122-125 and docs/operations/deployment.md:159-161 to tell operators to use an endpoint that they trust for a recorder that supplies fills. Correction from a verifier: 1. Attacker variants have different severities. The malicious or compromised RPC provider variant is high. The network path variant needs an operator who sets an http or ws URL, which is not the default; this variant is medium. The ClickHouse variant needs `CLICKHOUSE_URL` and `END_BLOCK` together (crates/market_data/src/kuru2/archive.rs:132-141), which is an operator opt-in for a bounded backfill; this variant is medium or low. 2. State the impact as indirect. The forged fill changes the position of the strategy and frees an order slot. The position limits then act on a false position. Fund loss needs a second step: a market participant trades against the quotes that result. The order caps and the Quoter limits bound each step, but the attacker can repeat the step until a restart. 3. Add context about the trust boundary. The strategy process already trusts its own `RPC_URL` for receipts, taker fills, order acknowledgements, and the startup account read (docs/venues/order-entry/kuru2.md:192, crates/venues/src/evm/fees.rs:31-36). The strategy process has no default for `RPC_URL`. The new exposure from the recorder is the default public shared endpoint, and one recorder that supplies fills and book data to every strategy on the host. 4. Correct one mitigation. The text "The recorder records finalized blocks only" is not complete: the shared engine also has a proposed channel (crates/market_data/src/onchain/proposed_logs.rs:91-100). The same RPC supplies that channel. 5. Add to the recommendation: make the KURU2 `getL2Book` difference and the CLMM state difference hold the feed invalid or stop the recorder, not only print a message. Add a periodic comparison of the strategy position with the account balance during a run, not only at startup. Change docs/quickstart.md:124 and docs/operations/deployment.md:159-161 to tell operators to use an endpoint that they trust for a recorder that supplies fills.

<a id="rec-02"></a>
### REC-02 · High · A Crystal fill that comes before its placement log leaves a phantom order in the published book

- Severity: High (as reported). Status: Not verified. Category: trust-in-external-data.
- Components: Crystal recorder: per-order normalizer (live stream, book snapshots, archive, replay)
- Locations: `crates/market_data/src/crystal/normalize.rs:346`, `crates/market_data/src/crystal/normalize.rs:268`, `crates/market_data/src/crystal/venue.rs:257`, `crates/market_data/src/crystal/event_book.rs:73`, `crates/market_data/src/crystal/order_events_tests.rs:59`

**Attacker.** A market participant on Crystal. The attacker controls the maker side and the taker side of one transaction.

**Preconditions.** 1. The router emits the Fill of a new order before the buffered OrdersUpdated entry that places this order. The repository documents this log order (crates/market_data/src/crystal/event_book.rs:73), and its synthetic fixture contains it (tests/fixtures/crystal_event_book.json, block offset 110). I did not read the contract source. This condition is not confirmed on mainnet. 2. A self-trade is possible. The recorded mainnet transaction in tests/fixtures/crystal_monusdc_2026-09-20_061250_062250.json has the same owner topic on the Fill (maker) and on the Trade (taker).

**Attack path.**

1. In one router call, the attacker places limit order X at a price inside the spread. In the same call, the attacker fills X fully with a taker order.
2. The transaction has the Fill log for X first. The OrdersUpdated entry that places X follows. The entry holds the initial size.
3. CrystalVenue::apply_block (crates/market_data/src/crystal/venue.rs:257) applies the events in log order.
4. CrystalBookState::normalize_event gets the Fill. X is not in the book. The function publishes a trade only and returns (crates/market_data/src/crystal/normalize.rs:346-355).
5. normalize_event gets the Place entry. insert adds X with the initial size (normalize.rs:268). The recorder publishes an OrderPlaced update.
6. X does not exist on the chain. X stays in the recorder book, in the minute book snapshots, in the archive, and in each consumer Feed.

**Impact.** The live stream shows an order that does not exist. The attacker selects the side, the price, and the size. The cost is the fee of a self-trade and gas. A strategy that prices from the Crystal book gets a forged best price and a forged depth. The attacker can then trade against the moved quotes. The phantom stays until a trade or a new resting order crosses it, or until the consumer seeds again. Replay and strategy simulation show the same phantom. When X is filled in part only, the book shows the filled part as extra size until the next event for X.

**Evidence.**

- `crates/market_data/src/crystal/event_book.rs:73`: `` `/// OrdersUpdated is buffered and may follow fills of newly placed orders.` crates/market_data/src/crystal/normalize.rs:346-347 `let tracked = self.orders.contains_key(&key);` `if !tracked {` crates/market_data/src/crystal/normalize.rs:350 `updates.push(MarketDataUpdate::trade_update(` and normalize.rs:354 `return;` crates/market_data/src/crystal/normalize.rs:268 `self.insert(side, price_raw, order_id, size_raw);` crates/market_data/src/crystal/order_events_tests.rs:59-60 `// same way EventBook does: an order can be filled in the same block it` `// is placed, so intermediate log-order balances may go negative.` docs/reference/market-data-spec/onchain-engine.md:204-205 `No consumer is re-seeded for the` `repair itself` Check that I did: the script /tmp/claude-1000/-home-ubuntu-algo-trading/70059263-c4d0-423b-9b6d-9fee4b9400db/scratchpad/secreview/perpl-crystal-recorders/crystal_level.py applies the rules of normalize.rs to the fixture. After block offset 110, the level oracle holds 3000000000000000000 at raw price 22000000. The per-order rules hold 5000000000000000000. ``

**Existing mitigations.** The stale-order rule removes the phantom when a trade or a new resting order crosses it (crates/market_data/src/crystal/normalize.rs:248). CrystalVenue::verify replaces the recorder book with a chain walk at each window boundary (crates/market_data/src/crystal/venue.rs:306-317). This repair changes the recorder book and the subsequent book snapshots only. A seeded consumer ignores book snapshots (docs/architecture/feed-validity.md:15).

**Recommendation.** Make the normalizer correct for this log order. Keep the fills of untracked orders for the current transaction. When the placement entry arrives, insert the remaining size, or insert nothing when the remaining size is zero. Add a normalizer test from fixture block offset 110. Start a new publisher session when verify finds a difference, so that consumers seed again. Confirm the log order against the contract source.

**Verification.** 2 of 2 verifier checks confirm the weakness. Verification is not complete.

<a id="rec-03"></a>
### REC-03 · High · The Databento live session uses TCP with no encryption and no gateway authentication

- Severity: High (as reported). Status: Not verified. Category: network-transport.
- Components: Databento recorder (crates/market_data/src/databento.rs)
- Locations: `crates/market_data/src/databento.rs:150`, `crates/market_data/src/databento.rs:230`, `crates/market_data/src/databento.rs:526`, `crates/market_data/src/databento.rs:558`, `crates/market_data/src/databento/config.rs:139`, `Cargo.toml:53`, `Cargo.lock:674`, `docs/venues/market-data/databento.md:138`

**Attacker.** An attacker on the network path between the Databento recorder and the Databento live gateway. An attacker who can change the DNS answer for the gateway name has the same position.

**Preconditions.** A host runs `databento_recorder`. A strategy reads a `DB.*` instrument from the live stream. The attacker can intercept or redirect the TCP connection to gateway port 13000.

**Attack path.**

1. `App::run_loop` builds the client with `LiveClient::builder().key_from_env().dataset(...).build()` (crates/market_data/src/databento.rs:150-156).
2. The workspace enables only the `live` feature of the `databento` crate (Cargo.toml:53). The lock file shows no TLS library in the dependencies of that crate (Cargo.lock:674-687). The published crate source opens a plain TCP connection to `<dataset>.lsg.databento.com:13000`.
3. The attacker answers as the gateway and sends a challenge. The client sends `auth=<SHA-256 of challenge and key>-<last five key characters>` in clear text. The client does not authenticate the gateway.
4. The attacker reads the clear-text subscription. The attacker sends a symbol mapping for each raw symbol. `SymbolCheck::on_record` accepts each mapping (crates/market_data/src/databento/config.rs:139-144).
5. The attacker sends forged `Mbp1Msg`, `Cmbp1Msg`, or `TradeMsg` records. `App::run_loop` gives each record to `handle_mbp1`, `handle_cmbp1`, or `handle_trade` (databento.rs:230-235).
6. `MarketRuntime::live_updates_for_event` makes a `BookSnapshot` from the forged levels (databento.rs:519-526). `publish_live_event` publishes the envelope (databento.rs:558-573). The writer archives the row.
7. A strategy process applies the envelope as a valid book of the `DB.*` instrument.

**Impact.** The attacker controls the best bid, the best ask, the trades, and the timestamps of each Databento instrument on the live stream and in the archive. A strategy that prices from such an instrument sends orders at prices that the attacker selects. This can cause direct fund loss. The attacker can also relay the challenge of the real gateway and then control an authenticated session of the account. The last five characters of the API key are visible on the network.

**Evidence.**

- `crates/market_data/src/databento.rs:150-154`: `` `let mut client = LiveClient::builder()` / `.key_from_env()` / `.dataset(self.config.dataset.as_str())` / `.build()`. Cargo.toml:53 `databento = { version = "0.61", default-features = false, features = ["live"] }`. Cargo.lock:678-687 gives the dependencies of `databento` 0.61.0: `bon`, `dbn`, `hex`, `sha2 0.11.0`, `thiserror 2.0.18`, `time`, `tokio`, `tracing`. No TLS library is in this list. crates/market_data/src/databento.rs:230-231 `if let Some(mbp1) = record.get::<Mbp1Msg>() {` / `self.handle_mbp1(&symbol_map, mbp1)?;`. crates/market_data/src/databento.rs:526 `vec![LiveMarketDataUpdate::BookSnapshot { bids, asks }]`. Outside the repository, the published crate source (0.61.0) has `TcpStream::connect(protocol::determine_gateway(&dataset))` in src/live/client.rs and `auth={encoded_response}-{bucket_id}|dataset={dataset}|...` in src/live/protocol.rs. I read a local copy of that source. I did not check the copy against the lock file checksum. ``

**Existing mitigations.** The feed validity checks (stale, crossed, gapped) apply to `DB.*` feeds. They do not detect a forged price that does not cross the book. The API key itself does not go on the wire. I found no control for the transport. docs/venues/market-data/databento.md does not tell the operator about this limit.

**Recommendation.** Do not let a strategy price from a `DB.*` feed until the path to the gateway is protected. Run the Databento recorder only through a private link or an encrypted tunnel that ends at a trusted point near the gateway. Write this limit in docs/venues/market-data/databento.md. As a second control, add a price plausibility check for `DB.*` feeds.

**Verification.** 3 of 3 verifier checks confirm the weakness. Verification is not complete. 3 reviewers reported it independently.

<a id="rec-04"></a>
### REC-04 · Medium · A dust swap makes the UNIV3 and UNIV4 recorder publish a trade at a price that the attacker selects

- Severity: Medium. Status: Verified. Category: trust-in-external-data.
- Components: crates/market_data/src/clmm/book.rs (PoolBook::trade)
- Locations: `crates/market_data/src/clmm/book.rs:107`, `crates/market_data/src/clmm/book.rs:169`, `crates/market_data/src/clmm/book.rs:175`

**Attacker.** A market participant. Any account can swap on a recorded pool.

**Preconditions.** The attacker pays gas and one raw unit of the quote token. A consumer uses the trade price of a UNIV3 or UNIV4 instrument, for example a signal that holds the last trade price or a price impulse that has no size weight.

**Attack path.**

1. The attacker swaps for an exact output of a very small base amount, for example 1 raw unit of currency0. The pool rounds the input up to 1 raw unit of currency1.
2. The Swap event has amount0 = 1 and amount1 = -1 (UNIV4 signs).
3. PoolBook::apply calls PoolBook::trade (clmm/book.rs:107).
4. PoolBook::trade divides each raw amount by its decimal scale and publishes quote / base (clmm/book.rs:173-175). For decimals 18 and 6 the price is 10^12. The pool price is about 0.02.
5. PoolVenue::apply_block returns the trade. The engine archives it and publishes it on the live stream.
6. With a larger dust output the attacker sets any price above the pool price. A dust sale that returns 1 raw quote unit gives about half of the pool price.

**Impact.** Signals that read the trade price of these instruments get a value that the attacker selects. A strategy that uses such a signal can quote at a wrong price. Replay, signal sampling, and market stats read the same false trade from the archive. The drawn book does not change.

**Evidence.**

- `crates/market_data/src/clmm/book.rs:169`: `` `if amount0 == 0 || amount1 == 0 {` crates/market_data/src/clmm/book.rs:173-175 `let base = amount0.unsigned_abs() as f64 / self.base_scale();` `let quote = amount1.unsigned_abs() as f64 / self.quote_scale();` `Some(TradeUpdate::new(timestamp_ns, side, quote / base, base))` docs/venues/market-data/univ4.md:196-197 expects an error of only "a few percent". ``

**Existing mitigations.** A swap with a zero amount on one side prints no trade. The trade size is the true dust size, thus signals with a size weight change very little. The documentation mentions dust rounding.

**Recommendation.** Limit the printed price to the range between the pool price before the swap and the pool price after the swap, adjusted for the fee. As an alternative, calculate the price from these two pool prices. Do not publish a trade when the base amount or the quote amount is below a minimum number of raw units.

**Verification.** 2 of 2 verifier checks confirm the weakness. Correction from a verifier: Step 2: the exact raw amounts come from the pool contract, which is not in this repository. The pool rounds the input up and also rounds the fee up, so the quote amount for a 1-unit output is probably 2 raw units, not 1. The result is the same class of price (about 1e12 times the token-unit ratio). Add crates/market_data/src/clmm/venue.rs:320-333 (the trade goes to the archive row and to the live updates) and crates/signals/src/signals/trade_attr_impulse.rs:65 (the consumer with no size weight) to the locations. State that the impact needs a strategy config that reads an unweighted trade price (TradeAttrImpulse `price`, or `min_price` / `max_price`) of a UNIV3 or UNIV4 instrument. State that no UNIV instrument can be traded or simulated, so the effect goes only through signals. The severity stays medium because of this precondition. Correction from a verifier: 1. Attack path step 2: the pool also rounds the fee up, thus the quote amount is probably 2 raw units and not 1. The printed price is then 2 x 10^12. The conclusion does not change. 2. Existing mitigations: a size weight does not protect the first sample. After a start or after an invalidation, VolumeClockedEMA in its default form emits the dust price in full (crates/signals/src/signals/volume_clocked_ema.rs:123), and the value then decays only with traded volume. WeightedEMA emits the dust price until the next trade of normal size. 3. Impact: say that a trade on these venues does not change the Feed book, because trade evidence applies only to order-by-order venues (crates/engine/src/market_data_engine.rs:873). Say that no config in the repository reads a UNIV trade price, and that the documented source for the pool price is BookField near_price (docs/venues/market-data/univ4.md:167). 4. Recommendation: also correct docs/venues/market-data/univ4.md:196, because the error has no upper limit.

<a id="rec-05"></a>
### REC-05 · Medium · Binance and Bybit minute book images stamp a frozen book with the current time and release the stale-feed hold

- Severity: Medium. Status: Verified. Category: risk-control-bypass.
- Components: Binance recorder (diff stream); Bybit recorder; Shared recorder websocket; Strategy feed silence check and feed age check (algo_mm_bot)
- Locations: `crates/market_data/src/binance/diff_book.rs:307`, `crates/market_data/src/binance/diff_book.rs:334`, `crates/market_data/src/bybit/mod.rs:342`, `crates/market_data/src/binance/mod.rs:271`, `crates/market_data/src/recorder_websocket.rs:173`, `crates/runtime/src/bin/algo_mm_bot/feed_silence.rs:80`, `crates/runtime/src/bin/algo_mm_bot.rs:1607`, `crates/runtime/src/bin/algo_mm_bot/live.rs:837`

The Binance recorder (diff stream) and the Bybit recorder publish a book image each minute from a timer that is independent of the venue socket. The image carries the current time as its event time and its receive time. When the venue connection stops without a close, the recorder continues to publish images of the frozen book, and each image resets the silence timer of the strategy and clears the stale flag. The strategy then quotes against a book that does not change, for approximately 30 s in each minute.

**Attacker.** An attacker on the network path between the prod host and the venue who drops the packets of the venue connection and sends no TCP reset. A venue that stops a stream but keeps the connection open causes the same condition. A plain network fault causes the same condition with no attacker.

**Preconditions.** The Binance recorder uses the diff stream, which is the default, or the host runs the Bybit recorder. The recorder book of the instrument is in sync. A strategy reads the instrument with the default feed limits (30 s silence, 2 s fresh).

**Attack path.**

1. The attacker drops all packets of the venue connection of the recorder. No FIN or RST arrives.
2. The recorder loop waits in `ws.next()` with no receive timeout (crates/market_data/src/binance/mod.rs:271, crates/market_data/src/bybit/mod.rs:192). `connect_websocket` sets only `TCP_NODELAY` on the socket (crates/market_data/src/recorder_websocket.rs:173-175). The Binance recorder writes to the socket only to answer a venue ping, so TCP reports no error and the process stays alive.
3. At the next UTC minute, `tick_diff_books` publishes the stored book with `now_ns` (crates/market_data/src/binance/diff_book.rs:299-317), or `write_due_images` does the same for Bybit (crates/market_data/src/bybit/mod.rs:331-352). The envelope has the current time as `event_ts_ns` and `received_ts_ns`.
4. The strategy calls `FeedSilence::heard` for the envelope, which resets `last_heard_ns` and clears `silent` (crates/runtime/src/bin/algo_mm_bot/feed_silence.rs:80-82).
5. `update_feed_age` calculates an age near zero from the packet time and clears the stale flag, because the age is below `FRESH_FEED_AGE_NS` (crates/runtime/src/bin/algo_mm_bot.rs:1607-1611). `is_unexpected_snapshot` drops only snapshots of order-by-order venues, so the image passes.
6. The strategy quotes against the frozen book until 30 s after the image. `FeedSilence::hold_silent` then marks the feed stale and the strategy cancels its orders.
7. The cycle repeats each minute: 30 s valid, then 30 s held. The first interval can be approximately 60 s, because an image that arrives before the 30 s limit resets the silence timer before the first hold.

**Impact.** The stale-feed hold stops for approximately 30 s in each minute while the reference book does not change. The strategy prices orders from old venue prices, and other market participants can trade against these orders when the market moves. The position limits of the strategy are the maximum loss. On Binance the condition has no end. On Bybit the recorder sends a ping each 20 s and does not check for the reply, so only the TCP retransmission limit of the kernel ends the connection (approximately 15 minutes with Linux defaults). The recorder process does not exit, so the service manager does not restart it. The recorder also archives the frozen images as valid rows, and the segment continues to grow, so an alert on a segment that does not grow does not operate.

**Evidence.**

- `crates/market_data/src/binance/diff_book.rs:307`: `let (bids, asks) = diff_book.book.image();` The image comes from the stored book. The conditions before it (lines 299-306) are only the timer and a book in sync. No condition asks if a venue message arrived after the previous image.
- `crates/market_data/src/binance/diff_book.rs:334`: `timestamp_ns: timestamp_ns.unwrap_or(received_timestamp_ns),` The caller passes `now_ns` as the receive time and `None` as the event time, so the two envelope times are the current time.
- `crates/market_data/src/bybit/mod.rs:342`: `timestamp_ns: now_ns,` The Bybit minute book image has the same stamp. Line 343 sets `received_timestamp_ns: now_ns`.
- `crates/market_data/src/recorder_websocket.rs:175`: `socket.set_nodelay(true)?;` This is the only socket option. The venue socket has no TCP keepalive, no `TCP_USER_TIMEOUT`, and no idle check.
- `crates/runtime/src/bin/algo_mm_bot/feed_silence.rs:82`: `feed.silent = false;` Each envelope, the recorder-made image included, resets the silence timer (line 81) and clears the silent state.
- `crates/runtime/src/bin/algo_mm_bot.rs:1609`: `true => age_ns >= FRESH_FEED_AGE_NS,` A stale feed becomes fresh when data arrives with an age below 2 s. The image has an age near zero.

**Existing mitigations.** The strategy marks an off-chain feed stale after 30 s without an envelope (crates/runtime/src/bin/algo_mm_bot/feed_silence.rs:24), so the hold operates between the images. The recorder exits when the venue closes the websocket or the stream ends (crates/market_data/src/binance/mod.rs:272-274 and 286-289). The Bybit ping makes TCP fail after the kernel retransmission limit. The OKX recorder publishes no minute book image, so an OKX feed stays stale in the same condition. The generated recorder units restart a recorder that exits, but this recorder does not exit.

**Recommendation.** Add a receive timeout to the `ws.next()` branch of each recorder loop (crates/market_data/src/binance/mod.rs:271, crates/market_data/src/bybit/mod.rs:192, and the OKX loop) and exit with an error when no frame arrives in the limit. Send a websocket ping from the Binance recorder, and require a reply to the ping in the Bybit and OKX recorders. Set TCP keepalive or `TCP_USER_TIMEOUT` in `connect_websocket` (crates/market_data/src/recorder_websocket.rs:173), and add a timeout to the connect and the handshake. In `tick_diff_books` and `write_due_images`, stamp each minute book image with the receive time of the last venue message that the book holds. As an alternative, do not publish an image when no venue message arrived after the previous image.

**Verification.** Two verifiers examined the weakness and confirmed each step in the code at medium with high confidence. They added that the first interval on the frozen book is longer than 30 s, and that the live trading path uses the same two checks. One verifier gave 90 s for the first interval and the other gave 60 s. This entry uses approximately 60 s, which the silence timer code supports.

<a id="rec-06"></a>
### REC-06 · Medium · The feed age check for off-chain venues uses only the recorder receive time, so a delayed venue stream stays valid

- Severity: Medium. Status: Verified. Category: risk-control-bypass.
- Components: Off-chain recorders (Binance, Bybit, OKX, Coinbase, Kraken, Hyperliquid, Lighter); Shared recorder websocket (receive clock); Live envelope consumer; Strategy feed age check (algo_mm_bot)
- Locations: `crates/runtime/src/bin/algo_mm_bot.rs:1604`, `crates/runtime/src/bin/algo_mm_bot/live.rs:837`, `crates/market_data/src/live_consume.rs:653`, `crates/market_data/src/recorder_websocket.rs:74`, `crates/market_data/src/binance/mod.rs:551`, `crates/market_data/src/bybit/mod.rs:547`, `crates/market_data/src/okx.rs:427`, `crates/market_data/src/coinbase.rs:437`

The strategy calculates the age of an off-chain feed as strategy time minus the recorder receive time. The recorder sets the receive time when the socket returns the bytes, and no code compares it with the venue event time. A venue stream that arrives late thus has an age near zero, and the feed stays valid. The strategy prices orders from data that is old, and no hold occurs.

**Attacker.** An attacker on the network path between the recorder host and the venue who holds packets for some seconds and then releases them in sequence. A venue stream that lags causes the same condition with no attacker.

**Preconditions.** A strategy reads an instrument of an off-chain venue. The attacker can delay the packets of the venue connection, and the delay does not make the venue close the connection. The attacker does not need to read or change the packets.

**Attack path.**

1. The attacker holds each packet of the venue connection for D seconds and then releases the packets in sequence. TLS and TCP stay correct.
2. `ReadStamped::poll_read` stores the receive time when the socket returns the bytes (crates/market_data/src/recorder_websocket.rs:74-75). The receive time is D seconds after the venue event time.
3. The recorder publishes the venue event time as `event_ts_ns` and the receive time as `received_ts_ns` in `LiveEnvelopeFields::new` (crates/market_data/src/binance/mod.rs:551-555, crates/market_data/src/bybit/mod.rs:547-551, crates/market_data/src/okx.rs:427-431, crates/market_data/src/coinbase.rs:437-441). The recorder does not compare the two values.
4. `venue_envelope` uses `received_ts_ns` as the packet time (crates/market_data/src/live_consume.rs:653-657).
5. `update_feed_age` reads `event_ts_ns` only when the venue is on-chain (crates/runtime/src/bin/algo_mm_bot.rs:1604-1606). For an off-chain venue the age is strategy time minus the recorder receive time, which is near zero. The live trading path calls the same function (crates/runtime/src/bin/algo_mm_bot/live.rs:837).
6. Envelopes continue to arrive with contiguous sequence numbers, so the silent-feed limit and the gap check do not operate. The feed stays valid and the strategy prices orders from a book that is D seconds old.
7. The attacker sees current prices and trades against the old quotes of the strategy.

**Impact.** The strategy trades on late reference prices that the system shows as fresh. A party that sees current prices can trade against the quotes, and the strategy gets adverse fills. The position limits of the strategy are the maximum loss, and the loss needs a market move. The recorder has no limit on the delay. A venue stream lag in a busy market has the same result with no attacker. A secondary cause is a recorder that stops and then reads the kernel socket backlog: `BackgroundAvroWriter::append_with` calls a blocking `send` on a bounded queue from the one runtime thread (crates/market_data/src/background_avro_writer.rs:111). The queue holds 65,536 rows (crates/market_data/src/background_avro_writer.rs:8), so this cause needs a stopped disk or writer thread and is not usual.

**Evidence.**

- `crates/market_data/src/recorder_websocket.rs:75`: `self.last_read_ns.store(now_ns(), Ordering::Relaxed);` The receive time is the local time of the socket read. A delay on the path moves it by the same amount.
- `crates/market_data/src/binance/mod.rs:554`: `event.received_timestamp_ns,` The recorder puts the receive time in the envelope next to the venue event time (line 553) and compares nothing. The Bybit, OKX, and Coinbase recorders have the same code.
- `crates/market_data/src/live_consume.rs:653`: `let timestamp_ns = received_ts_ns` The consumer uses the recorder receive time as the packet time. The venue event time is only a fallback.
- `crates/runtime/src/bin/algo_mm_bot.rs:1605`: `.filter(|_| SourceExchange::from_instrument(&instrument).is_onchain())` The age check reads the venue event time only for on-chain venues.
- `crates/runtime/src/bin/algo_mm_bot.rs:1607`: `let age_ns = now_ns.saturating_sub(block_ns.unwrap_or(packet.timestamp()));` For an off-chain venue the age is strategy time minus the packet time, which is the recorder receive time.
- `docs/concepts/timestamps.md:141`: `Off-chain that is the recorder's receive time. On-chain it is the block time` The documentation records the off-chain rule as a design decision. The same text says that late on-chain data would look fresh by receive time.

**Existing mitigations.** The envelope carries the venue event time (`event_ts_ns`), but the strategy uses it only for action records (crates/runtime/src/bin/algo_mm_bot.rs:845) and for the on-chain age. The feed age check finds a backlog between the recorder and the strategy. A feed becomes stale when no envelope arrives for 30 s (crates/runtime/src/bin/algo_mm_bot/feed_silence.rs:24). For on-chain venues the age uses block time for this same threat. The attacker cannot change the venue event time, because TLS protects the venue messages.

**Recommendation.** In `update_feed_age` (crates/runtime/src/bin/algo_mm_bot.rs:1597), also calculate strategy time minus `meta.event_ts_ns` for an off-chain venue. Mark the feed stale when this lag stays above a limit for each venue. As a second layer, calculate `received_timestamp_ns` minus `timestamp_ns` in the recorder publish functions (for example `MarketRuntime::publish` in crates/market_data/src/binance/mod.rs:548) and exit with an error when the lag stays above the limit. Set the limit above the usual venue clock error, and make clock synchronization of the host a deployment requirement, or the check causes false holds. Start with a limit of some seconds and an alarm. Update docs/architecture/feed-validity.md and docs/concepts/timestamps.md, because the off-chain age rule is a documented design decision.

**Verification.** Two verifiers examined the weakness for the Binance, Bybit, and OKX recorders and confirmed it at medium. They made the recorder backlog a secondary cause (the writer queue holds 65,536 rows), added the live trading call site, and added the clock synchronization requirement to the fix. The second report (Coinbase, Kraken, Hyperliquid, Lighter, HelloTrade) has no verdict. Its envelope citations for Coinbase, Kraken, Hyperliquid, and Lighter agree with the code, and the strategy check is common to all off-chain venues. The HelloTrade recorder path is not confirmed.

<a id="rec-07"></a>
### REC-07 · Medium · Dust liquidity positions make the UNIV3 and UNIV4 recorder read and store every initialized tick, on the recording task

- Severity: Medium. Status: Verified. Category: denial-of-service.
- Components: crates/market_data/src/clmm (PoolVenue::verify, PoolVenue::seed, initialized_ticks, pool snapshots)
- Locations: `crates/market_data/src/clmm/venue.rs:369`, `crates/market_data/src/clmm/venue.rs:286`, `crates/market_data/src/clmm/abi.rs:63`, `crates/market_data/src/clmm/abi.rs:82`, `crates/market_data/src/univ3/chain.rs:29`, `crates/market_data/src/univ4/chain.rs:28`, `crates/market_data/src/univ3/store.rs:221`, `crates/market_data/src/univ4/store.rs:205`

**Attacker.** A market participant. Any account can add liquidity to a Uniswap pool.

**Preconditions.** The attacker pays the gas for one dust position for each tick. No capital stays at risk. The tick spacing limits the count: about 29,575 ticks at spacing 60, 177,455 at spacing 10, and 1,774,545 at spacing 1.

**Attack path.**

1. The attacker mints positions with liquidity 1 on adjacent tick ranges of a recorded pool. The positions stay.
2. For each event, PoolState::modify adds entries to `net` (clmm/pool.rs:54).
3. Each minute the engine calls OnchainVenue::snapshot. to_stored_snapshot writes one StoredTick for each entry (univ3/store.rs:221, univ4/store.rs:205). The engine keeps these rows in memory until the window closes (engine.rs:586).
4. At each window boundary Engine::record_to awaits PoolVenue::verify (engine.rs:505). verify calls read_one for each pool (clmm/venue.rs:369).
5. initialized_ticks reads each bitmap word and then the info of each initialized tick (clmm/abi.rs:63 and :82). UNIV3 sends sequential JSON-RPC batches of 100 eth_getStorageAt calls (univ3/chain.rs:19 and :29). UNIV4 sends sequential extsload calls of 1,000 slots (univ4/chain.rs:18 and :28).
6. The recording task does not apply blocks during the read. The default channel and the proposed channel stop for all pools of the recorder.
7. A read error makes verify return an error. The recorder exits. After the restart, PoolVenue::seed does the same read (clmm/venue.rs:286).

**Impact.** The live stream of each pool in the recorder stops for the read time at each window boundary. Windows are UTC-aligned, thus the attacker knows the time. With 177,455 ticks, UNIV3 sends about 1,775 batches in each window for each pool. A rate limit can then stop the recorder and can prevent the restart. Memory use increases with ticks times 15 snapshots for each window. Disk use increases. Strategies that use UNIV3 or UNIV4 as an input get stale or invalid feeds.

**Evidence.**

- `crates/market_data/src/onchain/engine.rs:505`: `` `self.venue.verify(&mut self.state, &self.last_block).await?;` crates/market_data/src/clmm/venue.rs:369 `let chain = self.read_one(pool, at.number).await?;` crates/market_data/src/clmm/abi.rs:82 `let infos = read(ticks.iter().map(|tick| tick_slot(*tick)).collect()).await?;` crates/market_data/src/univ3/chain.rs:19 `const SLOTS_PER_BATCH: usize = 100;` and :29 `for chunk in slots.chunks(SLOTS_PER_BATCH) {` crates/market_data/src/univ4/store.rs:205-207 `ticks: pool` `.net` `.iter()` ``

**Existing mitigations.** The drawn book has a limit of 500 ticks on each side (clmm/book.rs:36), thus the work for each event has a limit. The tick spacing limits the tick count. retry_state_lag and the RPC retries hide short failures. The window writer compresses on a different thread.

**Recommendation.** Move the pool check off the recording task, with a pinned block. Check only the ticks near the drawn depth in each window, and check the full pool at a lower rate. Set a time limit for the check and continue when it expires. Do not write all ticks in each snapshot when they did not change. Add an alarm for the tick count of a pool.

**Verification.** 2 of 2 verifier checks confirm the weakness. Correction from a verifier: Attack path step 1 needs a correction. Adjacent ranges with equal liquidity cancel at each shared tick: `add_net` removes an entry that becomes zero (`if *entry == 0 { net.remove(&tick); }`, crates/market_data/src/clmm/pool.rs:121-131), and `initialized_ticks` also skips zero values (`if value != 0`, crates/market_data/src/clmm/abi.rs:91-95). With that pattern the RPC read cost stays, because the bitmap bit stays set on chain, but the snapshot, memory, and disk growth do not occur. The attacker must use ranges that do not cancel, for example a different liquidity amount on each adjacent range, or ranges that are not adjacent. This change is easy for the attacker. Add to the impact: the recorder unit has no `MemoryMax` (src/algo_trading/deployment/services.py:402-407), thus memory growth can cause a host out-of-memory condition that stops other recorders. Add to the existing mitigations: the stale rule (30 s late data, 90 s silence) cancels the orders of a strategy that reads the feed, thus a long read gives a held strategy and not a price from old data. The rate-limit claim depends on the RPC provider, and the repository cannot confirm it. Correction from a verifier: Correct step 1 to step 3 of the attack path. Dust positions with equal liquidity on adjacent ranges leave a net of zero at each shared tick, and pool.rs:125-127 removes that entry. This variant increases only the chain read (the bitmap bits stay set). To increase the snapshot size, the memory use, and the disk use, the attacker must leave a net that is not zero at each tick, for example with separate ranges or with different liquidity amounts. The gas cost has the same order. Also state that the stall time and the rate limit exit depend on the RPC provider, which the repository does not specify. The locations and the recommendation are correct.

<a id="rec-08"></a>
### REC-08 · Medium · The Bybit recorder publishes block trades and RPI trades as order-book trades, and the Engine clears each level that the trade price crosses

- Severity: Medium. Status: Verified. Category: trust-in-external-data.
- Components: Bybit recorder trade normalization; Bybit replay (LevelArchive); Engine trade rule for venues whose trades lead the book; Feed::apply_trade_impact
- Locations: `crates/market_data/src/bybit/mod.rs:612`, `crates/market_data/src/bybit/mod.rs:687`, `crates/market_data/src/level_events.rs:100`, `crates/market_data/src/level_events.rs:178`, `crates/market_data/src/replay/bybit.rs:16`, `crates/engine/src/market_data_engine.rs:905`, `crates/feed/src/lib.rs:996`, `crates/engine/src/market_data.rs:231`

The Bybit recorder reads the block trade flag (`BT`) and the Retail Price Improvement flag (`RPI`) of each trade and archives them, but it does not use them. Each trade with a price and a size goes to the live stream as an order-book trade. The Engine applies each Bybit trade to the Feed and removes each bid above and each ask below the trade price, with no check of the trade price against the book. A trade that did not print on the displayed book can thus remove real levels from the Feed until the venue changes them or the next minute book image arrives.

**Attacker.** A market participant on Bybit who can execute a block trade between two accounts at a price that is not at the best bid or the best ask. A block trade of a third party has the same effect with no attacker.

**Preconditions.** A host records the Bybit instrument, and a strategy uses the Bybit book or Bybit trades as a signal input. Bybit must publish the block trade on `publicTrade.<symbol>` at a price away from the best prices. The repository does not show this venue behavior or the permitted block trade price range. The repository shows only that the recorder expects the `BT` and `RPI` fields on this stream.

**Attack path.**

1. The attacker executes a block trade at price P below the best bid, or above the best ask. The cost is the venue fees on a trade between two accounts of the attacker.
2. Bybit sends the trade on the public trade stream with `BT: true`. `handle_trades` copies the flag into `BybitTradeExtra` (crates/market_data/src/bybit/mod.rs:478-482).
3. `impl TradeExtra for BybitTradeExtra` has only `avro_fields` (crates/market_data/src/bybit/mod.rs:612-626). The default `is_book_trade` returns `true` (crates/market_data/src/level_events.rs:100-102), so `LevelPayload::live_updates` publishes a `Trade` update (crates/market_data/src/level_events.rs:176-190).
4. `trades_lead_the_book` is true for Bybit (crates/engine/src/market_data.rs:231-238), so the Engine calls `feed.apply_trade_impact` (crates/engine/src/market_data_engine.rs:901-905).
5. `Feed::apply_trade_impact` removes each bid strictly above P and each ask strictly below P, whatever the trade size (crates/feed/src/lib.rs:996-1007, crates/feed/src/lib.rs:1111-1128). A level at P stays, and the function decreases it by the trade size.
6. The recorder publishes nothing for a venue book message that changes no merged level (crates/market_data/src/bybit/mod.rs:438). A removed level thus comes back only when the venue changes it, or with the next minute book image (60 s maximum).
7. Signals read the wrong book and the trade price P. The strategy moves its quotes, and the attacker trades against them.

**Impact.** A market participant can change the Bybit book that a strategy sees. On a busy market the best level comes back in milliseconds, because the top of the book changes each 10 to 20 ms. Levels that do not change stay absent until the next minute book image, and on a quiet market the wrong best price can stay for seconds. Signals that read the trade price or the signed quantity get the block trade in all cases. The strategy can quote at wrong prices and get adverse fills, with the position limits as the maximum loss. The RPI path has a small effect: an RPI trade decreases one displayed level that the trade did not use, until the next change to that level. Replay uses the same rule, so simulation agrees with live, and signal sampling and strategy simulation get the same wrong book as a research data quality problem.

**Evidence.**

- `crates/market_data/src/bybit/mod.rs:687`: `#[serde(rename = "BT", default)]` The recorder parses the block trade flag (and `RPI` at line 689) from the public trade message.
- `crates/market_data/src/bybit/mod.rs:612`: `impl TradeExtra for BybitTradeExtra {` The impl (lines 612-626) has only `avro_fields`. It does not override `is_book_trade`.
- `crates/market_data/src/level_events.rs:100`: `fn is_book_trade(&self) -> bool {` The trait default returns `true` at line 101. The Binance type overrides it (crates/market_data/src/binance/mod.rs:891-893).
- `crates/market_data/src/level_events.rs:178`: `} if !is_print(*price, *size) || !extra.is_book_trade() => Vec::new(),` This is the only filter before a trade goes to the live stream. No Bybit trade with a price and a size fails it.
- `crates/market_data/src/replay/bybit.rs:15`: `// The venue's trades all printed on the book.` Replay sets `book_trade_type: None` at line 16. The archived `blockTrade` and `rpi` fields contradict this comment.
- `crates/engine/src/market_data_engine.rs:905`: `let mut book_cleaned = clean_book && feed.apply_trade_impact(&update);` The Engine applies each trade of a venue whose trades lead the book to the Feed. No check limits the trade price against the book.

**Existing mitigations.** The recorder archives `blockTrade` and `rpi` in each trade row, so replay can apply a filter to existing recordings. The minute book image replaces the Feed book in 60 s or less, and levels near the best prices change frequently. Trades with no positive price or size are dropped (`is_print`, crates/market_data/src/level_events.rs:74-76). The removal is strict, so a level at the trade price stays.

**Recommendation.** Override `is_book_trade` in `impl TradeExtra for BybitTradeExtra` (crates/market_data/src/bybit/mod.rs:612) and return `false` when `block_trade` or `rpi` is `Some(true)`. Give `LevelArchive` (crates/market_data/src/replay/level_archive.rs:41) the same rule for the archived `blockTrade` and `rpi` fields, and correct the comment in crates/market_data/src/replay/bybit.rs:15. Change the recorder and replay together, so the live stream and replay agree, as the comment at crates/market_data/src/binance/mod.rs:500-503 requires for the Binance filter. Add tests as for the Binance trade type. As a defense in depth, limit the clear-through distance in `Feed::apply_trade_impact`, or require a trade size that covers the removed levels. Confirm the block trade access rules and price range in the venue documentation, and examine the other level venues whose trades lead the book for the same condition.

**Verification.** Two verifiers examined the weakness and confirmed the code path at medium with medium confidence. They corrected the removal rule to strict, rated the RPI path low on its own, made the duration dependent on market activity, and stated that the block trade venue behavior is not verifiable from the repository. A second report of the same weakness has no verdict, and the code supports its statements that this entry uses.

<a id="rec-09"></a>
### REC-09 · Medium · The on-chain recorder core keeps each row of the open window in memory, and an on-chain participant sets the row count

- Severity: Medium. Status: Verified. Category: denial-of-service.
- Components: On-chain recorder core: window buffer and window writer (crates/market_data/src/onchain/engine.rs, window_writer.rs, files.rs)
- Locations: `crates/market_data/src/onchain/engine.rs:50`, `crates/market_data/src/onchain/engine.rs:685`, `crates/market_data/src/onchain/engine.rs:733`, `crates/market_data/src/onchain/window_writer.rs:68`, `crates/market_data/src/onchain/files.rs:207`, `crates/market_data/src/kuru2/venue.rs:225`, `crates/market_data/src/kuru2/store.rs:4`, `crates/market_data/src/perpl/venue.rs:185`

**Attacker.** A market participant who sends transactions to a recorded on-chain market. The attacker needs no special position.

**Preconditions.** The attacker pays the gas for many logs of a recorded market in one 15-minute window. The buffered rows must become larger than the free memory of the host. I estimate about 4 KB of heap for one KURU2 row (31 fields, each an owned field name and an Avro value). I did not measure this, and I did not confirm the gas cost of one record.

**Attack path.**

1. The attacker sends transactions that make a recorded market emit many records in one window. KURU2 records one row for each packed record, sentinels included (kuru2/store.rs:4-5; kuru2/venue.rs:222-225). Perpl records one row for each order request of a recorded market, and the exchange emits the request log before it validates the request (perpl/venue.rs:184-189; perpl/mod.rs:314-316).
2. Engine::apply() pushes each row, a decoded Avro record value, to MarketWindow.rows (engine.rs:677-692).
3. The rows stay in memory until the first block after the window end (engine.rs:496-510; docs/reference/market-data-spec/onchain-engine.md:61-62). The core has no row limit and writes nothing to disk before that.
4. At the window end, publish_window() moves the rows to an unbounded channel (window_writer.rs:68, 106-110). encode() clones each row while it writes (files.rs:204-209).
5. The process uses all memory and the kernel stops it. The recorder unit has Restart=always and no MemoryMax (services.py:376-414).
6. After the restart, the core seeds from the newest archived book snapshot and reads the open window again (engine.rs:8-10; onchain-engine.md:92-95). It builds the same rows, and the stop repeats.

**Impact.** The recorder of the venue cannot go past the window, so recording and the live stream of that venue stay down until an operator changes the host or the archive by hand. Strategy processes that use this live stream hold the feed stale and cancel their orders. Before the kernel stops the recorder, the other units on the host lose memory, because the unit has no limit. A later backfill over the same blocks fails in the same way.

**Evidence.**

- `crates/market_data/src/onchain/engine.rs:50`: `` `rows: Vec<AvroValue>,` ``
- `crates/market_data/src/onchain/engine.rs:684-685`: `` `match window.markets.get_mut(&key.dir) { Some(buffered) => buffered.rows.push(row),` ``
- `crates/market_data/src/onchain/engine.rs:733`: `` `rows: std::mem::take(rows),` ``
- `crates/market_data/src/onchain/window_writer.rs:68`: `` `let (jobs, job_receiver) = mpsc::channel::<Job>();` ``
- `crates/market_data/src/onchain/files.rs:207`: `` `.append(row.clone())` ``
- `docs/reference/market-data-spec/onchain-engine.md:62`: `` `Rows are buffered in memory until then.` ``
- `crates/market_data/src/kuru2/store.rs:4-5`: `` `one row per decoded record, in chain order, sentinels included.` ``
- `crates/market_data/src/kuru2/venue.rs:225`: `` `.push((index, apache_avro::to_value(to_stored_event(record))?));` ``
- `crates/market_data/src/perpl/mod.rs:315-316`: `` `the exchange emits the request log before validating it, and submitting orders is permissionless, so a rejected order is still mined.` ``
- `src/algo_trading/deployment/services.py:403`: `` `"Restart=always",` (recorder_unit, lines 376-414, sets no MemoryMax; the Live Viewer unit sets it at line 458). ``

**Existing mitigations.** None found in the on-chain recorder core. BATCH_BLOCKS limits one eth_getLogs request, not the window. The background writer moves compression off the recording task, but its queue has no limit. Perpl clamps caller-chosen fields, so one request cannot stop the decoder (crates/market_data/src/perpl/mod.rs:321-323). The gas cost of the logs is the only limit for the attacker.

**Recommendation.** Write rows to the partial segment while the window is open (encoded Avro blocks), so that memory does not grow with the window. As an alternative, set a row limit for each market and window and split the segment at the limit. Make the writer channel bounded. Set MemoryMax on the recorder units, as the Live Viewer unit does. Give the operator a documented procedure to pass a window that is too large.

**Verification.** 2 of 2 verifier checks confirm the weakness. 2 reviewers reported it independently. Correction from a verifier: No change to the severity or the locations. Two notes on the calibration. 1. The cost of the attack is not verifiable from the repository. The gas for one record, the block gas limit, and the size of one buffered row are estimates of the reviewer; state them as such. 2. Impact: the statement that other units on the host lose memory is correct in principle, because the unit has no limit and the viewer shares the host. The kernel most probably stops the recorder first, because it holds the most memory. State the main impact as a repeating stop of one venue recorder, and a stale Feed for each strategy that reads its live stream. Recovery for KURU2 needs more memory or a code change, because the recorder cannot start after the window without the events of that window.

<a id="rec-10"></a>
### REC-10 · Medium · A Perpl clearing or position-close log in a taker request makes the recorder remove a different maker order that is filled in part

- Severity: Medium (as reported). Status: Not verified. Category: trust-in-external-data.
- Components: Perpl recorder: event normalizer and book
- Locations: `crates/market_data/src/perpl/normalize_events.rs:90`, `crates/market_data/src/perpl/types.rs:171`, `crates/market_data/src/perpl/normalize_events.rs:188`, `crates/market_data/src/perpl/types.rs:180`, `crates/market_data/src/perpl/normalize_events.rs:139`, `crates/market_data/src/perpl/book.rs:452`

**Attacker.** A market participant on Perpl who controls a maker account and a taker account.

**Preconditions.** 1. The attacker has a resting maker order whose lock is more than the account balance, so that its fill emits ClearingRemainingOrderLockBeyondBalance. 2. The taker request continues to the next maker after this log. 3. The next maker order (the target) is filled in part. I did not read the exchange contract. Conditions 1 and 2 are not confirmed. The same sequence can also occur without intent.

**Attack path.**

1. The attacker sends a taker request. The request matches the attacker maker order first. The exchange logs ClearingRemainingOrderLockBeyondBalance and MakerOrderFilled for this order.
2. EventNormalizer::update_order_context sets clearing_remaining_order in the request context (crates/market_data/src/perpl/normalize_events.rs:86-92). No code clears the flag before the next OrderRequest or OrderBatchCompleted.
3. The request then fills the target order in part. normalize_event calls maker_fill_forces_removal. The function returns true because the flag is set (crates/market_data/src/perpl/types.rs:171-173). It does not compare the account or the order.
4. normalize_event sets the remaining lot to zero (normalize_events.rs:187-190). PerplMarketState::fill removes the target order and publishes an update with order_qty_after 0.
5. The target order continues to rest on the chain. Later MakerOrderFilled logs for it give no trade update (crates/market_data/src/perpl/book.rs:452-454). Later OrderChanged logs for it are dropped, because order_change_book_attrs finds no order (normalize_events.rs:138-142).
6. A second rule has the same weakness. A PositionClosed log one or two log indexes before a maker fill forces the removal of a Close order. The rule does not compare the account of the position with the account of the maker order (types.rs:174-181).

**Impact.** The published Perpl book loses a real order. The order stays invisible while its owner moves it with Change requests. Trades against it are not published. Book snapshots in the archive carry the wrong book until the recorder restarts and walks the chain. Consumers keep the wrong book until they seed again. A strategy that prices from the Perpl book gets a wrong best price or a wrong depth.

**Evidence.**

- `crates/market_data/src/perpl/normalize_events.rs:90`: `` `context.clearing_remaining_order = true;` crates/market_data/src/perpl/types.rs:171-172 `if self.clearing_remaining_order {` `return true;` crates/market_data/src/perpl/normalize_events.rs:187-190 `if context.as_ref().is_some_and(|context| {` `context.maker_fill_forces_removal(event.log_index, order.order_type)` `}) {` `BigUint::zero()` crates/market_data/src/perpl/types.rs:180-181 `log_index.checked_sub(1) == Some(position_closed_at)` `|| log_index.checked_sub(2) == Some(position_closed_at)` crates/market_data/src/perpl/book.rs:452-453 `let Some(previous) = self.orders.get(&key).cloned() else {` `return Ok(Vec::new());` crates/venues/src/perpl/events.rs:34 `// Logged before the fill it follows; the order leaves after that fill.` ``

**Existing mitigations.** A restart of the recorder walks the chain and repairs the recorder book (crates/market_data/src/perpl/venue.rs:369-382). The manual check `perpl_recorder --verify-snapshots` compares book snapshots with the chain (crates/market_data/src/perpl/mod.rs:177). No automatic check runs in follow mode.

**Recommendation.** Store the account and the order from the ClearingRemainingOrderLockBeyondBalance log in the context. Force the removal only for the maker fill of that order, then clear the flag. For the PositionClosed rule, compare the account of the position with the account of the maker order. Add tests with two makers in one request.

**Verification.** 1 of 1 verifier checks confirm the weakness. Verification is not complete.

<a id="rec-11"></a>
### REC-11 · Medium · A backfill from the ClickHouse mirror records mirror rows as chain data with no cross-check

- Severity: Medium (as reported). Status: Not verified. Category: trust-in-external-data.
- Components: ClickHouseLogSource and ClickHouseClient (crates/market_data/src/onchain/source.rs, crates/market_data/src/clickhouse.rs)
- Locations: `crates/market_data/src/onchain/source.rs:347`, `crates/market_data/src/onchain/source.rs:363`, `crates/market_data/src/onchain/source.rs:263`, `crates/market_data/src/clickhouse.rs:19`, `crates/market_data/src/clickhouse.rs:91`, `crates/market_data/src/clickhouse.rs:159`, `crates/market_data/src/kuru2/venue.rs:261`, `crates/market_data/src/kuru2/archive.rs:135`

**Attacker.** A malicious or compromised data vendor that operates the ClickHouse mirror. An attacker on the network path when CLICKHOUSE_URL uses http.

**Preconditions.** An operator runs a bounded backfill of KURU2, Crystal, or Perpl with CLICKHOUSE_URL set. The operator then promotes the result into the archive. The KURU2 start instructions recommend this type of backfill for a new archive.

**Attack path.**

1. run_from_env() selects ClickHouseLogSource when CLICKHOUSE_URL and END_BLOCK are set (kuru2/archive.rs:135-143; crystal/archive.rs:60-68; perpl/mod.rs:250-257).
2. ClickHouseLogSource::logs() returns the rows of logs_by_address as logs (source.rs:346-355; clickhouse.rs:70-95). ClickHouseLogSource::block() returns the mirror header first, and asks the RPC only when the mirror has none (source.rs:362-371).
3. Engine::apply() builds rows and book snapshots from these logs. No code compares a mirror block hash or a log count with the RPC, although the same struct holds an RPC source (source.rs:250-256).
4. The KURU2 verify() returns immediately for a block older than 10 minutes, so a backfill gets no comparison with the chain (kuru2/venue.rs:261-263).
5. The operator promotes the segments. A later follow run of KURU2 seeds its book from the newest archived book snapshot (kuru2/venue.rs:191-194).

**Impact.** The archive holds false or incomplete updates. Signal sampling, strategy simulation, and model fits use them. For KURU2 the live recorder starts from a false book. False orders that are not near the best prices stay on the live stream, because no later update removes them.

**Evidence.**

- `crates/market_data/src/onchain/source.rs:347-349`: `` `logs.extend(self.clickhouse.logs_by_address(address, &topics, from, to)` ``
- `crates/market_data/src/onchain/source.rs:363-370`: `` `if let Some(block) = self.headers.borrow().get(&number) { return Ok(block.clone()); } self.load_headers(number, number).await?; ... self.blocks.block(number).await` ``
- `crates/market_data/src/kuru2/venue.rs:261-263`: `` `if now_ns() - at.timestamp_ns > VERIFY_MAX_AGE_NS { return Ok(()); }` ``
- `crates/market_data/src/kuru2/archive.rs:137-142`: `` `eprintln!("KURU2: reading backfill logs from the ClickHouse mirror"); let source = ClickHouseLogSource::new(ClickHouseClient::new(&url, RPC_TIMEOUT_SECS)?, rpc.clone());` ``
- `crates/market_data/src/kuru2/archive.rs:81-82`: `` `Start at or before block {deployment} (a ClickHouse-backed bounded backfill is fastest)` ``
- `crates/market_data/src/clickhouse.rs:18-19`: `` `Url::parse(raw_url).context("failed to parse CLICKHOUSE_URL as a URL")?` (no check of the scheme). ``

**Existing mitigations.** END_BLOCK must be at or below the finalized head of the RPC (crates/market_data/src/onchain/run.rs:163-167). The ClickHouse source refuses a filter with no address (crates/market_data/src/onchain/source.rs:316-320). The Crystal verify() walks the chain for each window and replaces a wrong book (crates/market_data/src/crystal/venue.rs:306-318), but the false updates stay in the event stream. Perpl has a separate command that compares archived book snapshots with the contract (crates/market_data_recorder/src/bin/perpl_recorder.rs:13).

**Recommendation.** Compare each mirror block hash with the RPC header hash, at least one time for each batch. Compare the log count of each block with the RPC for a sample of blocks. Refuse a CLICKHOUSE_URL that is not https, unless the host is loopback. Run the venue chain comparison in a backfill when the RPC keeps the state.

**Verification.** 1 of 1 verifier checks confirm the weakness. Verification is not complete.

<a id="rec-12"></a>
### REC-12 · Medium · The Crystal book walk runs on the recording task, and resting orders set its duration

- Severity: Medium (as reported). Status: Not verified. Category: denial-of-service.
- Components: Crystal recorder: per-window verification and seed walk; on-chain engine
- Locations: `crates/market_data/src/onchain/engine.rs:505`, `crates/market_data/src/crystal/venue.rs:307`, `crates/market_data/src/crystal/venue.rs:89`, `crates/market_data/src/crystal/seed.rs:134`, `crates/market_data/src/crystal/seed.rs:142`, `crates/market_data/src/onchain/run.rs:280`

**Attacker.** A market participant on Crystal who keeps many small orders resting.

**Preconditions.** The recorder follows the chain. The attacker has capital for the orders. The minimum order value in the recorded MON/USDC market is 5 USDC (crates/venues/src/crystal/definition.rs:303). The capital returns when the attacker cancels the orders.

**Attack path.**

1. The attacker places many small resting orders on a recorded market, away from the best prices.
2. At each window boundary, Engine::record_to awaits venue.verify before it applies more blocks (crates/market_data/src/onchain/engine.rs:505). The follow loop awaits record_to (crates/market_data/src/onchain/run.rs:280), so the proposed channel stops also.
3. CrystalVenue::verify walks each market (crates/market_data/src/crystal/venue.rs:307, :89). seed_orders makes one eth_call for each price level and one for each order, one after the other (crates/market_data/src/crystal/seed.rs:134, :141-142).
4. The documentation gives about 46 ms for each serial call on the public endpoint (546 calls in 25 s, docs/operations/data-backfill/perpl.md:40). About 2000 resting orders then make the walk longer than the 90 s silence limit.
5. The recorder publishes no update and no book snapshot during the walk. The same walk runs at each restart in CrystalVenue::seed.
6. An RPC error in the walk goes out of verify with the `?` operator. The recorder stops and starts again with the same walk.

**Impact.** The Crystal live stream stops at each window boundary (:00, :15, :30, :45) for the walk time. Strategies quote on a book that is as old as the walk time. When the walk is longer than 90 s, the Feeds go stale and the strategies cancel their orders. The time is known in advance, so the attacker can trade against the old quotes. Each event also costs time in proportion to the number of resting orders (quantity_at, crates/market_data/src/crystal/normalize.rs:169).

**Evidence.**

- `crates/market_data/src/onchain/engine.rs:505`: `` `self.venue.verify(&mut self.state, &self.last_block).await?;` crates/market_data/src/crystal/venue.rs:307 `let walks = self.walk_at(&at.hash).await?;` crates/market_data/src/crystal/seed.rs:134 `let mut pointer = level_head(rpc, config, market, hash, price).await?;` crates/market_data/src/crystal/seed.rs:141-142 `let (size, next) =` `order_size_and_next(rpc, config, market, hash, price, pointer).await?;` docs/operations/data-backfill/perpl.md:40 `mainnet. BTC, the deepest market, took 546 calls and 25s serially on the` docs/architecture/feed-validity.md:166 `| On chain (Kuru, KURU2, Perpl, Crystal, UNIV3, UNIV4) | 90 s |` ``

**Existing mitigations.** MAX_ORDERS_PER_LEVEL stops a walk at 100000 orders for each level (crates/market_data/src/crystal/seed.rs:32). The RPC client retries rate-limit and gateway errors. The walk has no time limit.

**Recommendation.** Run the verification walk off the recording task, on a copy of the book at the boundary block. Apply the result when it is complete. Give the walk a time limit, and continue to record when the limit expires. Send the calls in batches. Report the walk time as a metric.

**Verification.** 1 of 1 verifier checks confirm the weakness. Verification is not complete.

<a id="rec-13"></a>
### REC-13 · Medium · One log that a venue cannot decode stops the on-chain recorder for all markets, and each restart reads the log again

- Severity: Medium (as reported). Status: Not verified. Category: denial-of-service.
- Components: Perpl recorder: log decoder
- Locations: `crates/market_data/src/perpl/mod.rs:309`, `crates/market_data/src/perpl/decode.rs:156`, `crates/market_data/src/perpl/decode.rs:149`, `crates/market_data/src/perpl/decode.rs:46`, `crates/market_data/src/perpl/venue.rs:407`, `crates/market_data/src/onchain/engine.rs:650`, `crates/market_data/src/univ3/events.rs:145`, `crates/market_data/src/clmm/venue.rs:309`

**Attacker.** A market participant on Perpl, if the exchange copies a caller value into one of these logs.

**Preconditions.** The exchange writes a caller-chosen uint256 (for example the orderId or the perpId of a cancel request) into UnableToCancelOrder, OrderPostFailed, or OrderChanged without a limit. I could not confirm this from the repository. The order entry tests use UnableToCancelOrder(perpId, orderId) for a cancel that fails (crates/venues/src/perpl/tests.rs:499).

**Attack path.**

1. The attacker sends a cancel request with an orderId of 2^64 or more and revertOnFail false.
2. The exchange logs the request and then a failure log that contains the orderId.
3. decode_payload reads the failure log with word_to_u64 (crates/market_data/src/perpl/decode.rs:152-158). word_to_u64 returns an error for a value above u64::MAX (crates/market_data/src/perpl/mod.rs:305-310).
4. apply_block returns the error (crates/market_data/src/perpl/venue.rs:407). Engine::apply returns it (crates/market_data/src/onchain/engine.rs:650). The process exits.
5. systemd starts the recorder again. The recorder fetches the same finalized block and stops again.

**Impact.** The Perpl recorder stops for all markets until a code change. The Perpl live stream goes silent, and strategies stop. The comment at crates/market_data/src/perpl/tests.rs:185 records that this failure class stopped recording from 2026-09-23 through the orderDescId field. The correction covers the OrderRequest fields only. The decode also runs for logs of markets that the recorder does not record.

**Evidence.**

- `crates/market_data/src/perpl/mod.rs:309`: `` `.ok_or_else(|| anyhow!("value {value} does not fit in u64"))` crates/market_data/src/perpl/decode.rs:155-156 `perp_id: word_to_u64(&words[0])?,` `order_id: word_to_u64(&words[1])?,` crates/market_data/src/perpl/decode.rs:149 `reason: word_to_u64(&words[0])?,` crates/market_data/src/perpl/decode.rs:46 `expiry_block: nonzero_word_to_u64(&words[3])?,` crates/market_data/src/perpl/venue.rs:407 `let Some(event) = decoded_event(log, block.timestamp_ns)? else {` crates/venues/src/perpl/events.rs:41 `/// Why a request did nothing (or, for an IOC, why it stopped), logged in place` and events.rs:72 `"UnableToCancelOrder(uint256,uint256)",` ``

**Existing mitigations.** OrderRequest fields saturate (crates/market_data/src/perpl/mod.rs:321-323). An error on the proposed channel causes a resync only.

**Recommendation.** Do not stop on a field that the book does not use. Saturate or skip the diagnostic fields of failure logs. For a log that the decoder cannot read, write a diagnostic record, skip the log, and mark the market for a chain walk. Ask the exchange team which logs copy caller values.

**Verification.** 0 of 2 verifier checks confirm the weakness. Verification is not complete. 3 reviewers reported it independently.

<a id="rec-14"></a>
### REC-14 · Low · A caller-chosen Perpl expiryBlock at or above 2^63 makes a segment unreadable for replay

- Severity: Low. Status: Verified. Category: memory-numeric-safety.
- Components: Perpl recorder (order event rows) and Perpl replay
- Locations: `crates/market_data/src/perpl/mod.rs:322`, `crates/market_data/src/perpl/decode.rs:18`, `crates/market_data/src/perpl/avro.rs:140`, `crates/market_data/src/perpl/avro.rs:664`, `crates/market_data/src/perpl/replay.rs:339`, `crates/market_data/src/avro_decode.rs:369`

**Impact.** Feed replay, signal sampling, and strategy simulation fail for each replay window that reads the segment. One transaction in each 15-minute window makes the full Perpl history of a market unreadable for the current reader. The recorded bytes stay intact, and a changed reader can read them. The live stream does not change. Other caller-chosen fields (orderDescId, orderId, maxMatches, leverageHdths, lastExecutionBlock, gasLeft) also become negative longs in the archive. Replay ignores those fields.

**Evidence.**

- `crates/market_data/src/perpl/mod.rs:322`: `` `Ok(word_to_biguint(word)?.to_u64().unwrap_or(u64::MAX))` crates/market_data/src/perpl/decode.rs:18 `expiry_block: nonzero_caller_word_to_u64(&words[7])?,` crates/market_data/src/perpl/avro.rs:140 `optional_u64_field("expiryBlock", request.expiry_block),` crates/market_data/src/perpl/avro.rs:664 `.map(|value| Value::Union(1, Box::new(Value::Long(value as i64))))` crates/market_data/src/perpl/replay.rs:339 `expiry_block: Option<u64>,` crates/market_data/src/avro_decode.rs:369 `Node::Long => visitor.visit_i64(read_long(input)?),` crates/market_data/src/perpl/tests.rs:185-186 `/// Block 107367756 log 176: an orderDescId of 458286222108640476672, 25x` `/// wider than u64, halted Perpl recording from 2026-09-23.` This shows that wide caller values occur on mainnet. ``

**Recommendation.** Write these fields in a form that reads back. Clamp the value to i64::MAX before the cast, or write null when the value is out of range. Make the replay types tolerant (i64, or a visitor that saturates), so that segments already written stay readable. Add a test that records a request with u64::MAX in each caller field and then replays the segment.

**Verification.** 2 of 2 verifier checks confirm the weakness. Correction from a verifier: Severity: low, not medium. No production process stops. The impact is on offline replay, signal sampling, and strategy simulation only, and a reader change removes it with no data loss. Impact text: the statement that one transaction makes the full Perpl history of a market unreadable is too wide. Only a segment that contains such a row fails. Segments recorded before the attack stay readable. The attacker must send one transaction for each 15-minute window and for each market to keep new data unreadable. A replay window that overlaps a bad segment fails as a whole, because the reader decodes the full segment. Likelihood note: no attacker is necessary. crates/market_data/src/perpl/tests.rs:185-186 records that a wide caller value occurred on mainnet. Possible wider impact that I cannot verify: if the exchange accepts a resting order with an expiryBlock of 2^63 or more, the OrderPlaced row (crates/market_data/src/perpl/avro.rs:457) and each book snapshot row (crates/market_data/src/perpl/avro.rs:612) also hold a negative long. crates/market_data/src/perpl/recover.rs:47 reads `expiry_block: Option<u64>`, so the recorder resume and the replay seed would fail. That case would be medium. The repository does not contain the exchange contract, so the accepted range of expiryBlock is unknown (crates/venues/src/perpl/events.rs:57 lists an `InvalidExpiryBlock` request error, which shows a check but not its limit). Recommendation addition: apply the same correction to the snapshot reader type in crates/market_data/src/perpl/recover.rs:47 and to `ArchivedOrder.expiry_block` in crates/market_data/src/perpl/replay.rs:353. Correction from a verifier: Severity: low, not medium. The impact is a denial of offline replay for the segments that hold the row. A reader change recovers all data. Live recording, the live stream, and live strategies are not affected. Impact text: one transaction makes one segment (one 15-minute window of one market) unreadable. The words `the full Perpl history of a market` are correct only if the attacker sends one transaction in each window. Attack path: the order does not need to be rejected. The OrderRequest row holds the caller value in all cases. Additional location, not verified as reachable: the same cast writes expiryBlock for OrderPlaced and OrderChanged rows (crates/market_data/src/perpl/avro.rs:457) and for snapshot orders (crates/market_data/src/perpl/avro.rs:612). crates/market_data/src/perpl/normalize_events.rs:124 copies `request.expiry_block` into the placed order. crates/market_data/src/perpl/recover.rs:47 reads the snapshot field as `Option<u64>` when the recorder resumes. If the exchange lets an order rest with an expiryBlock of 2^63 or more, the recorder resume also fails. The repository does not show whether the exchange accepts such an order. The correction must cover these writers and readers also.

<a id="rec-15"></a>
### REC-15 · Low · A first live run of the Perpl or Crystal recorder starts from an empty book, and consumers accept the incomplete book as valid

- Severity: Low. Status: Verified. Category: configuration-default.
- Components: On-chain recorder engine (crates/market_data/src/onchain/engine.rs); Perpl recorder seed (crates/market_data/src/perpl/venue.rs); Crystal recorder seed (crates/market_data/src/crystal/venue.rs)
- Locations: `crates/market_data/src/onchain/engine.rs:192`, `crates/market_data/src/perpl/venue.rs:354`, `crates/market_data/src/crystal/venue.rs:211`, `crates/market_data/src/perpl/normalize_events.rs:141`, `crates/feed/src/lib.rs:527`

In follow mode with no archived book snapshot, the Perpl and Crystal recorders start from an empty book at the finalized head and print only one log line. The Perpl guard against an empty start applies to a bounded backfill only, and KURU2 refuses this start. The recorder then publishes updates and book snapshots that contain only the orders placed after the start, and a Feed that seeds from them stays valid because the book does not cross.

**Impact.** A strategy that seeds from this recorder trades on a book that does not have the orders that rested before the start. For Perpl, the normalizer drops an OrderChanged log for an order that it does not know with no log line (crates/market_data/src/perpl/normalize_events.rs:138-142), and no repair occurs until a restart. Crystal repairs the recorder book at the next window boundary, but a Feed that is seeded ignores later recorder book snapshots (docs/architecture/feed-validity.md:14-16).

**Evidence.**

- `crates/market_data/src/onchain/engine.rs:192`: `eprintln!("{exchange}: nothing to recover; starting from an empty book");` The engine uses the empty state when the venue seed returns None.
- `crates/market_data/src/perpl/venue.rs:354`: `if let (Some(at), None) = (at, seed.as_ref()) {` The empty-book guard needs a target block, so it does not apply in follow mode. CrystalVenue::seed returns Ok(None) at crates/market_data/src/crystal/venue.rs:211.

**Recommendation.** In PerplVenue::seed and CrystalVenue::seed, walk the chain at the start block when follow mode finds no archive. Refuse the start when the walk fails, unless ALLOW_EMPTY_BOOK_START is true, as KURU2 does. Write this behavior in the Recording and Development sections of docs/venues/market-data/perpl.md and docs/venues/market-data/crystal.md.

**Verification.** One verifier examined the weakness and confirmed all quotes and the fail-open start for the two venues. The verifier added the partial mitigation that an empty book snapshot does not seed a Feed, and corrected the title to say that consumers accept the incomplete book, because the recorder does not set validity.

<a id="rec-16"></a>
### REC-16 · Low · A look-alike contract or token gets the canonical instrument ID, because names come from token symbols and KURU markets have no registry check

- Severity: Low. Status: Verified. Category: trust-in-external-data.
- Components: crates/venues/src/clmm.rs (pair_name); crates/venues/src/kuru2/definition.rs; crates/venues/src/kuru/definition.rs; crates/venues/src/evm/market_definition.rs (symbol_part); docs/operations/recorder-setup/onchain.md
- Locations: `crates/venues/src/kuru2/definition.rs:154`, `crates/venues/src/kuru2/definition.rs:127`, `crates/venues/src/clmm.rs:59`, `crates/venues/src/clmm.rs:87`, `crates/venues/src/kuru/definition.rs:176`, `crates/venues/src/evm/market_definition.rs:138`, `docs/operations/recorder-setup/onchain.md:29`

The on-chain recorders build each instrument ID from token symbols that the token deployer chooses, and the name holds no token address. For KURU and KURU2, the lookup accepts each contract that answers the market views, with no check against a venue registry, although the documentation says that the recorder refuses a market the venue does not list. If an operator lists an address from an attacker in the recorded instruments file, the recorder publishes the book and trades of the attacker contract under the canonical instrument ID.

**Impact.** Strategies and research tools that select a feed by instrument ID read a book and trade prints that the attacker controls. Own fills are not affected unless the strategy config also holds the address of the attacker, because the bot sends orders to the market address in its own config.

**Evidence.**

- `crates/venues/src/kuru2/definition.rs:154`: `if data.is_empty() {` An empty getMarketParams result is the only check that a KURU2 market is at the address. Line 127 then names it with format!("{VENUE}.{symbol}") from the token symbols.
- `crates/venues/src/clmm.rs:87`: `instrument: format!("{venue}.{chain_id}.{base_part}{quote_part}_{fee}"),` The UNIV3 and UNIV4 name holds the symbols and the fee, and no token address.

**Recommendation.** Add an allow-list of token addresses for the well-known symbols on each chain, and make pair_name and the KURU and KURU2 resolve functions refuse a different token whose symbol_part result is one of these symbols. In fetch_chain_market for KURU and KURU2, check each market against a venue registry contract or a checked-in list of known market addresses, or correct the sentence at docs/operations/recorder-setup/onchain.md:28-29.

**Verification.** One verifier examined the weakness and confirmed it at severity low with changes. The verifier removed the claim that the attacker controls KURU2 fills, added that symbol_part normalizes symbols such as lowercase or punctuated spellings to the same name part, and narrowed the UNIV3 path.

<a id="rec-17"></a>
### REC-17 · Low · A silent monadNewHeads websocket stops on-chain recording with no error and no restart

- Severity: Low. Status: Verified. Category: denial-of-service.
- Components: MonadBlockTracker (crates/market_data/src/monad_blocks.rs); follow loop (crates/market_data/src/onchain/run.rs); subscribe step (crates/market_data/src/evm_rpc.rs); connect_websocket (crates/market_data/src/recorder_websocket.rs)
- Locations: `crates/market_data/src/monad_blocks.rs:245`, `crates/market_data/src/evm_rpc.rs:313`, `crates/market_data/src/onchain/run.rs:262`, `crates/market_data/src/recorder_websocket.rs:173`, `crates/market_data/src/recorder_websocket.rs:175`, `src/algo_trading/deployment/services.py:403`

The block tracker of the on-chain recorder waits for the next websocket message with no timeout, the socket has no keepalive and the recorder sends no ping, and the follow loop has no timer. When the connection delivers no bytes and does not close, no read fails, so the tracker does not reconnect and the process stays alive, which makes Restart=always ineffective. Recording and the live stream of the venue stop until an operator restarts the unit, and the same stop occurs with no attacker when a network device drops an idle connection without a close.

**Impact.** Recording and the live stream of the venue stop, and the stop continues after the attacker goes away. The impact is bounded: strategy processes mark the feed stale after 90 s with no envelope and cancel their orders, and after the restart the recorder reads the missed blocks, so the archive has no gap.

**Evidence.**

- `crates/market_data/src/monad_blocks.rs:245`: `let message = socket.next().await;` The tracker waits for the next head with no timeout. The subscribe step at crates/market_data/src/evm_rpc.rs:313 waits in the same way.
- `crates/market_data/src/recorder_websocket.rs:175`: `socket.set_nodelay(true)?;` connect_websocket sets only TCP_NODELAY. It sets no keepalive, and the connect and handshake at lines 173-183 have no timeout.

**Recommendation.** In MonadBlockTracker::next_event, put a read timeout around socket.next() (for example 10 s with no head), then drop the socket, reconnect, and call catch_up_finalized(). Add a timeout to the subscribe loop in crates/market_data/src/evm_rpc.rs and to the connect and handshake in connect_websocket, and set TCP keepalive on the socket. As an alternative, exit with an error on the timeout so that systemd restarts the unit.

**Verification.** One verifier examined the weakness, confirmed each cited line, and confirmed severity low. The verifier added that the stop also occurs with no attacker and that the TCP connect and the handshake have no timeout.

<a id="rec-18"></a>
### REC-18 · Low · KURU2 recorder publishes the fill of an order that is not in its book without the order ID, and the strategy process then does not record the fill

- Severity: Low. Status: Verified. Category: other.
- Components: crates/market_data/src/kuru2/book.rs (Kuru2Book::apply_trade); crates/runtime/src/lib.rs (KURU2 maker fill matching); crates/market_data/src/kuru2/archive.rs (ensure_seedable)
- Locations: `crates/market_data/src/kuru2/book.rs:287`, `crates/market_data/src/kuru2/book.rs:292`, `crates/market_data/src/kuru2/book.rs:164`, `crates/runtime/src/lib.rs:114`, `crates/runtime/src/bin/algo_mm_bot/kuru_live.rs:243`, `crates/market_data/src/kuru2/archive.rs:59`

When the recorder book does not hold the filled order, Kuru2Book::apply_trade publishes a public trade with no order ID, no maker account ID, and no trade ID, although the trade record contains them. The strategy process reads KURU2 maker fills only from the order-keyed trade update, so it records no fill, its position stays wrong, and the order stays open in its order state. The condition needs a recorder book that already differs from the venue, for example after remove_stale_orders removes an order that still rests.

**Impact.** The strategy misses a maker fill. Its position is wrong until an operator corrects it, and the strategy process keeps the venue order ID as live and does not free the order slot.

**Evidence.**

- `crates/market_data/src/kuru2/book.rs:287`: `let Some(order) = self.orders.get(&record.order_id).cloned() else {` The unknown-order branch writes a log line and returns MarketDataUpdate::trade_update at line 292, which carries no order ID or maker account ID.
- `crates/runtime/src/lib.rs:114`: `MarketDataUpdatePayload::TradeOrder(TradeOrderUpdate::Kuru2(trade)) => {` The strategy process matches maker fills only on this order-keyed variant. Each other payload gives None.

**Recommendation.** In Kuru2Book::apply_trade, publish the order ID, the maker account ID, and the trade ID from the trade record also when the book does not hold the order, and let kuru2_market_data_order_fill match on these fields. Make ensure_seedable in crates/market_data/src/kuru2/archive.rs examine the snapshots of each recorded market, not any file below the snapshot directory.

**Verification.** One verifier examined the weakness and confirmed it at severity low. The verifier removed the malicious RPC path as a separate capability, added the occupied order slot to the impact, and said that the empty-start precondition is narrow.

<a id="rec-19"></a>
### REC-19 · Low · RPC and ClickHouse answers have no size limit, so a malicious endpoint can use all recorder memory

- Severity: Low. Status: Verified. Category: denial-of-service.
- Components: EvmRpcClient (crates/market_data/src/evm_rpc.rs); ClickHouseClient (crates/market_data/src/clickhouse.rs); BlockLifecycle (crates/market_data/src/monad_blocks.rs); Speculator (crates/market_data/src/onchain/speculative.rs); recorder systemd units (src/algo_trading/deployment/services.py)
- Locations: `crates/market_data/src/evm_rpc.rs:202`, `crates/market_data/src/evm_rpc.rs:48`, `crates/market_data/src/evm_rpc.rs:76`, `crates/market_data/src/clickhouse.rs:202`, `crates/market_data/src/clickhouse.rs:178`, `crates/market_data/src/monad_blocks.rs:114`, `crates/market_data/src/onchain/speculative.rs:214`, `Cargo.toml:68`

The on-chain recorder reads each RPC and ClickHouse answer completely into memory with only a total timeout, and the HTTP client expands gzip answers with no limit. The block tracker keeps one block ID for each Proposed head above the finalized height with no limit, and the proposed channel limits the number of heights but not the number of proposals at one height. A malicious or compromised endpoint can make the recorder use all memory, and the recorder unit has no memory limit, so other units on the host lose memory also.

**Impact.** The kernel stops the recorder, and systemd starts it again in a loop. The added effect, compared with an endpoint that gives no answer, is memory pressure on the other units of the host and very large error text in the log.

**Evidence.**

- `crates/market_data/src/evm_rpc.rs:202`: `.text()` post_once reads the complete response body. The client at lines 47-50 sets only a total timeout, and Cargo.toml:68 enables the reqwest gzip feature.
- `crates/market_data/src/monad_blocks.rs:114`: `ids.push(head.block_id.clone());` BlockLifecycle keeps each new block ID of a Proposed head, with no limit on heights or on IDs for each height, until a Finalized head arrives.

**Recommendation.** In EvmRpcClient::post_once and ClickHouseClient::query, refuse a Content-Length above a limit and read the body as a stream with a byte limit. Cut the body to a short length in the error text at crates/market_data/src/evm_rpc.rs:72 and :76 and crates/market_data/src/monad_blocks.rs:70. Limit the number of heights and the number of proposals for each height in BlockLifecycle::observe and Speculator::on_proposed. Add MemoryMax to the recorder unit text in src/algo_trading/deployment/services.py.

**Verification.** One verifier examined the weakness, confirmed each cited line, and confirmed severity low. The verifier added one partial control: the default limit of 64 MiB for one websocket message.

<a id="rec-20"></a>
### REC-20 · Low · Recorders and data tools load .env from the working directory or a parent directory, and accept generic and clear-text endpoint settings

- Severity: Low. Status: Verified. Category: configuration-default.
- Components: Recorder entry points (all venues); feed_replay, finalize_market_data_files, and signal_sampling binaries; Shared recorder websocket helper; Generated recorder systemd unit
- Locations: `crates/market_data/src/binance/mod.rs:94`, `crates/market_data/src/binance/mod.rs:606`, `crates/market_data/src/bin/feed_replay/main.rs:16`, `crates/market_data_backfill/src/bin/finalize_market_data_files.rs:15`, `crates/signal_sampling/src/main.rs:31`, `crates/market_data/src/kuru2/archive.rs:111`, `crates/market_data/src/recorder_websocket.rs:169`, `src/algo_trading/deployment/services.py:386`

Each recorder entry point and several data tools call `dotenv()`, which reads `.env` from the working directory or the nearest parent directory and sets each variable that is not set. The recorders also accept generic names (`WS_URL`, `DATA_DIR`, `RPC_URL`) and `ws://` or `http://` endpoints with no refusal and no start-up report. The generated unit uses the repository checkout as the working directory, so a developer `.env` file in the checkout on a host silently supplies each variable that the unit and the environment file do not set, such as an RPC or websocket endpoint.

**Impact.** A file outside the deployment configuration can change the endpoint, the market data root, or the segment spool of a recorder or a data tool. A recorder then records and publishes data from a wrong or clear-text endpoint, or a repair tool writes spool events to a wrong directory. The live trading bot does not load `.env` in this manner (crates/runtime/src/secrets_env.rs:13 loads only an explicit path), so signing keys and order entry are not in scope.

**Evidence.**

- `crates/market_data/src/binance/mod.rs:94`: `dotenv().ok();` The recorder loads `.env` from the working directory or a parent directory before it reads its configuration. The same call is in each recorder entry point and in the data tools.
- `crates/market_data/src/binance/mod.rs:606`: `let ws_url = env_var_any(&["BINANCE_WS_URL", "WS_URL"]);` The generic name `WS_URL` selects the endpoint. Seven recorders accept this fallback name.

**Recommendation.** Remove the implicit `dotenv()` call from the recorder binaries that run as services, or load only a path that the operator gives, as `crates/runtime/src/secrets_env.rs` does. Remove the generic fallback names `WS_URL`, `DATA_DIR`, `BOOK_CHANNEL`, `RPC_URL`, and `RPC_WEBSOCKET_URL`. In `connect_websocket` and the REST clients, refuse `ws://` and `http://` endpoints that are not on the loopback interface unless an explicit test variable permits them. Print the host of each effective endpoint and the root at start. Correct the statement in docs/quickstart.md:106 for the case where a `.env` file is in the checkout on the host.

**Verification.** Two verifiers examined the weakness and confirmed the code facts; one gave severity info and one gave severity low, and the entry keeps low because a hand-started recorder or tool gives a local user a real path. The verifiers corrected these points: the load is in every recorder entry point and several tools, the shared environment file is a configuration hazard and not an attack path, the finalizer path applies only when the operator omits `--root`, and the forged data path needs more variables. Four other reports of the same weakness have no verdict.

<a id="rec-21"></a>
### REC-21 · Low · Recorders do not check venue sequence numbers, so a lost book message leaves a wrong book valid

- Severity: Low. Status: Verified. Category: trust-in-external-data.
- Components: Coinbase, Lighter, and Kraken recorders
- Locations: `crates/market_data/src/coinbase.rs:306`, `crates/market_data/src/coinbase.rs:341`, `crates/market_data/src/coinbase.rs:602`, `crates/market_data/src/lighter.rs:340`, `crates/market_data/src/lighter.rs:342`, `crates/market_data/src/kraken/mod.rs:334`, `docs/architecture/feed-validity.md:346`

**Impact.** The feed stays valid with a wrong book until the recorder starts again. A strategy can price from a level that is not in the venue book. The archive has the same error, so replay and research results are also wrong.

**Evidence.**

- `crates/market_data/src/coinbase.rs:341`: `` `source_sequence: envelope.sequence_num,`. crates/market_data/src/coinbase.rs:306 `"subscriptions" | "heartbeats" => Ok(()),`. crates/market_data/src/lighter.rs:340-342 `let source_sequence = message.order_book.nonce;` / `let offset = message.order_book.offset.or(message.offset);` / `let begin_nonce = message.order_book.begin_nonce;`. crates/market_data/src/kraken/mod.rs:334-337 `if !message.snapshot && !market.synced {` / `continue;`. docs/architecture/feed-validity.md:346-347 `A drop between the venue and the recorder: no recorder checks the venue's own sequence.` Measurement on the checked-in fixture tests/fixtures/market_data/lighter/perp/events/MON/2026/06/23/1782225369170555000_1782225489456675000.avro: `beginNonce` is equal to the `sourceSequence` of the row before on 358 of 358 consecutive book rows. The venue thus gives a continuity check that the recorder does not use. ``

**Recommendation.** Make the recorder exit when the venue sequence shows a gap. The restart subscribes again and gets a new snapshot. For Coinbase, track `sequence_num` for each message of the connection. For Lighter, require `begin_nonce` equal to the last `nonce`. For Kraken, exit when no snapshot arrives in a short time after the subscribe request.

**Verification.** 2 of 2 verifier checks confirm the weakness. Correction from a verifier: Severity: low, not medium. The only party that can cause the condition is the venue, and a venue with intent can already send a wrong book with correct sequences. Describe the finding as a fault-tolerance gap: a venue fault that drops one book message leaves a wrong level until a later update sets or crosses that level, or until the recorder restarts. Add the mitigation that a later update for the same price level corrects it. The Kraken part is narrower than the title: Kraken detects the loss with the checksum, and the gap is only the unlimited wait for the new snapshot after the resubscribe (kraken/mod.rs:334-337, :215-227). The recommendation is correct. For Coinbase, the check must count each message of the connection, including `heartbeats` and `subscriptions` messages, because `sequence_num` is a connection counter. Correction from a verifier: Change the severity from medium to low. The precondition (a malicious venue) already gives the attacker a wrong book without a sequence gap, so the finding is a fault-tolerance and hardening gap, not an attack path. State that the wrong level stays only until a later update sets that level again or crosses it, or until a restart. For Kraken, state that the checksum detects the lost message and the recorder sends a resubscribe (kraken/mod.rs:215-227); the remaining gap is only the missing time limit on the wait for the snapshot. Add crates/market_data/src/coinbase.rs:357 and crates/market_data/src/lighter.rs:365 to the locations. The recommendation is correct.

<a id="rec-22"></a>
### REC-22 · Low · The OKX recorder does not check prevSeqId or checksum, and no later book image corrects the book

- Severity: Low. Status: Verified. Category: trust-in-external-data.
- Components: OKX recorder book handling (crates/market_data/src/okx.rs)
- Locations: `crates/market_data/src/okx.rs:712`, `crates/market_data/src/okx.rs:363`, `crates/market_data/src/okx.rs:345`

The OKX recorder reads only `ts`, `seqId`, `bids`, and `asks` from each book message, so it ignores the `prevSeqId` and `checksum` fields that the venue sends. When one level update does not arrive in sequence, the recorder publishes and archives each later update as valid, and it writes no later book image. A wrong level can stay in the book of a consumer and in replay until a later update replaces it, a crossing update removes it, or the recorder restarts.

**Impact.** A strategy can read an OKX book with wrong levels as valid, and the archive holds the same error for replay. A malicious venue can send wrong prices directly, so the gap gives it no new power.

**Evidence.**

- `crates/market_data/src/okx.rs:712`: `struct WsBook<'a> {` The struct at lines 712-721 has fields for `ts`, `seqId`, `bids`, and `asks` only. serde ignores `prevSeqId` and `checksum`.
- `crates/market_data/src/okx.rs:363`: `source_sequence: json_i64(book.sequence_id.as_ref()),` `handle_books` appends each message with its `seqId` and does no comparison with the sequence before it.

**Recommendation.** Add `prevSeqId` and `checksum` to `WsBook` in crates/market_data/src/okx.rs. In `handle_books`, compare `prevSeqId` with the last `seqId` of the instrument, with the exceptions that OKX documents (the keep-alive message and the sequence reset). On a mismatch, publish an empty book image and subscribe again, or exit so that systemd restarts the recorder. Verify the checksum, and add a minute book image as the Binance, Bybit, and Kraken recorders have.

**Verification.** One verifier examined the weakness and confirmed it at severity low with no corrections. The verifier confirmed that no code in the recorder reads `prevSeqId` or `checksum` and that the peer recorders have a check.

<a id="rec-23"></a>
### REC-23 · Low · The Perpl recorder does not compare its live book with the chain

- Severity: Low. Status: Verified. Category: other.
- Components: Perpl recorder in follow mode (crates/market_data/src/perpl/venue.rs); OnchainVenue trait (crates/market_data/src/onchain/mod.rs)
- Locations: `crates/market_data/src/onchain/mod.rs:249`, `crates/market_data/src/perpl/venue.rs:268`, `crates/market_data/src/onchain/engine.rs:505`, `crates/market_data/src/crystal/venue.rs:306`, `crates/market_data/src/perpl/venue.rs:111`

The on-chain recorder engine calls OnchainVenue::verify one time for each window, but PerplVenue does not implement it and the default does nothing. Crystal, KURU2, and the CLMM venue implement the check. A Perpl book that a decoder error, an event that the decoder does not model, or a dropped log makes wrong thus stays on the live stream and in the archive until a restart with a successful chain walk.

**Impact.** Consumers keep a wrong Perpl book that does not cross as valid (docs/architecture/feed-validity.md:17-18), and the archive records it. The wrong book stays until the recorder restarts and the resume walk succeeds; when the walk fails, the recorder falls back to the archived book snapshot (crates/market_data/src/perpl/venue.rs:111). Long persistence applies only when the recorder does not restart, or when the walk is off or fails on each restart.

**Evidence.**

- `crates/market_data/src/onchain/mod.rs:249`: `async fn verify(&self, _state: &mut Self::State, _at: &BlockRef) -> Result<()> {` The default returns Ok(()) at line 250. The impl for PerplVenue that starts at crates/market_data/src/perpl/venue.rs:268 has no override.
- `crates/market_data/src/crystal/venue.rs:306`: `async fn verify(&self, state: &mut CrystalState, at: &BlockRef) -> Result<()> {` Crystal walks the chain, compares the orders, and reseeds the book from the walk (lines 307-314).

**Recommendation.** Implement OnchainVenue::verify for PerplVenue with the chain walk at the window boundary block. Log and count each difference, and replace the book from the walk. Decide explicitly what a walk failure does: Crystal returns the error and ends the recorder (crates/market_data/src/crystal/venue.rs:307), and KURU2 logs the failure and continues (crates/market_data/src/kuru2/venue.rs:277-280). Start a new publisher session after a repair, so that seeded consumers seed again.

**Verification.** One verifier examined the weakness and confirmed each code fact, including that no Perpl follow path compares the live book with the chain. The verifier corrected the attacker scope (the check does not cover a dishonest RPC endpoint), the impact wording (the months-long persistence in the code comment describes the archive re-seed path that the default resume walk now replaces), and asked for an explicit failure policy in the recommendation.

<a id="rec-24"></a>
### REC-24 · Low · The rotating writer takes the segment window from the row timestamp with no check against the local clock, and Databento rows carry the vendor timestamp

- Severity: Low. Status: Verified. Category: trust-in-external-data.
- Components: RotatingAvroWriter (crates/market_data/src/rotating_writer.rs); Databento recorder (crates/market_data/src/databento.rs)
- Locations: `crates/market_data/src/rotating_writer.rs:85`, `crates/market_data/src/rotating_writer.rs:144`, `crates/market_data/src/rotating_writer.rs:196`, `crates/market_data/src/rotating_writer.rs:108`, `crates/market_data/src/databento.rs:499`, `crates/market_data/src/databento.rs:593`

The Databento recorder gives the vendor `ts_recv` value to `RotatingAvroWriter::append` as the segment clock, and no code compares it with the local clock. One record with a timestamp far in the future closes the open segment under the name of its full window and opens a segment in a future date directory. All later rows of that market go into this segment until the recorder stops, and the segment then gets a name with a start after its stop.

**Impact.** The rows of that market for the remaining part of the run are in a segment that replay cannot find by date. The segment before it shows coverage of a full window that it does not have. The segment index gets a row with a future start. The verifier found no change to the live stream from this weakness.

**Evidence.**

- `crates/market_data/src/databento.rs:499`: `let timestamp_ns = event.ts_recv_ns;` The vendor receive time is the timestamp that the writer uses to select the segment window.
- `crates/market_data/src/rotating_writer.rs:144`: `let stop_ns = current.segment_end_ns.min(now_ns);` `now_ns` is the row timestamp on this path, so a future timestamp gives the closed segment the name of its full window.

**Recommendation.** In `MarketRuntime::append_event` of the Databento recorder, compare `ts_recv_ns` with the local clock and exit with an error when the difference is above a limit (for example 60 s), or use the local receive time for the window. As a second control, make `RotatingAvroWriter::append` refuse a timestamp that is more than a small tolerance after the local clock.

**Verification.** One verifier examined the weakness and confirmed each step in the code at severity low with no corrections. A second report of the same weakness has no verdict; its claims about feed age on the live stream are not confirmed and are not in this entry.

<a id="rec-25"></a>
### REC-25 · Low · The websocket helper has no handshake or idle time limit and no TCP keepalive, and some recorders have no silence limit

- Severity: Low. Status: Verified. Category: network-transport.
- Components: Shared recorder websocket helper (crates/market_data/src/recorder_websocket.rs); Binance, Coinbase, and Hyperliquid recorder loops
- Locations: `crates/market_data/src/recorder_websocket.rs:183`, `crates/market_data/src/recorder_websocket.rs:173`, `crates/market_data/src/recorder_websocket.rs:175`, `crates/market_data/src/binance/mod.rs:271`, `crates/market_data/src/hyperliquid.rs:159`, `crates/market_data/src/coinbase.rs:176`, `crates/market_data/src/kraken/mod.rs:133`

`connect_websocket` puts no time limit on the TLS and websocket handshake and sets no TCP keepalive, and the Binance, Coinbase, and Hyperliquid loops wait on `ws.next()` with no silence limit and no periodic ping. A connection that goes silent without a FIN or RST leaves the recorder process alive and silent, so systemd does not restart it. An attacker on the network path can thus make a feed stop continue after the attack ends, until an operator restarts the unit.

**Impact.** The live stream and the archive of that recorder stay silent until an operator restarts the unit. The strategy marks the feed stale after 30 s and cancels its orders, so it does not trade. A live-only venue gets a data gap, and the open segment gets the name of its full window.

**Evidence.**

- `crates/market_data/src/recorder_websocket.rs:183`: `let (ws, _) = client_async_tls_with_config(request, stream, Some(config), None).await?;` The TLS and websocket handshake has no time limit. The socket gets `set_nodelay` only (line 175).
- `crates/market_data/src/binance/mod.rs:271`: `message = ws.next() => {` The `select!` has no silence arm. The Coinbase and Hyperliquid loops have the same shape.

**Recommendation.** In `connect_websocket`, put `tokio::time::timeout` around the connect and `client_async_tls_with_config`, and enable TCP keepalive with short probes or set TCP_USER_TIMEOUT on the socket. Add one shared silence limit to each recorder loop, as the Kraken recorder has, so that the recorder exits with an error and systemd restarts it.

**Verification.** One verifier examined the weakness and confirmed it at severity low. The verifier corrected one point: the kernel SYN retry limit ends the TCP connect step after approximately two minutes, so only the TLS and websocket handshake can stall with no limit. A second report of the same weakness has no verdict.

<a id="rec-26"></a>
### REC-26 · Low · Venue text goes into error logs without a size limit and without an escape

- Severity: Low. Status: Verified. Category: injection.
- Components: Error paths of the Coinbase, Kraken, Hyperliquid, Lighter, HelloTrade, and Databento recorders; Market definition REST lookup (crates/venues/src/market_rest.rs)
- Locations: `crates/market_data/src/coinbase.rs:299`, `crates/market_data/src/coinbase.rs:301`, `crates/market_data/src/kraken/mod.rs:311`, `crates/market_data/src/hyperliquid.rs:277`, `crates/market_data/src/lighter.rs:306`, `crates/venues/src/market_rest.rs:25`, `crates/market_data/src/databento.rs:437`, `docs/operations/deployment.md:187`

The recorders put the full text of a venue websocket frame or REST error body into the error text, and the process prints it to stderr with no length limit and no escape of line breaks or control characters. A hostile or compromised venue endpoint can thus write false lines into the recorder journal, for example a line with `git_commit=` that the deployment document tells operators to search for with `tail -1`, and can write a large volume for each restart. The REST error texts also include the request URL, so an operator-set endpoint URL with a token in it goes to the journal.

**Impact.** False journal lines and journal volume on the recording host. HelloTrade has only the size problem, because it prints a `serde_json::Value`, which escapes control characters.

**Evidence.**

- `crates/market_data/src/coinbase.rs:299`: `serde_json::from_str(text).with_context(|| format!("bad Coinbase message {text}"))?;` The full frame goes into the error text. The Kraken, Hyperliquid, and Lighter recorders use the same pattern.
- `crates/venues/src/market_rest.rs:25`: `return Err(format!("{venue} request {url} failed: {status}: {body}"));` The URL and the full REST error body go into the error text.

**Recommendation.** Add one shared function in crates/market_data/src/recorder_common.rs that cuts venue text to a small length (for example 512 bytes) and escapes control characters. Use it in each `with_context` and `bail!` that includes a frame, a response body, or a URL, including `get_json` in crates/venues/src/market_rest.rs, and remove the query and user parts from venue URLs in error texts.

**Verification.** One verifier examined the weakness and confirmed each quote at severity low. The verifier corrected three items: HelloTrade has only the size problem, the config watcher repeats the error only after a change to the recorded instruments file, and the venue error paths for valid JSON also permit false lines.

<a id="rec-27"></a>
### REC-27 · Low · Venue websocket messages, REST replies, and writer queues have no byte limit, and recorder units have no memory limit

- Severity: Low. Status: Verified. Category: denial-of-service.
- Components: Shared recorder websocket helper (crates/market_data/src/recorder_websocket.rs); Background Avro writer queue; Venue REST clients (market definition lookup, Binance depth snapshot); Generated recorder systemd unit
- Locations: `crates/market_data/src/recorder_websocket.rs:182`, `crates/market_data/src/background_avro_writer.rs:8`, `crates/venues/src/market_rest.rs:20`, `crates/market_data/src/binance/depth_snapshot.rs:69`, `crates/market_data/src/binance/book_sync.rs:28`, `crates/market_data/src/binance/mod.rs:1021`, `crates/market_data/src/binance/mod.rs:407`, `src/algo_trading/deployment/services.py:403`

`connect_websocket` keeps the library message limit (64 MiB for a message in the pinned tungstenite version), the REST clients read the full body with gzip decoding on and only a time limit, and the writer queue and the Binance diff buffer have count limits, not byte limits. The generated recorder unit has no `MemoryMax`, and recorders share the prod host with strategy processes. A malicious or compromised venue endpoint can thus make a recorder use very large quantities of memory, CPU, and journal space; the usual result is a recorder restart, and memory pressure on other processes is possible but not sure.

**Impact.** The kernel can stop the recorder, and systemd starts it again. The feed of that venue goes silent during this time. Memory pressure can slow or stop other processes on the prod host. The journal can get full venue message text, because parse errors include the message.

**Evidence.**

- `crates/market_data/src/recorder_websocket.rs:182`: `let config = WebSocketConfig::default().read_buffer_size(WEBSOCKET_READ_BUFFER_BYTES);` Only the read buffer size changes. The library default message and frame limits stay.
- `crates/market_data/src/background_avro_writer.rs:8`: `const BACKGROUND_WRITER_QUEUE_CAPACITY: usize = 65_536;` The writer queue limit is a count of commands. Each command owns a parsed event of any size.

**Recommendation.** Add `MemoryMax` (and `MemoryHigh`) to the recorder unit that `src/algo_trading/deployment/services.py` generates, as the LiveViewer unit has. In `connect_websocket`, set `max_message_size` and `max_frame_size` to a value that fits the largest valid venue message. Read REST bodies with a byte limit in `market_rest::get_json` and in the Binance depth snapshot client. Limit the unknown field report to a fixed number of names, and cut venue text to a fixed length in errors.

**Verification.** Two verifiers examined the weakness and confirmed it at severity low with no corrections. They confirmed the library limits of 64 MiB for a message and 16 MiB for a frame from the pinned crate version. A third report of the same weakness has no verdict; its statements are used only where the two confirmed members support them.

<a id="rec-28"></a>
### REC-28 · Low · A native ID from the recorded instruments file becomes a directory name without a path check

- Severity: Low. Status: Verified. Category: path-traversal.
- Components: Databento, Hyperliquid, Coinbase, and HelloTrade recorders; shared rotating writer
- Locations: `crates/market_data/src/databento/config.rs:79`, `crates/market_data/src/databento.rs:756`, `crates/market_data/src/rotating_writer.rs:218`, `crates/market_data/src/avro_files.rs:112`, `crates/market_data/src/hyperliquid.rs:735`, `crates/market_data/src/coinbase.rs:661`, `crates/market_data/src/hellotrade/mod.rs:80`, `crates/market_data/src/rotating_writer.rs:24`

**Impact.** Open segments of all venues on the host get wrong names and early spool events, or the recorder deletes them. Data of live-only venues for those windows is lost or has a wrong registration. The other recorders start again, which interrupts their live streams. A relative or absolute raw symbol also makes the recorder create directories and segment files outside its tree.

**Evidence.**

- `crates/market_data/src/databento/config.rs:78-80`: `` `ensure!(` / `!raw_symbol.is_empty() && normalize_raw_symbol(&raw_symbol) == raw_symbol,`. crates/market_data/src/databento.rs:756 `market_dir: market.raw_symbol.clone(),`. crates/market_data/src/rotating_writer.rs:218 `let mut dirs = vec![spec.dataset_dir.join(&spec.market_dir)];`. crates/market_data/src/avro_files.rs:111-112 `let Some(stop_ns) = readable.last_timestamp_ns else {` / `fs::remove_file(path).with_context(|| format!("failed to remove {}", path.display()))?;`. crates/market_data/src/hyperliquid.rs:735 `market_dir: market.coin.clone(),`. crates/market_data/src/coinbase.rs:661 `market_dir: market.product_id.clone(),`. crates/market_data/src/hellotrade/mod.rs:80 `market_dir: market.raw_symbol.clone(),`. For comparison, crates/market_data/src/kraken/config.rs:136-138 replaces `/`, and crates/venues/src/lighter.rs:90-100 keeps only letters and digits. I did not run this path. ``

**Recommendation.** Refuse a native ID that is not one safe path component (no `/`, no `..`, not absolute) before it becomes `market_dir`. Do this check in one shared function that `RotatingWriterSpec` uses.

**Verification.** 2 of 2 verifier checks confirm the weakness. 2 reviewers reported it independently. Correction from a verifier: 1. Impact, last sentence: for the Databento recorder, a false raw symbol does not make a segment file outside the tree in normal use. The writer creates directories and the file only in `open_file`, which runs on the first `append` for that market (crates/market_data/src/rotating_writer.rs:119-129, 150-160). The genuine gateway sends no rows for an unmapped symbol, and the recorder exits at `ensure_mapped`. Limit the impact statement to the recovery sweep, or state that the file creation needs a gateway that maps the false symbol. 2. Preconditions: add that the directory `events/SPY/2026` must exist, because Linux resolves each path component before `..`. It exists when the recorder already recorded SPY in that year. The shorter entry `SPY/../../../..` has the same effect when `events/SPY` exists. 3. Scope of the sweep: more `..` components move the start directory above `MARKET_DATA_ROOT`. The sweep then touches each `<digits>.avro` file that the service user can write, for example a backfill staging root. `path.is_dir()` follows symbolic links (rotating_writer.rs:224). 4. Recommendation: also add the same single-component check to `_valid_native_id` in src/algo_trading/deployment/recorded_instruments.py:83-86, so the deployment tools refuse the entry before installation. 5. The repetition in step 7 is real, but each later sweep finds only files that other recorders opened after the previous sweep. The restart delay is 5 seconds plus the symbol mapping timeout.

<a id="rec-29"></a>
### REC-29 · Low · After a restart the Binance recorder publishes trades before it has a book and sends no book-lost marker

- Severity: Low. Status: Verified. Category: risk-control-bypass.
- Components: Binance recorder diff stream start sequence (crates/market_data/src/binance); Strategy publisher session handling (crates/runtime/src/bin/algo_mm_bot.rs)
- Locations: `crates/market_data/src/binance/diff_book.rs:180`, `crates/market_data/src/binance/diff_book.rs:189`, `crates/market_data/src/binance/mod.rs:504`, `crates/market_data/src/binance/diff_book.rs:223`, `crates/runtime/src/bin/algo_mm_bot.rs:1736`

A restarted Binance recorder on the diff stream (the default) publishes trades immediately in a new publisher session, but it buffers diffs and publishes no book envelope and no empty book image until a REST depth snapshot bridges them. The strategy does not hold the feed on a session change, so the feed stays valid on the book of the old session, and trade envelopes keep it fresh. With a normal REST reply the time is some seconds; if the REST depth request continues to fail, the retry has no limit and the condition has no time limit.

**Impact.** The strategy reads a book that misses all level changes after the restart, while the feed is valid and fresh. The strategy can quote from prices that are not current for that time.

**Evidence.**

- `crates/market_data/src/binance/diff_book.rs:180`: `DiffOutcome::Buffered { request_snapshot } => request_snapshot,` The buffered arm publishes nothing. Only the `DiffOutcome::Gap` arm appends the empty snapshot event (line 189), and a new process does not start in that arm.
- `crates/runtime/src/bin/algo_mm_bot.rs:1736`: `recorder restart or resync); the feed is not held",` A publisher session change with no missing sequence returns `holds: false`, so the feed keeps the old book.

**Recommendation.** Publish an empty book image (the `snapshot_event` call with empty levels, as in the `DiffOutcome::Gap` arm of `handle_depth_diff`) as the first envelope of each instrument in a new publisher session, so the feed is unseeded until `handle_depth_snapshot` accepts the first REST snapshot. Do the same for a market that the config refresh adds.

**Verification.** One verifier examined the weakness and confirmed it with no corrections at severity low. The verifier noted that the case with no time limit needs the REST depth request to fail while the websocket stays up.

<a id="rec-30"></a>
### REC-30 · Low · Diagnostic keys from caller-chosen values grow with no limit and go to the log, the spool, and Postgres

- Severity: Low. Status: Verified. Category: denial-of-service.
- Components: SummarizedDiagnostics (crates/market_data/src/diagnostics.rs); Perpl recorder normalizer (crates/market_data/src/perpl/normalize_events.rs); Diagnostic spool ingestion (src/algo_trading/market_data/metadata_db.py)
- Locations: `crates/market_data/src/diagnostics.rs:79`, `crates/market_data/src/diagnostics.rs:37`, `crates/market_data/src/perpl/normalize_events.rs:277`, `crates/market_data/src/perpl/normalize_events.rs:61`, `crates/market_data/src/perpl/decode.rs:11`, `crates/market_data/src/diagnostics.rs:266`, `src/algo_trading/market_data/metadata_db.py:233`

The Perpl recorder reads the market ID of an order request from a caller-chosen word and records each market ID that it does not record as a new diagnostic key. The set of seen keys has no limit and no code removes a key from it. Each new key writes one line to stderr, and each key in a summary becomes one JSON object in the diagnostic spool and one row in Postgres.

**Impact.** The recorder memory grows by one small key for each request with a new market ID. The journal gets one line for each new key, and a journal rate limit can then drop other lines of the unit. The diagnostics table in the segment index database gets one row for each key and flush interval. The gas cost of one request for each key bounds the attack.

**Evidence.**

- `crates/market_data/src/diagnostics.rs:79`: `let first_seen_key = self.seen_keys.insert(key.clone());` Each new key goes into seen_keys. flush_at() clears only pending (crates/market_data/src/diagnostics.rs:138).
- `crates/market_data/src/perpl/decode.rs:11`: `perp_id: caller_word_to_u64(&words[0])?,` The market ID comes from a caller-chosen word. normalize_event() records it as an unconfigured market at crates/market_data/src/perpl/normalize_events.rs:277-278.

**Recommendation.** In SummarizedDiagnostics::record_at(), limit the number of different keys in seen_keys and in pending (for example 1,024) and count all other keys under one overflow key. In record_unconfigured_market() in crates/market_data/src/perpl/normalize_events.rs, limit the rate of the first-seen eprintln! line.

**Verification.** One verifier examined the weakness and confirmed all quotes, the missing key limit, and the path from the log filter to Postgres, with no correction. The verifier could not confirm from the repository that a refused request emits a log; that claim comes from a code comment only.

<a id="rec-31"></a>
### REC-31 · Low · KURU2 recorder publishes more size than the venue shows for orders with minSizeAfterBlock, and a failed book check only writes a log line

- Severity: Low. Status: Verified. Category: trust-in-external-data.
- Components: crates/market_data/src/kuru2/book.rs (Kuru2Book::apply_book) and crates/market_data/src/kuru2/venue.rs (Kuru2Venue::verify)
- Locations: `crates/market_data/src/kuru2/book.rs:198`, `crates/market_data/src/kuru2/book.rs:206`, `crates/market_data/src/kuru2/venue.rs:261`, `crates/market_data/src/kuru2/venue.rs:269`, `crates/market_data/src/kuru2/venue.rs:283`

**Impact.** A market participant shows depth on the live stream that the venue does not show. Signals that use depth, book imbalance, or price for size take the false depth. Each Feed receives no signal that the book is wrong.

**Evidence.**

- `crates/market_data/src/kuru2/book.rs:199-201`: `` `// The contract caps a stale order's visible size from the` `// block after `minSizeAfterBlock`, without an event. This` `// book keeps the full size, so depth can overstate it.` crates/market_data/src/kuru2/book.rs:206 `self.warned_reduce_after_block = true;` crates/market_data/src/kuru2/venue.rs:269 `if local != chain {` followed by `eprintln!` only, and :283 `Ok(())` docs/venues/market-data/kuru2.md:173-174 "A live feed on such a book is fresh and wrong, and is caught only if it crosses." ``

**Recommendation.** Model the cap: apply min_size_after_block at block boundaries. Until then, when the check finds a difference, publish a status on the live stream that makes the Feed invalid, or send an alarm. Count the differences and export the count. Write a warning for each order of this type, with a rate limit.

**Verification.** 2 of 2 verifier checks confirm the weakness. Correction from a verifier: Add one existing mitigation: a fill of the order sets its size from the trade record (`let remaining = record.updated_size;` and `order.size_raw = remaining;`, crates/market_data/src/kuru2/book.rs:300-306). Thus the overstated size stays only until the first fill, a cancel, or the stale order rule removes the order. An order behind the best price can keep the false depth for a long time. Add that the warning is one for each market in each process run, because the flag starts as false in Kuru2Book::new (crates/market_data/src/kuru2/book.rs:91). Keep the note that the contract behavior comes from the repository comments and documentation only. Correction from a verifier: Severity: low, not medium. Impact: say that the false depth is the size of the order of the attacker only, and that the same depth is possible with a normal order at fill risk. The gain for the attacker is no fill risk and no time limit. Preconditions: the cap rule of the contract is not verifiable from this repository; keep this statement. Attack path step 2: the flag is in memory only (crates/market_data/src/kuru2/book.rs:91), thus the recorder writes the warning again for the first such order after each restart. Existing mitigations: add that a trade against the order sets its remaining size and thus corrects the book. Recommendation: no change. An exported counter or a Feed status for a failed comparison is the practical first step, because the recorder cannot repair the book from an aggregate view.

<a id="rec-32"></a>
### REC-32 · Low · Order-keyed recorders scan all resting orders for each record and write all orders and bands in each snapshot, with no limit

- Severity: Low. Status: Verified. Category: denial-of-service.
- Components: crates/market_data/src/kuru2/book.rs; crates/market_data/src/stale_orders.rs; crates/feed/src/stale_orders.rs; crates/market_data/src/kuru/normalize.rs
- Locations: `crates/feed/src/stale_orders.rs:25`, `crates/market_data/src/kuru2/book.rs:164`, `crates/market_data/src/stale_orders.rs:25`, `crates/market_data/src/kuru2/book.rs:541`, `crates/market_data/src/kuru2/book.rs:441`, `crates/market_data/src/kuru/normalize.rs:286`, `crates/market_data/src/kuru/normalize.rs:317`

For each record, the KURU2 recorder calls remove_stale_orders, and each piece of crossing evidence examines each resting order in a hash map with no price index. Each minute the snapshot code sorts and writes each order and each band, and no limit exists on the number of orders, the number of bands, or the snapshot size. A market participant who rests a very large number of orders can make the recorder slow and the live stream late, but the cost is high: approximately 100,000 orders lock approximately 1,000,000 USDC across approximately 1,600 accounts.

**Impact.** The time for each record, and the memory and disk use for each snapshot, increase with the number of resting orders. The recorder can become slower than the chain, which makes the live stream late. It is not confirmed that a book snapshot above the NATS payload limit stops the recorder.

**Evidence.**

- `crates/feed/src/stale_orders.rs:25`: `self.resting_orders()` orders_crossed_by filters all resting orders for each piece of crossing evidence. The comment at lines 21-23 says that a book in price order can use a lookup instead.
- `crates/market_data/src/kuru2/book.rs:164`: `remove_stale_orders(self, &instrument, &updates);` Kuru2Book::apply runs the scan after each record.

**Recommendation.** In Kuru2Book, keep the resting orders in price order for each side and implement orders_crossed_by with a range lookup on CrossingEvidence::crossed_prices. Add an alarm for the number of orders and bands in a market. Set a limit for the snapshot size in stored_snapshot and book_snapshot, and publish a status when the book is above the limit.

**Verification.** One verifier examined the weakness and confirmed it at severity low with changes. The verifier corrected the documentation line numbers, added the cost for the attacker, and kept the statement about the NATS payload limit as not confirmed.

<a id="rec-33"></a>
### REC-33 · Low · Perpl checkpoint and archive files have no integrity check, and temporary files have fixed names

- Severity: Low. Status: Verified. Category: input-validation.
- Components: Perpl recorder: expired_orders.json checkpoint (crates/market_data/src/perpl/expired.rs); Perpl recorder: book snapshot recovery (crates/market_data/src/perpl/recover.rs); On-chain window file writer (crates/market_data/src/onchain/files.rs)
- Locations: `crates/market_data/src/perpl/expired.rs:152`, `crates/market_data/src/perpl/expired.rs:151`, `crates/market_data/src/perpl/expired.rs:65`, `crates/market_data/src/perpl/venue.rs:127`, `crates/market_data/src/perpl/recover.rs:131`, `crates/market_data/src/onchain/files.rs:217`

The Perpl recorder trusts expired_orders.json and the newest archived book snapshot with no integrity check, and a decode error or an unknown label in the checkpoint stops the start on the archive path and on the chain walk path. A changed side in the checkpoint makes the normalizer put a renewed order on the wrong side. The checkpoint writer and the window file writer use temporary files with fixed names and open them in a mode that follows a symbolic link and overwrites the target.

**Impact.** The recorder does not start, or it starts from a wrong book, or it overwrites a file that the recorder account can write. The direct impact is small because of the access that the attack needs.

**Evidence.**

- `crates/market_data/src/perpl/expired.rs:152`: `let mut handle = fs::File::create(&tmp)?;` The temporary name is fixed (line 151: path.with_extension("json.tmp")), and File::create follows a symbolic link. The window writer does the same with a fixed .partial name (crates/market_data/src/onchain/files.rs:217-224).
- `crates/market_data/src/perpl/expired.rs:65`: `other => bail!("unknown persisted order type {other}"),` load_into() has no fallback. The seed calls it on the chain walk path (crates/market_data/src/perpl/venue.rs:127) and on the archive path (crates/market_data/src/perpl/venue.rs:348).

**Recommendation.** In the checkpoint writer in crates/market_data/src/perpl/expired.rs and the window writer in crates/market_data/src/onchain/files.rs, create temporary files with OpenOptions::create_new and a random name, and set the file mode explicitly. In PerplVenue::walked_seed, treat an unreadable expired_orders.json as a warning with an empty set when the chain walk succeeds. Document that only the recorder account can have write access to MARKET_DATA_ROOT.

**Verification.** One verifier examined the weakness and confirmed all quotes, the missing integrity check, the fixed temporary names, and the stated mitigations, with no correction. The verifier added that a bad checkpoint file stops the start on the default chain walk path also.

<a id="rec-34"></a>
### REC-34 · Low · The Binance snapshot fetcher has no request budget and does not obey Retry-After

- Severity: Low. Status: Verified. Category: denial-of-service.
- Components: Binance recorder diff book snapshot fetcher (crates/market_data/src/binance)
- Locations: `crates/market_data/src/binance/diff_book.rs:201`, `crates/market_data/src/binance/diff_book.rs:243`, `crates/market_data/src/binance/depth_snapshot.rs:73`, `crates/market_data/src/binance/book_sync.rs:174`, `crates/market_data/src/binance/depth_snapshot.rs:12`, `src/algo_trading/deployment/services.py:403`

Each break in the diff update ID sequence starts a REST depth fetch immediately, and a snapshot that bridges sets the retry delay back to 500 ms, so the backoff applies only to a failed or unbridged fetch. The process has no request weight budget for all markets, and `fetch` does not read `Retry-After` on status 429 or 418. A venue stream with repeated gaps can thus push the recorder above the IP request limit of Binance, and an IP ban stops all Binance recorders on that address from seeding a book or starting.

**Impact.** All Binance recorders on the IP address can lose REST access, which gives a recording gap on a live-only venue and holds the strategies that read those feeds. A failed fetch does not end the process; a restart loop with one `exchangeInfo` request each 5 s starts only after a different event ends it.

**Evidence.**

- `crates/market_data/src/binance/diff_book.rs:201`: `if request_snapshot && !diff_book.fetch_in_flight {` A gap starts a fetch immediately. The only limit is one fetch in flight for each market.
- `crates/market_data/src/binance/depth_snapshot.rs:73`: `if !status.is_success() {` The error path bails with the status and body and reads no `Retry-After` header.

**Recommendation.** In crates/market_data/src/binance/diff_book.rs, add a minimum interval between snapshot fetches for one market and do not reset `retry_delay` to `FIRST_RETRY_DELAY` immediately after a bridge. Add one request weight budget to `SnapshotFetcher` for the process. In `fetch` in depth_snapshot.rs, read `Retry-After` on status 429 and 418 and stop all REST requests for that time.

**Verification.** One verifier examined the weakness and confirmed it at severity low. The verifier corrected the last step (a failed fetch schedules a retry and does not make the recorder exit), stated the attacker as a venue fault and not a third party, and added two locations.

<a id="rec-35"></a>
### REC-35 · Low · The Lighter recorder can publish a level update as a full book snapshot

- Severity: Low. Status: Verified. Category: input-validation.
- Components: Lighter recorder (crates/market_data/src/lighter.rs); Coinbase recorder (crates/market_data/src/coinbase.rs); Feed (crates/feed/src/lib.rs)
- Locations: `crates/market_data/src/lighter.rs:337`, `crates/market_data/src/lighter.rs:799`, `crates/market_data/src/lighter.rs:357`, `crates/market_data/src/lighter.rs:343`, `crates/market_data/src/coinbase.rs:333`, `crates/feed/src/lib.rs:527`

`handle_order_book` returns without a log line when the message time is before the start lookback, and it returns before it sets `book_initialized`, so a dropped subscribe snapshot leaves the market not seeded. The next level update then passes `should_treat_order_book_as_snapshot` and the recorder archives and publishes only its changed levels as a full book snapshot. A consumer replaces its Lighter book with those levels and the feed is valid immediately, so a level far from the touch can show as the best bid or best ask until the missing levels change.

**Impact.** Live consumers and the archive get a wrong full book for a Lighter market after a recorder start. The Coinbase recorder has the same filter on its snapshot, with a smaller effect: consumers seed from level updates, which is the usual behavior for a late consumer.

**Evidence.**

- `crates/market_data/src/lighter.rs:337`: `if timestamp_ns < self.min_event_timestamp_ns {` The return on the next line comes before `market.book_initialized = true;` at line 357 and prints nothing.
- `crates/market_data/src/lighter.rs:799`: `!book_initialized || message_type != Some("update/order_book")` A level update on a market that is not seeded becomes `LighterPayload::Snapshot`. Each message whose type is not `update/order_book` does also.

**Recommendation.** In `handle_order_book` in crates/market_data/src/lighter.rs, do not apply the `min_event_timestamp_ns` filter to a book snapshot. Change `should_treat_order_book_as_snapshot` to accept a snapshot only from a message with the type `subscribed/order_book`, and exit with an error when the first book message of a market is an update. Remove the same filter from the `snapshot` arm in crates/market_data/src/coinbase.rs.

**Verification.** One verifier examined the weakness, confirmed the code facts at severity low, and decoded the checked-in fixture to support the timestamp rule. The verifier replaced a location that is only a comment with crates/feed/src/lib.rs:527, and noted that a snapshot time older than 5 s is not confirmed from the repository.

<a id="rec-36"></a>
### REC-36 · Low · The OKX recorder drops the subscribe venue snapshot when its venue time is older than the start lookback

- Severity: Low. Status: Verified. Category: input-validation.
- Components: OKX recorder book handling (crates/market_data/src/okx.rs)
- Locations: `crates/market_data/src/okx.rs:354`, `crates/market_data/src/okx.rs:71`, `crates/market_data/src/bybit/mod.rs:411`

`handle_books` skips each book message whose venue `ts` is before the recorder start time minus the lookback (default 5 s), and it does this before it reads the `action`, so it also drops the one venue snapshot that OKX sends on subscribe, with no log line. If the recorder clock is more than the lookback ahead of the venue time, the recorder also drops each later level update and trade until the venue time passes the limit. A live consumer then keeps the book of the previous publisher session and applies new level updates to it, so the feed stays valid with a book that can be wrong until the next restart.

**Impact.** The segments of the run have no venue snapshot, and the live book of a consumer can be wrong while the feed is valid and fresh. The fault is operational and has no direct attacker gain.

**Evidence.**

- `crates/market_data/src/okx.rs:354`: `if timestamp_ns < self.min_event_timestamp_ns {` The filter runs on each book message before the `action` is read, so a message with the action `snapshot` is also skipped by the `continue` on the next line.
- `crates/market_data/src/bybit/mod.rs:411`: `// Unlike trades, nothing here is dropped as older than the lookback:` The Bybit recorder does not apply the lookback filter to book messages. The OKX recorder does.

**Recommendation.** In `handle_books` in crates/market_data/src/okx.rs, remove the `min_event_timestamp_ns` check for book messages and keep it for trades only. If a filter stays, never drop a message with the `action` value `snapshot`, and print a log line for each dropped book message.

**Verification.** One verifier examined the weakness and confirmed the code facts and the severity low. The verifier corrected the triggers: the repository proves only the clock trigger, the quiet instrument trigger is not verified because the repository does not say what OKX puts in the snapshot `ts`, and a malicious venue adds nothing because it can send a wrong book directly.

<a id="rec-37"></a>
### REC-37 · Low · UNIV3 and UNIV4 recorder panics when a swap moves a pool to the minimum tick, then fails again at each restart

- Severity: Low. Status: Verified. Category: denial-of-service.
- Components: crates/market_data/src/clmm/pool.rs (PoolState::liquidity_by_tick) and crates/market_data/src/clmm/book.rs (PoolBook::draw)
- Locations: `crates/market_data/src/clmm/pool.rs:96`, `crates/market_data/src/clmm/book.rs:198`, `crates/market_data/src/clmm/book.rs:200`, `crates/market_data/src/clmm/venue.rs:322`, `crates/market_data/src/onchain/engine.rs:650`

**Impact.** The recorder stops for all pools that it records, because one process records all recorded instruments of the venue. The live stream and the archive of these instruments stop until an operator removes the pool or changes the code.

**Evidence.**

- `crates/market_data/src/clmm/book.rs:198`: `` `let from = (center - DEPTH_TICKS).max(MIN_TICK);` crates/market_data/src/clmm/pool.rs:96 `let mut nets = self.net.range(from + 1..=self.tick).rev().peekable();` crates/market_data/src/clmm/pool.rs:77-78 `ensure!(` `(from..to).contains(&self.tick),` (this check passes when from is equal to the tick) The Rust standard library documents that BTreeMap::range panics if the range start is larger than the range end. ``

**Recommendation.** Skip the downward range when `from` is equal to the pool tick, or use a half-open range that cannot have a start larger than its end. Add tests at MIN_TICK and at MAX_TICK - 1. Return errors and do not panic on chain data. When one pool fails, hold that pool and continue to record the other pools.

**Verification.** 2 of 2 verifier checks confirm the weakness. 2 reviewers reported it independently. Correction from a verifier: Severity: low, not medium. The attack is practical only for a recorded pool with no position near the lowest ticks. For such a pool the cost is about two times the swap fee on the bid-side liquidity. Add the mitigation that any position at the lowest usable tick, also a dust position, blocks the attack, and an operator can add one. Add a second case of the same defect: when the chain state of a pool is already at the minimum tick with initialized ticks, `PoolBook::new` in `seed` (crates/market_data/src/clmm/venue.rs:287) panics and the recorder cannot start. Add to the recovery: an operator can also move the archive of the pool away, because `seed` then starts at the finalized head (venue.rs:267-274). The proposed channel applies the same log through the same book code, thus the panic can occur before the block is final. The locations and the recommendation are correct.

<a id="rec-38"></a>
### REC-38 · Info · The ClickHouse client does not escape the backslash in SQL string literals

- Severity: Info. Status: Verified. Category: injection.
- Components: crates/market_data/src/clickhouse.rs (sql_string, logs_by_address); crates/market_data/src/onchain/source.rs (filter_addresses_and_topics)
- Locations: `crates/market_data/src/clickhouse.rs:282`, `crates/market_data/src/clickhouse.rs:89`, `crates/market_data/src/clickhouse.rs:65`, `crates/market_data/src/onchain/source.rs:306`

`sql_string()` doubles each single quote and does not escape the backslash, and `logs_by_address()` puts the result directly into the query text. ClickHouse reads a backslash before a quote as an escaped quote, so a value with a backslash and a quote can end the literal early. No attack exists at this commit, because each caller passes a validated 20-byte hex address and constant topics.

**Impact.** No impact with the current callers. With a caller that does not validate the value, the value can change the backfill query: it can return wrong log rows or read other tables that the ClickHouse account can read.

**Evidence.**

- `crates/market_data/src/clickhouse.rs:282`: `format!("'{}'", value.replace('\'', "''"))` The helper doubles the single quote only. It does not escape the backslash.
- `crates/market_data/src/clickhouse.rs:89`: `address = sql_string(address_hex),` The result goes directly into the SQL text of the log query.

**Recommendation.** In `ClickHouseClient::logs_by_address` (crates/market_data/src/clickhouse.rs), pass the address and the topics as ClickHouse query parameters, or make `sql_string()` escape the backslash also. In `filter_addresses_and_topics()` (crates/market_data/src/onchain/source.rs), refuse a value that is not a `0x` hex string. Send `readonly=1` with each query.

**Verification.** One verifier examined the weakness and confirmed each quote, and confirmed that each production caller passes only validated hex and constants. A second reviewer reported the same weakness without a verdict. No corrections.

<a id="rec-39"></a>
### REC-39 · Info · UNIV4 selects the pool of a log by the pool ID topic only and does not compare the log address with the pool manager

- Severity: Info. Status: Verified. Category: input-validation.
- Components: crates/market_data/src/univ4/protocol.rs (Univ4::pool_of)
- Locations: `crates/market_data/src/univ4/protocol.rs:177`, `crates/market_data/src/univ4/protocol.rs:174`, `crates/market_data/src/univ4/protocol.rs:168`, `crates/market_data/src/univ3/protocol.rs:132`

`Univ4::pool_of` matches a log to a recorded pool by topic 1 only and does not read `log.address`. The venue thus relies fully on each log source to apply the address filter that names the pool manager. No path is open at this commit, because the proposed channel and the ClickHouse source filter by address in the recorder, and the RPC source sends the filter to the RPC node.

**Impact.** No direct effect now. If a log source omits the address filter, any contract can set the price, the tick, and the liquidity of the published book of a UNIV4 pool. A hostile RPC node can forge the log address also, so the check does not stop that attacker.

**Evidence.**

- `crates/market_data/src/univ4/protocol.rs:177`: `.position(|pool| pool.pool_id.eq_ignore_ascii_case(topic))` The pool is selected by the pool ID topic only. The function does not read `log.address`.
- `crates/market_data/src/univ4/protocol.rs:168`: `.map(|(manager, pools)| json!({"address": manager, "topics": [topics, pools]}))` The log filter names the pool manager, so the only address check is in the log source.

**Recommendation.** In `Univ4::pool_of` (crates/market_data/src/univ4/protocol.rs), also require that `log.address` is equal, without regard to case, to the pool manager of the matched pool, as `Univ3::pool_of` does for the pool address.

**Verification.** One verifier examined the weakness and confirmed the code facts and the stated controls. The verifier made no corrections and noted that the check helps only against a log source that does not apply the filter, not against a hostile RPC node.

<a id="rec-40"></a>
### REC-40 · Info · Venue book fields are accepted without a presence check or a range check

- Severity: Info. Status: Verified. Category: input-validation.
- Components: crates/market_data/src/bybit/merged_book.rs (MergedBook::apply); crates/market_data/src/recorder_common.rs (parse_decimal_f64); crates/market_data/src/level_events.rs (levels_from_string_pairs); crates/market_data/src/binance/local_book.rs (LocalBook)
- Locations: `crates/market_data/src/bybit/merged_book.rs:201`, `crates/market_data/src/bybit/merged_book.rs:219`, `crates/market_data/src/bybit/mod.rs:660`, `crates/market_data/src/recorder_common.rs:258`, `crates/market_data/src/level_events.rs:350`, `crates/market_data/src/binance/local_book.rs:10`

The Bybit recorder does the update ID continuity check only when the stored `u` and the new `u` are present, so a delta without `u` applies and the next delta also gets no check. Separately, `parse_decimal_f64` accepts zero and negative values, and the Binance and Bybit books sort prices by bit pattern, so a negative bid price sorts as the best bid and also reaches consumers as a level change. Only the venue can send these messages, and a venue can already send any wrong book.

**Impact.** One delta without `u` removes the Bybit gap check for two deltas; the check stays off only while the venue continues to omit `u`. One level with a negative price puts a wrong best bid in the published level updates and in the minute book image.

**Evidence.**

- `crates/market_data/src/bybit/merged_book.rs:201`: `} else if let (Some(previous), Some(update_id)) = (book.update_id, message.update_id)` The continuity check runs only when the two values are present. Line 219 then stores the new value, which can be `None`.
- `crates/market_data/src/recorder_common.rs:258`: `if parsed.is_finite() {` The shared decimal parser refuses only values that are not finite. It accepts zero and negative prices.

**Recommendation.** In `MergedBook::apply` (crates/market_data/src/bybit/merged_book.rs), treat a delta without `u` as a lost delta, or make `update_id` mandatory in `WsOrderbookData` (crates/market_data/src/bybit/mod.rs:660). In `levels_from_string_pairs` (crates/market_data/src/level_events.rs) and in the OKX level parser (crates/market_data/src/okx.rs), refuse a price that is not above zero and a size that is below zero.

**Verification.** One verifier examined the weakness and confirmed each code fact. The verifier corrected the Bybit effect (the check is off for two deltas, not until the next venue snapshot), added that a negative price also reaches consumers as a level change, and did not confirm the crossed-book mitigation.
