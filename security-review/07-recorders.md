# Recorders and market data parsers

This file has the findings with the prefix `REC` of the security review of commit `471d225f`. [README.md](README.md) has the summary, the method, and the meaning of each field.

| ID | Severity | Status | Finding |
| --- | --- | --- | --- |
| [REC-01](#rec-01) | High | Verified; Risk accepted | On-chain recorders accept finality, headers, and logs from one RPC endpoint and publish them as valid, and KURU2 maker fills come from this data |
| [REC-02](#rec-02) | Medium | Verified | A backfill from the ClickHouse mirror records mirror rows as chain data with no cross-check |
| [REC-03](#rec-03) | Medium | Verified | Binance and Bybit minute book images stamp a frozen book with the current time and release the stale-feed hold |
| [REC-04](#rec-04) | Medium | Verified | The Databento live session has no encryption and no integrity protection, and the Databento recorder does not authenticate the gateway |
| [REC-05](#rec-05) | Medium | Verified | The feed age check for off-chain venues uses only the recorder receive time, so a delayed venue stream stays valid |
| [REC-06](#rec-06) | Medium | Verified | A dust swap makes the UNIV3 and UNIV4 recorder publish a trade at a price that the attacker selects |
| [REC-07](#rec-07) | Medium | Verified | A market data fetch on a recording host puts bucket files into the tree that the on-chain recorder trusts at its next start, with no chain check |
| [REC-08](#rec-08) | Medium | Verified | Dust liquidity positions make the UNIV3 and UNIV4 recorder read and store every initialized tick, on the recording task |
| [REC-09](#rec-09) | Medium | Verified | The Bybit recorder publishes block trades and RPI trades as order-book trades, and the Engine clears each level that the trade price crosses |
| [REC-10](#rec-10) | Medium | Verified | The Crystal normalizer drops a fill that comes before its placement entry and then publishes the order at its full initial size |
| [REC-11](#rec-11) | Medium | Verified | The Crystal verification walk runs on the recording task with no time limit, and the number of resting orders sets its duration |
| [REC-12](#rec-12) | Medium | Verified | The on-chain recorder core keeps each row of the open window in memory, and an on-chain participant sets the row count |
| [REC-13](#rec-13) | Low | Verified | A caller-chosen Perpl expiryBlock at or above 2^63 makes a segment unreadable for replay |
| [REC-14](#rec-14) | Low | Verified | A first live run of the Perpl or Crystal recorder starts from an empty book, and consumers accept the incomplete book as valid |
| [REC-15](#rec-15) | Low | Verified | A look-alike contract or token gets the canonical instrument ID, because names come from token symbols and KURU markets have no registry check |
| [REC-16](#rec-16) | Low | Verified | A native ID from the recorded instruments file becomes a market directory name without a path check |
| [REC-17](#rec-17) | Low | Verified | A short Databento record or metadata block causes a panic in the recorder, and the locked decoder accepts a record length that is not a multiple of 8 |
| [REC-18](#rec-18) | Low | Verified | A silent monadNewHeads websocket stops on-chain recording with no error and no restart |
| [REC-19](#rec-19) | Low | Verified | Coinbase and Lighter recorders do not check venue sequence numbers, and the Kraken recorder waits without a time limit for a new book snapshot |
| [REC-20](#rec-20) | Low | Verified | KURU2 recorder publishes the fill of an order that is not in its book without the order ID, and the strategy process then does not record the fill |
| [REC-21](#rec-21) | Low | Verified | RPC and ClickHouse answers have no size limit, so a malicious endpoint can use all recorder memory |
| [REC-22](#rec-22) | Low | Verified | Recorders and data tools load .env from the working directory or a parent directory, and accept generic and clear-text endpoint settings |
| [REC-23](#rec-23) | Low | Verified | The OKX recorder does not check prevSeqId or checksum, and no later book image corrects the book |
| [REC-24](#rec-24) | Low | Verified | The Perpl recorder does not compare its live book with the chain |
| [REC-25](#rec-25) | Low | Verified | The locked dbn metadata decoder lets the Databento gateway peer multiply recorder memory, and the recorder puts no time limit on `client.start()` |
| [REC-26](#rec-26) | Low | Verified | The rotating writer takes the segment window from the row timestamp with no check against the local clock, and Databento rows carry the vendor timestamp |
| [REC-27](#rec-27) | Low | Verified | The websocket helper has no handshake or idle time limit and no TCP keepalive, and some recorders have no silence limit |
| [REC-28](#rec-28) | Low | Verified | Venue text goes into error logs without a size limit and without an escape |
| [REC-29](#rec-29) | Low | Verified | Venue websocket messages, REST replies, and writer queues have no byte limit, and recorder units have no memory limit |
| [REC-30](#rec-30) | Low | Verified | A late row for a closed window makes the rotating writer open a second file for that window; the rename fails and the recorder exits |
| [REC-31](#rec-31) | Low | Verified | After a restart the Binance recorder publishes trades before it has a book and sends no book-lost marker |
| [REC-32](#rec-32) | Low | Verified | Diagnostic keys from caller-chosen values grow with no limit and go to the log, the spool, and Postgres |
| [REC-33](#rec-33) | Low | Verified | KURU2 recorder overstates the size of orders that use minSizeAfterBlock, and a failed getL2Book comparison only writes a log line |
| [REC-34](#rec-34) | Low | Verified | On-chain recorders read the token symbol at each start with no length limit and no check against the earlier name |
| [REC-35](#rec-35) | Low | Verified | One log that a venue decoder refuses stops the on-chain recorder for all markets of the venue, and each restart reads the same log again |
| [REC-36](#rec-36) | Low | Verified | Order-keyed recorders scan all resting orders for each record and write all orders and bands in each snapshot, with no limit |
| [REC-37](#rec-37) | Low | Verified | Perpl checkpoint and archive files have no integrity check, and temporary files have fixed names |
| [REC-38](#rec-38) | Low | Verified | The Binance snapshot fetcher has no request budget and does not obey Retry-After |
| [REC-39](#rec-39) | Low | Verified | The Lighter recorder can publish a level update as a full book snapshot |
| [REC-40](#rec-40) | Low | Verified | The OKX recorder drops the subscribe venue snapshot when its venue time is older than the start lookback |
| [REC-41](#rec-41) | Low | Verified | The Perpl recorder does not bind its two forced-removal rules to the account and the order of the context log |
| [REC-42](#rec-42) | Low | Verified | The on-chain recorder core does not split an eth_getLogs range that the provider refuses, so each restart fails at the same range |
| [REC-43](#rec-43) | Low | Verified | UNIV3 and UNIV4 recorder panics when a recorded pool is at the minimum tick, and the panic repeats at each restart |
| [REC-44](#rec-44) | Info | Verified | The ClickHouse client does not escape the backslash in SQL string literals |
| [REC-45](#rec-45) | Info | Verified | UNIV4 selects the pool of a log by the pool ID topic only and does not compare the log address with the pool manager |
| [REC-46](#rec-46) | Info | Verified | Venue book fields are accepted without a presence check or a range check |
| [REC-47](#rec-47) | Info | Verified | The KURU1 recorder removes a full maker level after a trade, because the trade price and the order price use different floating-point conversions |

<a id="rec-01"></a>
### REC-01 · High · On-chain recorders accept finality, headers, and logs from one RPC endpoint and publish them as valid, and KURU2 maker fills come from this data

- Severity: High. Status: Verified. Category: trust-in-external-data.
- Decision: Risk accepted. The owners accept this risk. Each Strategy process and each recorder uses an RPC endpoint that the operator runs or trusts, and the system does not defend against a malicious or compromised endpoint. The weakness stays in the code.
- Components: Shared on-chain recorder core (crates/market_data/src/onchain); KURU2, Crystal, Perpl, UNIV3, and UNIV4 recorders; KURU2 maker fill path of the strategy process (crates/runtime/src/lib.rs, crates/execution/src/transitions.rs)
- Locations: `crates/market_data/src/onchain/source.rs:143`, `crates/market_data/src/onchain/engine.rs:643`, `crates/market_data/src/kuru2/book.rs:327`, `crates/runtime/src/lib.rs:156`, `crates/execution/src/transitions.rs:163`, `crates/market_data/src/kuru2/archive.rs:115`, `crates/market_data/src/kuru2/venue.rs:269`, `crates/market_data/src/clmm/venue.rs:378`

Each on-chain recorder reads logs, block headers, finality, and contract state from one RPC endpoint and compares them with no second source. The recorder publishes the result on the live stream and writes it to segments. A strategy on KURU2 takes its maker fills from this live stream and matches them by instrument and venue order ID only, so the RPC endpoint can forge or remove fills and can change the position and the PnL of the strategy. The default endpoint is a public shared endpoint.

**Attacker.** A malicious or compromised RPC provider or RPC node. An attacker on the network path has the same ability only when the operator sets an http or ws URL.

**Preconditions.** The attacker controls the replies of the endpoint in `RPC_URL` (or `KURU2_RPC_HTTP_URL`) of the recorder. With no variable set, the recorder uses the public endpoint. A strategy trades KURU2 and reads its maker fills from the KURU2 live stream, which the documentation gives as the design and which config validation makes mandatory.

**Attack path.**

1. `RpcLogSource::logs` sends `eth_getLogs` and keeps each returned log. It only drops removed logs and sorts the list (crates/market_data/src/onchain/source.rs:143, :154-155).
2. The endpoint adds a `TradesPacked` log to the reply. The log has the address of a recorded market. The record has the order ID of a resting order of the strategy, the side of that order, and a fill size not more than the remaining quantity. All these values are public chain data.
3. `Engine::apply` takes the block hash and the timestamp from the first log of the block and does not compare the block number with the requested range (crates/market_data/src/onchain/engine.rs:638-646, :785-793).
4. `Kuru2Venue::apply_block` compares only the log address with the recorded markets and applies each record (crates/market_data/src/kuru2/venue.rs:205-215, :226).
5. `apply_trade` makes a fill update when the record is not passive and the book of the recorder holds the order ID (crates/market_data/src/kuru2/book.rs:280-296). The order ID and the maker account ID come from the record (crates/market_data/src/kuru2/book.rs:327-328). The endpoint also supplies the record that rests an order, so this condition does not stop the attacker.
6. The engine publishes the update on the live stream (crates/market_data/src/onchain/engine.rs:657-675).
7. The strategy process matches the update to its order by instrument and venue order ID only (crates/runtime/src/lib.rs:154-158). `apply_fill` checks the side and that the quantity is not more than the remaining quantity, and does not compare the price with the order price (crates/execution/src/transitions.rs:129, :157-168).
8. The strategy engine changes the position and the PnL (crates/strategy/src/engine.rs:766). The strategy then quotes from a false position.

**Impact.** The endpoint forges or removes maker fills. The position limits, the skew, and the drawdown rules of the strategy then use a false position and a false PnL, and a market participant can trade against the quotes that result. The attacker cannot sign and cannot withdraw: the loss is a trading loss that the account balance and the order caps bound, but the attacker can repeat it until a restart reads the account. The endpoint also controls the book and the trades of KURU2, Crystal, Perpl, UNIV3, and UNIV4 on the live stream and in the immutable segments, and a KURU2 restart seeds its book from that archive. A forged fill with the wrong side or too much quantity stops the strategy process. The proposed channel reads receipts from the same endpoint and its bloom check uses bloom values that the endpoint supplies, so it adds no protection.

**Evidence.**

- `crates/market_data/src/onchain/source.rs:143`: `let request = || self.rpc.rpc::<Vec<RpcLog>>("eth_getLogs", json!([&filter]));` The recorder accepts the reply. Lines 154-155 only drop removed logs and sort.
- `crates/market_data/src/onchain/engine.rs:643`: `let block = match block_ref_from_logs(number, &logs) {` The block hash and the timestamp come from the log itself. The fallback is a header from the same endpoint.
- `crates/market_data/src/kuru2/book.rs:327`: `order_id: record.order_id,` The fill update copies the order ID from the record. Line 328 copies the maker account ID.
- `crates/runtime/src/lib.rs:157`: `&& order.venue_order_id.as_ref() == Some(venue_order_id)` The strategy process matches a maker fill by instrument and venue order ID only.
- `crates/market_data/src/kuru2/archive.rs:115`: `.unwrap_or_else(|_| "https://rpc.monad.xyz".to_owned()),` The default endpoint is public and shared. crates/market_data/src/onchain/resolve.rs:134, crates/market_data/src/perpl/config.rs:28, and crates/market_data/src/crystal/archive.rs:25 have the same default.
- `docs/venues/order-entry/kuru2.md:82`: `` - **Maker fills** come from the `KURU2` live stream, with the maker fee. That `` The documentation gives this as the design. crates/config/src/validation.rs:1593-1603 makes the KURU2 instrument mandatory in `feeds`.

**Existing mitigations.** The default URLs use https and wss. Each venue matches the log address or the pool to its recorded instruments. The UNIV3 and UNIV4 recorders check the chain ID, but the same endpoint answers (crates/market_data/src/clmm/run.rs:27). The KURU2 `getL2Book` check compares 10 levels through the same endpoint and only writes a log line (crates/market_data/src/kuru2/venue.rs:260-282). The Crystal, UNIV3, and UNIV4 checks replace the local state with the state from the same endpoint. The strategy process reads the account position only at startup (crates/runtime/src/venue_position.rs:3). A removed fill has one partial detector: an order that stays in `PendingFill` for 60 seconds after a cancel reject starts a graceful shutdown (crates/runtime/src/bin/algo_mm_bot/live.rs:487-499). A forged fill has no detector. The strategy process already trusts its own `RPC_URL` for receipts; the added exposure is the public default and one recorder that supplies fills to each strategy on the host.

**Recommendation.** Make a control in the strategy process the primary control: at a regular interval, compare the position with the base balance of the account through an endpoint that the recorder does not use, and stop the strategy on a difference. The wallet telemetry thread already reads the balances each 30 seconds (crates/runtime/src/wallet_telemetry.rs:147). In the KURU2 maker fill path (`kuru2_fill_order` and `apply_fill`), compare the fill price with the order price and stop on a difference. In `RpcLogSource::logs` and `Engine::apply`, reject a batch when a log is outside the requested range, has a block number that does not parse (`group_by_block` puts it in block 0), or has a block hash that differs from the header. Add an optional second, independent endpoint, compare finalized block hashes and log sets after publication, and hold the Feed invalid on a difference. Make a KURU2 `getL2Book` difference and a CLMM state difference hold the Feed invalid or stop the recorder. Remove the public default for a recorder that supplies fills, or change docs/quickstart.md:122-125 and docs/operations/deployment.md:159-161 to tell operators to use an endpoint that they trust. Refuse an http or ws URL in `EvmRpcClient::new` unless an explicit setting permits it.

**Verification.** Three verifiers examined the weakness and all confirmed high for the RPC provider variant with the default configuration; they rate the network path variant medium, because it needs an http or ws URL. They corrected the attack path (the fill update needs a known order ID and a record that is not passive, and the fill must have the side of the order and a permitted quantity), the mitigations (the proposed channel is not limited to finalized blocks), and the impact (a trading loss, not a withdrawal). Two other reports of the same weakness have no verdict; the writer of this entry used from them only the statements that the code at crates/market_data/src/onchain/engine.rs:638-642 and :777 and the default endpoint lines support.

**Related entries.** [CHN-10](04-chain.md#chn-10), [REC-20](#rec-20)

<a id="rec-02"></a>
### REC-02 · Medium · A backfill from the ClickHouse mirror records mirror rows as chain data with no cross-check

- Severity: Medium. Status: Verified. Category: trust-in-external-data.
- Components: ClickHouseLogSource (crates/market_data/src/onchain/source.rs); ClickHouseClient (crates/market_data/src/clickhouse.rs); KURU2, Crystal, and Perpl recorders in a bounded backfill
- Locations: `crates/market_data/src/onchain/source.rs:349`, `crates/market_data/src/onchain/source.rs:363`, `crates/market_data/src/clickhouse.rs:252`, `crates/market_data/src/kuru2/venue.rs:261`, `crates/market_data/src/kuru2/archive.rs:136`, `crates/market_data/src/kuru2/venue.rs:193`, `crates/market_data/src/onchain/run.rs:165`, `crates/market_data/src/clickhouse.rs:19`

A bounded backfill with `CLICKHOUSE_URL` reads logs and block headers from a ClickHouse mirror and records them as chain data. No code compares a mirror block hash or a log set with the RPC, although the same struct holds an RPC source. The result goes into the archive, and a later follow run of the KURU2 recorder seeds its live book from the newest archived book snapshot.

**Attacker.** A malicious or compromised data vendor that operates the ClickHouse mirror. An attacker on the network path has the same ability only when `CLICKHOUSE_URL` uses http.

**Preconditions.** An operator sets `CLICKHOUSE_URL` and `END_BLOCK` and runs a bounded backfill of KURU2, Crystal, or Perpl. The operator then promotes the segments into the archive. The setting is off by default, but the KURU2 start message recommends this type of backfill for a new archive.

**Attack path.**

1. `run_from_env` selects `ClickHouseLogSource` when `CLICKHOUSE_URL` and `END_BLOCK` are set (crates/market_data/src/kuru2/archive.rs:135-143, crates/market_data/src/crystal/archive.rs:60-68, crates/market_data/src/perpl/mod.rs:250-257).
2. The mirror returns false or incomplete rows. `ClickHouseLogSource::logs` returns the rows as logs (crates/market_data/src/onchain/source.rs:347-349). Each row becomes an `RpcLog` with the block hash and the block timestamp of the row (crates/market_data/src/clickhouse.rs:243-257).
3. `ClickHouseLogSource::block` returns the mirror header first and asks the RPC only when the mirror has no row (crates/market_data/src/onchain/source.rs:362-370). For a block with logs, the engine takes the header from the first log (crates/market_data/src/onchain/engine.rs:643, :785-793).
4. The only RPC check in a bounded run is that `END_BLOCK` is not above the finalized head (crates/market_data/src/onchain/run.rs:163-167).
5. The KURU2 `verify` returns immediately for a block older than 10 minutes, so a backfill gets no comparison with the chain (crates/market_data/src/kuru2/venue.rs:30, :261-263).
6. The operator promotes the segments into the archive.
7. A later follow run of the KURU2 recorder seeds its book from the newest archived book snapshot (crates/market_data/src/kuru2/venue.rs:191-193) and publishes the false book on the live stream.

**Impact.** The archive holds false or incomplete updates, and signal sampling, strategy simulation, and model fits use them. For KURU2, the live recorder starts from a false book. The follow-mode check compares only 10 levels and only writes a log line, so false orders stay on the live stream, also near the best prices. For Crystal, a false block hash stops the backfill, but true hashes with false or missing logs pass; the walk repairs the book at each window boundary, and the false updates stay in the event rows.

**Evidence.**

- `crates/market_data/src/onchain/source.rs:349`: `.logs_by_address(address, &topics, from, to)` The mirror rows are the logs of the backfill. Lines 357-359 only drop removed logs and sort.
- `crates/market_data/src/onchain/source.rs:363`: `if let Some(block) = self.headers.borrow().get(&number) {` The mirror header has priority. The RPC answers only at line 370, when the mirror has no row.
- `crates/market_data/src/clickhouse.rs:252`: `block_hash: Some(self.block_hash),` The block hash of each log comes from the mirror row. No code compares it with the RPC.
- `crates/market_data/src/kuru2/venue.rs:261`: `if now_ns() - at.timestamp_ns > VERIFY_MAX_AGE_NS {` The KURU2 chain comparison does not run for a block older than 10 minutes (line 30).
- `crates/market_data/src/kuru2/archive.rs:81`: `markets' deployment. Start at or before block {deployment} (a ClickHouse-backed \` The start message recommends a backfill from the mirror for a new KURU2 archive.
- `crates/market_data/src/onchain/source.rs:247`: `/// Logs from a ClickHouse mirror of the chain, with block headers still from` The comment says that headers come from JSON-RPC. The code reads them from the mirror first. crates/market_data/src/onchain/run.rs:131-132 has the same statement.

**Existing mitigations.** `END_BLOCK` must be at or below the finalized head of the RPC. The ClickHouse source refuses a filter with no address (crates/market_data/src/onchain/source.rs:316-320). The Crystal `verify` pins each `eth_call` of the walk to the block hash with `requireCanonical` (crates/market_data/src/crystal/seed.rs:61) and replaces a wrong book. Perpl has a separate command that compares archived book snapshots with the contract (crates/market_data_recorder/src/bin/perpl_recorder.rs:13). The backfill instructions say to stage and verify before the promotion (docs/operations/data-backfill/README.md:13-14), but no tool compares a KURU2 result with the chain. The `.env.example` file holds only a placeholder for `CLICKHOUSE_URL`.

**Recommendation.** In `ClickHouseLogSource` (crates/market_data/src/onchain/source.rs), compare the mirror block hash with the header hash from the `blocks` RPC source at least one time for each batch, and stop the backfill on a difference. For a sample of blocks, compare the log count of the mirror with `eth_getLogs`. For KURU2, run the `getL2Book` comparison at the end of a backfill when the RPC keeps the state, and make a difference an error before the promotion. In `ClickHouseClient::new` (crates/market_data/src/clickhouse.rs:17), refuse a URL that is not https unless the host is loopback. Correct the comments at crates/market_data/src/onchain/source.rs:247-249 and crates/market_data/src/onchain/run.rs:131-132.

**Verification.** Two verifiers examined the weakness and both confirmed it with severity medium. They corrected the impact for KURU2 (the follow-mode check only writes a log line, so false orders near the best prices also stay), added the limit for Crystal (a false hash stops the backfill), added that the headers of blocks with logs come from the mirror rows, and rated the http part as low.

**Related entries.** [REC-07](#rec-07)

<a id="rec-03"></a>
### REC-03 · Medium · Binance and Bybit minute book images stamp a frozen book with the current time and release the stale-feed hold

- Severity: Medium. Status: Verified. Category: risk-control-bypass.
- Components: Binance recorder with the diff stream (crates/market_data/src/binance/diff_book.rs); Bybit recorder (crates/market_data/src/bybit/mod.rs); Shared websocket helper (crates/market_data/src/recorder_websocket.rs); Strategy feed age and feed silence checks (crates/runtime/src/bin/algo_mm_bot.rs, feed_silence.rs)
- Locations: `crates/market_data/src/binance/diff_book.rs:309`, `crates/market_data/src/binance/diff_book.rs:334`, `crates/market_data/src/bybit/mod.rs:342`, `crates/market_data/src/binance/mod.rs:271`, `crates/market_data/src/recorder_websocket.rs:175`, `crates/runtime/src/bin/algo_mm_bot.rs:1609`, `crates/runtime/src/bin/algo_mm_bot/feed_silence.rs:81`, `crates/market_data/src/live_consume.rs:653`

The Binance recorder with the diff stream (the default) and the Bybit recorder publish a full book image each UTC minute from a timer that is independent of the venue connection, and they stamp the image with the current time. The recorder loops have no silence limit, so a venue connection that goes silent without a FIN or RST leaves the recorder alive with a frozen book. Each minute book image then resets the silence timer of the strategy and clears the stale flag, so the strategy quotes for approximately 30 s in each minute against a book that does not change. The recorder also archives the frozen images as valid rows.

**Attacker.** An attacker on the network path between the prod host and the venue who drops packets and sends no TCP reset. A venue that stops a venue stream but keeps the connection open causes the same condition. A plain network fault also causes it.

**Preconditions.** The Binance recorder uses the diff stream (the default, crates/market_data/src/binance/mod.rs:629), or the host runs the Bybit recorder. The book of the instrument is in sync when the connection goes silent. A strategy reads the instrument with the default feed limits (30 s silence, 2 s fresh).

**Attack path.**

1. The attacker drops all packets of the venue connection of the recorder, and no FIN or RST arrives.
2. The recorder loop waits in `ws.next()` (crates/market_data/src/binance/mod.rs:271) with no silence limit. `connect_websocket` sets `set_nodelay(true)` only and no TCP keepalive (crates/market_data/src/recorder_websocket.rs:175). The Binance recorder writes to the socket only to answer a venue ping, so TCP reports no error.
3. The image timer continues: `book_tick` calls `tick_diff_books(now_timestamp_ns()?, Instant::now())` (crates/market_data/src/binance/mod.rs:251), and the Bybit `image_tick` calls `write_due_images(now_timestamp_ns()?)` (crates/market_data/src/bybit/mod.rs:170).
4. At each UTC minute the recorder publishes the stored book with the current time as the event time and the receive time (crates/market_data/src/binance/diff_book.rs:307-317 and 334, crates/market_data/src/bybit/mod.rs:342-343). `append_event` publishes the image on the live stream before it archives the image.
5. The strategy uses `received_ts_ns` as the packet time (crates/market_data/src/live_consume.rs:653). `FeedSilence::heard` sets `last_heard_ns` to the current time and `silent` to false (crates/runtime/src/bin/algo_mm_bot/feed_silence.rs:80-82).
6. `update_feed_age` calculates an age near zero, which is below `FRESH_FEED_AGE_NS` (2 s), and clears the stale flag (crates/runtime/src/bin/algo_mm_bot.rs:1607-1612). `is_unexpected_snapshot` drops a snapshot only for an order-by-order feed, so it does not block a Binance or Bybit image.
7. The strategy quotes against the frozen book until 30 s pass without an envelope. Then `hold_silent` marks the feed stale and the strategy cancels its orders. The next minute book image releases the hold again.
8. The pattern is approximately 30 s of quotes and 30 s of hold in each minute. The first interval of quotes can be up to approximately 60 s, because an image that arrives before the 30 s limit resets the silence timer. On Binance the condition has no end. On Bybit the 20 s ping (crates/market_data/src/bybit/mod.rs:188) lets TCP fail after the kernel retransmission limit.

**Impact.** The stale-feed hold stops for approximately 30 s in each minute while the reference book does not change. The strategy prices orders from old venue prices, and other market participants can trade against these orders when the market moves. The position limits of the strategy are the loss limit. The recorder process stays alive, so `Restart=always` does not restart it. The recorder archives the frozen images as valid rows, so replay and research read a book that the venue did not send at those times. The segment continues to grow, so the alert "no segment has grown recently" (docs/operations/recorder-setup/README.md:294) does not operate.

**Evidence.**

- `crates/market_data/src/binance/diff_book.rs:309`: `market.append_event(snapshot_event(` Lines 299-317 publish `diff_book.book.image()` with `now_ns` when the minute is due. The only conditions are `next_image_ns` and `sync.last_update_id()`. No condition asks if a venue message arrived after the previous image.
- `crates/market_data/src/binance/diff_book.rs:334`: `timestamp_ns: timestamp_ns.unwrap_or(received_timestamp_ns),` The call passes `None` for `timestamp_ns` and `now_ns` for the receive time, so the two times of the image are the current time.
- `crates/market_data/src/bybit/mod.rs:342`: `timestamp_ns: now_ns,` The Bybit minute book image also gets the current time. Line 343 sets `received_timestamp_ns: now_ns`.
- `crates/market_data/src/binance/mod.rs:271`: `message = ws.next() => {` The `select!` at lines 246-293 has arms for rotation, the book tick, depth snapshots, config refresh, shutdown, and stop time. It has no silence arm.
- `crates/runtime/src/bin/algo_mm_bot/feed_silence.rs:81`: `feed.last_heard_ns = now_ns;` Each envelope, a minute book image included, resets the silence timer. Line 82 sets `feed.silent = false`.
- `crates/runtime/src/bin/algo_mm_bot.rs:1609`: `true => age_ns >= FRESH_FEED_AGE_NS,` A stale feed becomes fresh when a packet arrives with an age below 2 s. The age of an off-chain packet comes from `packet.timestamp()` (line 1607), which is the receive time that the recorder set.

**Existing mitigations.** The strategy marks an off-chain feed stale after 30 s without an envelope (crates/runtime/src/bin/algo_mm_bot/feed_silence.rs:24), which gives the 30 s hold in each minute. The recorder exits when the venue sends a Close frame or the stream ends (crates/market_data/src/binance/mod.rs:272-274 and 286-289). The Bybit recorder sends a ping each 20 s but does not check for the reply, so only the TCP retransmission limit ends the connection. The Kraken recorder also writes minute book images but exits after 15 s of silence. The OKX, Coinbase, Hyperliquid, and Lighter recorders publish no minute book image, so their feeds stay stale. The position limits of the strategy limit the loss.

**Recommendation.** In `tick_diff_books` (crates/market_data/src/binance/diff_book.rs) and `write_due_images` (crates/market_data/src/bybit/mod.rs), stamp each minute book image with the receive time of the last venue message that the book holds, or do not publish an image when no venue message arrived after the previous image. Add a silence limit to the Binance and Bybit `run_loop`, as `SILENCE_LIMIT` in crates/market_data/src/kraken/mod.rs does, and exit with an error so that the service manager restarts the recorder. Send a websocket ping from the Binance recorder and require a pong, and require the reply to the Bybit ping. Set TCP keepalive or `TCP_USER_TIMEOUT` in `connect_websocket` (crates/market_data/src/recorder_websocket.rs). Correct the statement in docs/architecture/feed-validity.md:165 that an envelope shows a live venue stream.

**Verification.** Two verifiers traced the path from the recorder loops through the image writers to the strategy feed checks, and the two confirmed all quoted lines and the severity medium. They added that the first interval of quotes is longer than 30 s; the code supports up to approximately 60 s (image schedule in crates/market_data/src/recorder_common.rs:250 and the 30 s limit), not the 90 s that one verifier wrote.

**Related entries.** [REC-27](#rec-27)

<a id="rec-04"></a>
### REC-04 · Medium · The Databento live session has no encryption and no integrity protection, and the Databento recorder does not authenticate the gateway

- Severity: Medium. Status: Verified. Category: network-transport.
- Components: Databento recorder (crates/market_data/src/databento.rs); `databento` crate 0.61 live client; Strategy processes that read a `DB.*` instrument from the live stream
- Locations: `crates/market_data/src/databento.rs:150`, `Cargo.toml:53`, `Cargo.lock:678`, `crates/market_data/src/databento.rs:230`, `crates/market_data/src/databento.rs:526`, `crates/market_data/src/databento.rs:593`, `crates/market_data/src/databento/config.rs:144`, `crates/market_data/src/instrument_metadata.rs:46`

The Databento recorder builds the vendor live client with an API key and a dataset only. The vendor live protocol is plain TCP, and the client does not authenticate the gateway. An attacker on the network path can thus forge each record, and the recorder publishes the forged book, trades, and timestamps on the live stream and writes them to the archive. The feed validity checks do not detect a forged price that does not cross the book.

**Attacker.** An attacker on the network path between the recorder host and the Databento live gateway. An attacker who controls the DNS answer for the gateway name gets the same position for each new session.

**Preconditions.** A host runs `databento_recorder`. The attacker can intercept or redirect the TCP connection to the gateway. For fund loss, a live strategy must also have a `DB.*` instrument in a valuation. The repository contains no strategy config of this type, and the glossary says that Databento is not a venue that the owners trade on.

**Attack path.**

1. `App::run_loop` builds the client with `LiveClient::builder().key_from_env().dataset(...).build()` and sets no gateway address and no transport option (crates/market_data/src/databento.rs:150-156).
2. The workspace enables only the `live` feature of the `databento` crate (Cargo.toml:53). The lock file lists no TLS library in the dependencies of that crate (Cargo.lock:678-687). The verifiers read the published crate source: the client opens a plain TCP connection to the dataset gateway on port 13000.
3. The attacker answers as the gateway, or relays the challenge of the real gateway. The client sends its challenge response in clear text and accepts the reply. No step proves the identity of the gateway.
4. The attacker sends one symbol mapping for each raw symbol. `SymbolCheck::on_record` accepts each mapping (crates/market_data/src/databento/config.rs:139-144). Without the mappings, `ensure_mapped` stops the recorder after 60 seconds (crates/market_data/src/databento.rs:214-215).
5. The attacker sends forged `Mbp1Msg`, `Cmbp1Msg`, or `TradeMsg` records. The run loop gives each record to a handler (crates/market_data/src/databento.rs:230-235). The only level filter is a finite price and a positive size (crates/market_data/src/databento.rs:914).
6. `MarketRuntime::append_event` publishes a `BookSnapshot` envelope with the timestamps of the record and then gives the row to the writer (crates/market_data/src/databento.rs:495-507, :526, :558-573).
7. A strategy process with a `DB.*` feed applies the envelope as a valid book. The forged `ts_recv` value is the receive timestamp of the envelope, so the stale check passes.

**Impact.** The attacker controls the best bid, the best ask, the trades, the timestamps, and the segment times of each Databento instrument on the live stream and in the archive. If a live strategy has a `DB.*` instrument in a valuation, the strategy sends orders at prices that the attacker selects. The position limits bound the trading loss of one cycle, but the attacker can repeat the cycle. Without such a strategy, the impact is forged archive rows, a view of the subscribed raw symbols, and use of one authenticated session on the vendor account. The API key does not leak: the last five characters and one challenge response are visible.

**Evidence.**

- `crates/market_data/src/databento.rs:150`: `let mut client = LiveClient::builder()` The recorder builds the vendor client. Lines 151-154 set only the key and the dataset.
- `Cargo.toml:53`: `databento = { version = "0.61", default-features = false, features = ["live"] }` Only the `live` feature is enabled. Cargo.lock:678-687 lists no TLS library for this crate.
- `crates/market_data/src/databento.rs:231`: `self.handle_mbp1(&symbol_map, mbp1)?;` Each record from the session goes to a handler with no source check.
- `crates/market_data/src/databento.rs:526`: `vec![LiveMarketDataUpdate::BookSnapshot { bids, asks }]` The levels of the record become the book snapshot on the live stream.
- `crates/market_data/src/databento.rs:914`: `(price.is_finite() && size > 0.0).then(|| LiveBookLevel::new(price, size))` This is the only filter on a level. There is no price plausibility check.
- `crates/market_data/src/databento.rs:593`: `ts_recv_ns: ns_u64_to_i64(msg.ts_recv, "ts_recv")?,` The receive timestamp comes from the record. The envelope uses it at line 564 and the segment time uses it at line 499.

**Existing mitigations.** The login is a challenge and response, so the full API key does not go on the wire. The recorder stops when a raw symbol has no mapping after 60 seconds. The feed validity checks (stale, crossed, gapped) apply to `DB.*` feeds, but a wrong book that does not cross stays valid (docs/architecture/feed-validity.md:17-18), and the attacker sets the timestamps. The historical API uses HTTPS, so a backfill can repair the archive. docs/venues/market-data/databento.md does not tell the operator about the transport limit.

**Recommendation.** No Cargo feature and no client option adds TLS to the live session, so protect the path at the network layer. Add an environment variable for the gateway address to `App::run_loop` in crates/market_data/src/databento.rs and pass it to the address option of the client builder. The operator can then send the session through a private connection or a tunnel that ends on a path that the operator trusts up to the gateway. Write in docs/venues/market-data/databento.md that the live session is clear text and that the gateway is not authenticated. In the `DatabentoEvent` constructors, compare `ts_recv` with the recorder clock and refuse a record with a large difference. Before a strategy uses a `DB.*` feed in a valuation, add a plausibility bound: a maximum price change for each update, or a comparison with a second source.

**Verification.** Four verifiers examined this weakness and all confirmed the plain transport and the path from a forged record to the live stream. Three rate it medium and one rates it high because forged timestamps also defeat the stale check; this entry uses medium, because the attack needs a position on the internet path and a strategy config that the repository does not contain. The verifiers corrected the impact (the API key does not leak, and a relay gives one session, not control of the account). The writer of this entry did not read the crate source; the verifiers report that the crate archive agrees with the checksum at Cargo.lock:677.

**Related entries.** [REC-17](#rec-17), [REC-25](#rec-25)

<a id="rec-05"></a>
### REC-05 · Medium · The feed age check for off-chain venues uses only the recorder receive time, so a delayed venue stream stays valid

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

<a id="rec-06"></a>
### REC-06 · Medium · A dust swap makes the UNIV3 and UNIV4 recorder publish a trade at a price that the attacker selects

- Severity: Medium. Status: Verified. Category: trust-in-external-data.
- Components: CLMM pool book: PoolBook::trade (crates/market_data/src/clmm/book.rs); CLMM pool venue: PoolVenue::apply_block (crates/market_data/src/clmm/venue.rs); Trade price signals (crates/signals/src/signals/trade_attr_impulse.rs, crates/signals/src/signals/volume_clocked_ema.rs, src/algo_trading/fit_signals/trade_price.py)
- Locations: `crates/market_data/src/clmm/book.rs:175`, `crates/market_data/src/clmm/book.rs:169`, `crates/market_data/src/clmm/book.rs:107`, `crates/market_data/src/clmm/venue.rs:322`, `crates/signals/src/signals/trade_attr_impulse.rs:65`, `crates/signals/src/signals/volume_clocked_ema.rs:124`, `src/algo_trading/fit_signals/trade_price.py:56`, `docs/venues/market-data/univ4.md:197`

PoolBook::trade calculates the trade price as the quote amount divided by the base amount of the swap, and it rejects only a swap with a zero amount. For a swap of a few raw units, integer rounding in the pool sets the ratio, thus the printed price can be many orders of magnitude from the pool price. The recorder archives this trade and publishes it on the live stream. A signal that reads the trade price of a UNIV3 or UNIV4 instrument gets a value that the attacker selects.

**Attacker.** A market participant. Any account can swap on a recorded pool.

**Preconditions.** The attacker pays gas and a few raw units of a token. A consumer reads the trade price of a UNIV3 or UNIV4 instrument with no size weight, for example TradeAttrImpulse with the attr price, or the min_price and max_price attrs of TradePacketAccumulatorImpulse. No strategy config in the repository reads a UNIV trade price, thus the operator must configure this consumer. No UNIV instrument can be traded or simulated, thus the effect goes only through signals.

**Attack path.**

1. The attacker swaps for an exact output of a very small base amount on a recorded pool, for example 1 raw unit of currency0.
2. The pool rounds the input up, and probably also rounds the fee up, thus the Swap event has a quote amount of 1 or 2 raw units. The pool contract is not in the repository, thus the exact amount is not confirmed.
3. PoolVenue::apply_block decodes the Swap log, archives the row, and applies the change to the pool book (crates/market_data/src/clmm/venue.rs:320, crates/market_data/src/clmm/venue.rs:322). UNIV3 and UNIV4 use the same PoolBook code.
4. PoolBook::apply calls PoolBook::trade (crates/market_data/src/clmm/book.rs:107). The only guard is a zero amount (crates/market_data/src/clmm/book.rs:169).
5. PoolBook::trade divides each raw amount by its decimal scale and publishes quote / base (crates/market_data/src/clmm/book.rs:175). With 18 base decimals and 6 quote decimals, one raw unit on each side gives a price of 10^12.
6. The recorder adds the trade to the live updates (crates/market_data/src/clmm/venue.rs:334), and the archive holds the Swap row that gives the same trade in replay.
7. With a larger dust output, the attacker selects a price between the pool price and that maximum. A dust sale that returns 1 raw quote unit gives a price down to about half of the pool price.
8. TradeAttrImpulse with the attr price emits the trade price with no check (crates/signals/src/signals/trade_attr_impulse.rs:65).

**Impact.** A signal that reads the trade price of these instruments gets a value that the attacker selects, and a strategy that uses such a signal can quote at a wrong price. A size weight is not a full mitigation: after a start or an invalidation, VolumeClockedEMA emits its first input in full (crates/signals/src/signals/volume_clocked_ema.rs:124) and the value then decays only with traded volume. The fit signal family builds that signal from the trade price (src/algo_trading/fit_signals/trade_price.py:56). Replay, signal sampling, and market statistics read the same false trade from the archive. The Feed book and the pool price (near_price) stay correct, because a trade changes the book only on order-by-order venues (crates/engine/src/market_data_engine.rs:873).

**Evidence.**

- `crates/market_data/src/clmm/book.rs:169`: `if amount0 == 0 || amount1 == 0 {` The only guard. No minimum amount and no comparison with the pool price exist.
- `crates/market_data/src/clmm/book.rs:175`: `Some(TradeUpdate::new(timestamp_ns, side, quote / base, base))` The price is the ratio of two amounts that can each be one raw unit.
- `crates/market_data/src/clmm/book.rs:107`: `if let Some(trade) = self.trade(*amount0, *amount1, ctx.timestamp_ns) {` Each Swap of a recorded pool goes to PoolBook::trade and becomes a trade update.
- `crates/signals/src/signals/trade_attr_impulse.rs:65`: `TradeAttrImpulseKind::Price => event.update.price,` A consumer with no size weight emits the price directly.
- `src/algo_trading/fit_signals/trade_price.py:56`: `input=TradeAttrImpulse(self.instrument, "price"),` The shipped trade price fit signal uses this input in a VolumeClockedEMA.
- `docs/venues/market-data/univ4.md:197`: `units of USDC, so rounding alone can move its price by a few percent.` The documentation states only a small error. The code sets no upper limit on the error.

**Existing mitigations.** A swap with a zero amount on one side prints no trade. The trade size is the true dust size, thus signals with a size weight change very little after their first sample. The simulation spec refuses to trade a UNIV3 or UNIV4 instrument (crates/simulator/src/simulator/level_queue.rs:56). The documented source for the pool price is BookField near_price (docs/venues/market-data/univ4.md:167), which the swap does not falsify. No strategy config in the repository reads a UNIV trade price.

**Recommendation.** In PoolBook::trade (crates/market_data/src/clmm/book.rs:168), limit the printed price to the range between the pool price before the swap and the pool price after the swap, adjusted for the fee, or calculate the price from these two pool prices. As an alternative, publish no trade when the base amount or the quote amount is below a minimum number of raw units. Correct docs/venues/market-data/univ4.md:196, because the price error of a dust swap has no upper limit, and tell readers to use near_price for the pool price.

**Verification.** Two verifiers examined the weakness and confirmed it at medium. They corrected the raw amounts in the attack path (the quote amount is probably 2 raw units, which does not change the conclusion), added that the impact needs an operator-configured consumer of an unweighted UNIV trade price, and added that a size weight does not protect the first sample of VolumeClockedEMA.

<a id="rec-07"></a>
### REC-07 · Medium · A market data fetch on a recording host puts bucket files into the tree that the on-chain recorder trusts at its next start, with no chain check

- Severity: Medium. Status: Verified. Category: trust-in-external-data.
- Components: On-chain recorder core (crates/market_data/src/onchain); KURU2 recorder seed (crates/market_data/src/kuru2/venue.rs); Market data fetch (src/algo_trading/market_data/sync.py, src/algo_trading/market_data/fetch_batch.py); Remote research client (src/algo_trading/signal_sampling/historical_research.py, src/algo_trading/signal_sampling/cloud_prefetch.py)
- Locations: `src/algo_trading/market_data/sync.py:692`, `src/algo_trading/market_data/sync.py:695`, `src/algo_trading/market_data/sync.py:764`, `crates/market_data/src/onchain/files.rs:430`, `crates/market_data/src/onchain/engine.rs:723`, `crates/market_data/src/kuru2/venue.rs:192`, `crates/market_data/src/kuru2/venue.rs:107`, `docs/operations/host-roles.md:175`

On a prod host that also takes research jobs, a fetch writes each path that a bucket manifest lists into the market data tree that the recorders write. The fetch does not bind the path to the requested partition, and it checks the file only against the hash in the same manifest. At its next start, the on-chain recorder takes its publish frontier from the file names in that tree, and the KURU2 recorder seeds its book from the newest book snapshot segment there. No code compares the seed with the chain before the recorder publishes it on the live stream.

**Attacker.** A party that can write objects in the shared bucket (the catalog prefix and the data prefix of a colo). Examples are a compromised research host or a second prod host, because each host holds the object storage credential, and the object storage provider.

**Preconditions.** A prod host records an on-chain venue and also takes research jobs. The documentation gives this as a supported setup, but it is not the default. A research job or a manual fetch on that host fetches a partition whose manifest the attacker changed. The partition can be of any venue, because the manifest path is not bound to the partition. The recorder starts again after the fetch. A restart is routine: a recorder exits when a connection ends, and each release restarts the units.

**Attack path.**

1. The attacker stores a crafted Avro file in the bucket at a key that maps to the book snapshot directory of a KURU2 market. The start value in the file name is later than each real file, and the end value is a large multiple of the segment duration. The rows are book snapshot rows with orders and a block number that the attacker selects.
2. The attacker adds a segment entry for this path, with its SHA-256, to the manifest of a partition that research jobs read.
3. A research job runs on the prod host. The remote client refreshes the manifest from the bucket by default and, by default, runs as root, so the fetch can write into the tree of the service user. The prefetch gives no segment window, so the plan keeps each action.
4. build_fetch_partition_plan joins the manifest path to the market data root and plans a download when the file is absent or its hash differs from the manifest hash. execute_fetch_plan copies the object with rclone copyto, or with the batch copy in fetch_batch.py for a plan with two or more segments. An entry that names an existing recorded segment with a different hash replaces that segment.
5. The recorder starts again. Engine::open calls published_frontier, and published_through returns the largest end value of the \*.avro file names below the market directory. It does not open the files.
6. Silent stop of segment writes: ensure_window_aligned accepts the aligned end value, and publish_window then skips each later window of that market and dataset without a log line. The live stream continues, so no alarm shows.
7. False seed: in follow mode Kuru2Venue::seed uses i64::MAX as the target. The newest file by the start value in the name comes first, and recover builds the book from its newest row and resumes after its block number. With two or more markets, the attacker must select a block in a window that the incremental stream already has on disk, or the start fails.
8. After the catch-up, start_live publishes a book snapshot of each market on the live stream, and the engine publishes it again at each snapshot boundary. Because the snapshot dataset is also behind the false frontier, the recorder writes no newer snapshot, and each later start seeds from the crafted file again.
9. Start failure: an end value that is not a multiple of the segment duration makes ensure_window_aligned fail, and a block number above the chain head makes the block lookup fail. The unit then fails at each start.

**Impact.** The attacker selects resting orders in the KURU2 book that the recorder publishes on the live stream after a restart. A false order that no chain event names stays in the recorder book until crossing evidence removes it or a clean seed replaces it. Strategy processes that read the KURU2 feed get false trading inputs, and replay and research read the same false book. In the silent stop case, the archive of that market and dataset stops with no error. In the start failure case, the live stream of the venue stops. The publish frontier logic is in the shared on-chain recorder, so the silent stop and the start failure apply to each venue on it.

**Evidence.**

- `docs/operations/host-roles.md:177`: `` fetch into the same `/data/market_data/{colo}` tree its recorders write; a `` The documentation gives the fetch into the recorder tree as a supported setup.
- `src/algo_trading/market_data/sync.py:695`: `if local_path.exists() and (not expected_hash or file_sha256(local_path) == expected_hash):` The fetch keeps a local file only when its hash is equal to the hash in the same manifest. The path comes from the manifest at line 692 with no bind to the partition.
- `crates/market_data/src/onchain/files.rs:430`: `newest = Some(newest.map_or(end, |seen: i64| seen.max(end)));` The publish frontier is the largest end value in a file name. The function does not open the file.
- `crates/market_data/src/onchain/engine.rs:723`: `if window_on_disk(&self.published_through, window_start, &key) {` The engine skips each window that starts before the frontier, with no log line.
- `crates/market_data/src/kuru2/venue.rs:192`: `let target_ns = at.map_or(i64::MAX, |at| at.timestamp_ns);` In follow mode the seed accepts a snapshot file with any start value, also one in the future.
- `crates/market_data/src/kuru2/venue.rs:107`: `books.push(Kuru2Book::from_snapshot(market.clone(), &snapshot)?);` The recorder builds the book from the snapshot row with no comparison with the chain.

**Existing mitigations.** The bucket is private. A host that does not take research jobs has no fetch into the recorder tree. ensure_window_aligned refuses a frontier that is not on a window boundary (crates/market_data/src/onchain/engine.rs:360). The KURU2 verify step compares the top levels with getL2Book, but it runs at the end of a window, only for a recent block, and only writes a log line (crates/market_data/src/kuru2/venue.rs:269). The stale order rule removes a false order only when a later trade or order crosses its price.

**Recommendation.** Keep fetched data out of a tree that a recorder owns: give RemoteHistoricalResearchConfig a different market data root on a host that records, and correct docs/operations/host-roles.md. In build_fetch_partition_plan (src/algo_trading/market_data/sync.py), refuse a manifest path whose exchange, market directory, or date does not agree with the requested partition, and anchor the expected SHA-256 to the segment index, not to the manifest in the same bucket. In published_through (crates/market_data/src/onchain/files.rs) and in the seed, ignore a file whose name gives a start or end later than the present time. In the KURU2 seed (recover in crates/market_data/src/kuru2/venue.rs), compare the stored block hash with the chain, run the getL2Book comparison before start_live, and refuse to publish on a difference. Give research hosts a read-only object storage credential, and say so in the research host section of docs/operations/deployment.md.

**Verification.** Two verifiers examined the weakness and confirmed each step in the code at medium severity; none ran the path. They corrected these points: any fetched partition can list the crafted path, the remote job runs as root by default, a plan with two or more segments uses the batch copy, the false book is published at each snapshot boundary, and a case with two or more markets limits the block number that the attacker can select. A second report of the same weakness has no verdict; its statements are used only where the code supports them.

**Related entries.** [DAT-01](08-data-files.md#dat-01), [DAT-08](08-data-files.md#dat-08), [DEP-02](09-deploy.md#dep-02), [DEP-10](09-deploy.md#dep-10), [REC-02](#rec-02)

<a id="rec-08"></a>
### REC-08 · Medium · Dust liquidity positions make the UNIV3 and UNIV4 recorder read and store every initialized tick, on the recording task

- Severity: Medium. Status: Verified. Category: denial-of-service.
- Components: CLMM pool venue: PoolVenue::verify, PoolVenue::seed, read_one (crates/market_data/src/clmm/venue.rs); Tick reader initialized_ticks (crates/market_data/src/clmm/abi.rs); UNIV3 and UNIV4 chain readers and snapshot stores (crates/market_data/src/univ3, crates/market_data/src/univ4); On-chain recorder core (crates/market_data/src/onchain/engine.rs, crates/market_data/src/onchain/run.rs)
- Locations: `crates/market_data/src/clmm/venue.rs:369`, `crates/market_data/src/onchain/engine.rs:505`, `crates/market_data/src/clmm/abi.rs:82`, `crates/market_data/src/univ3/chain.rs:29`, `crates/market_data/src/univ4/chain.rs:28`, `crates/market_data/src/onchain/run.rs:280`, `crates/market_data/src/univ3/store.rs:221`, `crates/market_data/src/clmm/venue.rs:286`

At each window close, the UNIV3 and UNIV4 recorder reads the full state of each pool from the chain, which includes each initialized tick, and it does this on the recording task. Any account can add dust liquidity positions that initialize many ticks of a recorded pool. The read then needs many sequential RPC requests, and the default channel and the proposed channel of all pools of the recorder wait for it. Each minute snapshot also stores each tick that has a net liquidity that is not zero.

**Attacker.** A market participant. Any account can add liquidity to a recorded Uniswap pool.

**Preconditions.** The attacker pays the gas for one dust position for each tick, and the positions stay in the pool. No capital stays at risk. The tick spacing of the recorded pool limits the count: about 29,576 ticks at spacing 60, 177,455 at spacing 10, and 1,774,545 at spacing 1. The attacker cannot change the spacing of a pool. The stall time and a rate-limit failure depend on the RPC provider, which the repository does not specify.

**Attack path.**

1. The attacker mints dust liquidity positions on many tick ranges of a recorded pool. Each range boundary becomes an initialized tick on chain.
2. To increase only the chain read, adjacent ranges with equal liquidity are sufficient. The net at each shared tick is then zero, and add_net removes that entry (crates/market_data/src/clmm/pool.rs:125), but the tick stays initialized on chain.
3. To increase also the snapshot size, the attacker leaves a net that is not zero at each tick, for example with ranges that are not adjacent or with a different liquidity amount on each range. The gas cost has the same order.
4. At each window boundary, Engine::record_to awaits PoolVenue::verify (crates/market_data/src/onchain/engine.rs:505). verify calls read_one for each pool, with no time limit and no tick limit (crates/market_data/src/clmm/venue.rs:369).
5. initialized_ticks reads each bitmap word and then one info slot for each set bit (crates/market_data/src/clmm/abi.rs:63, crates/market_data/src/clmm/abi.rs:82). UNIV3 sends sequential JSON-RPC batches of 100 eth_getStorageAt calls (crates/market_data/src/univ3/chain.rs:29). UNIV4 sends sequential extsload calls of 1,000 slots (crates/market_data/src/univ4/chain.rs:28).
6. The follow loop awaits engine.record_to in one select arm (crates/market_data/src/onchain/run.rs:280). During the read, the recorder applies no blocks and does not poll the proposed logs. The live stream of each pool of the recorder stops.
7. Each minute, the snapshot writes one StoredTick for each net entry (crates/market_data/src/univ3/store.rs:221, crates/market_data/src/univ4/store.rs:205). The engine holds these rows in memory until the window closes (crates/market_data/src/onchain/engine.rs:587).
8. A read error makes verify return an error and the recorder exits. After the restart, PoolVenue::seed does the same full read (crates/market_data/src/clmm/venue.rs:286).

**Impact.** The live stream of each pool in the recorder stops for the read time at each window boundary. Windows are UTC-aligned, thus the attacker knows the time. With 177,455 initialized ticks, UNIV3 sends about 1,775 sequential batches for one pool in each window. If the RPC provider limits the rate or the read fails, the recorder exits and the same read at startup can fail again. With nets that are not zero, memory use grows with the tick count times the 15 snapshots of a window, and disk use grows. The recorder unit has no MemoryMax line (src/algo_trading/deployment/services.py:403), thus the growth can cause an out-of-memory condition that stops other recorders on the host. A strategy that uses a UNIV3 or UNIV4 instrument as a signal input gets a stale Feed and its orders are cancelled. The documentation says that nothing trades these pools, thus the impact is a delayed or stale reference feed, more RPC load, and more memory.

**Evidence.**

- `crates/market_data/src/onchain/engine.rs:505`: `self.venue.verify(&mut self.state, &self.last_block).await?;` The window check runs on the recording task, before publish_window.
- `crates/market_data/src/clmm/venue.rs:369`: `let chain = self.read_one(pool, at.number).await?;` verify reads each pool fully. An error stops the recorder.
- `crates/market_data/src/clmm/abi.rs:82`: `let infos = read(ticks.iter().map(|tick| tick_slot(*tick)).collect()).await?;` One info slot is read for each initialized tick. No limit exists.
- `crates/market_data/src/univ3/chain.rs:29`: `for chunk in slots.chunks(SLOTS_PER_BATCH) {` The batches of 100 slots (line 19) go out one after the other.
- `crates/market_data/src/onchain/run.rs:280`: `engine.record_to(source, settings, &mut tee, finalized).await?;` The follow loop waits in this select arm, thus the proposed channel also stops.
- `crates/market_data/src/univ3/store.rs:224`: `.map(|(tick, net)| StoredTick {` Each minute snapshot stores one row entry for each net entry of the pool.

**Existing mitigations.** The drawn book has a limit of 500 ticks on each side (crates/market_data/src/clmm/book.rs:36), thus the work for each event has a limit. The tick spacing limits the tick count. add_net removes a net entry that becomes zero, thus equal adjacent dust ranges do not increase the snapshots. retry_state_lag retries only state lag errors. The window writer compresses on a different thread. The stale Feed rule (data more than 30 s old, or 90 s of silence on chain, docs/architecture/feed-validity.md:59) cancels the orders of a strategy that reads the feed, thus a long read gives a held strategy and not a price from old data. The documentation says that nothing trades these pools (docs/venues/market-data/univ3.md:5).

**Recommendation.** Move the pool check of PoolVenue::verify off the recording task, with a pinned block, and apply its result when it completes. In each window, check only the ticks near the drawn depth, and check the full pool at a lower rate. Give read_one a time limit in verify and continue recording when the limit expires. In to_stored_snapshot (crates/market_data/src/univ3/store.rs and crates/market_data/src/univ4/store.rs), do not write all ticks in each minute snapshot when they did not change. Add an alarm for the tick count of a pool, and add MemoryMax to recorder_unit in src/algo_trading/deployment/services.py.

**Verification.** Two verifiers examined the weakness and confirmed it at medium with changes. They corrected the first steps of the attack path: equal adjacent dust ranges cancel in the net map, thus they increase only the chain read, and the snapshot, memory, and disk growth need nets that are not zero. They also said that the stall time and the rate-limit exit depend on the RPC provider and are not confirmed from the repository.

**Related entries.** [REC-11](#rec-11)

<a id="rec-09"></a>
### REC-09 · Medium · The Bybit recorder publishes block trades and RPI trades as order-book trades, and the Engine clears each level that the trade price crosses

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

<a id="rec-10"></a>
### REC-10 · Medium · The Crystal normalizer drops a fill that comes before its placement entry and then publishes the order at its full initial size

- Severity: Medium. Status: Verified. Category: trust-in-external-data.
- Components: Crystal recorder: per-order normalizer (CrystalBookState); Crystal live stream, book snapshots, and archive; Crystal replay and strategy simulation
- Locations: `crates/market_data/src/crystal/normalize.rs:347`, `crates/market_data/src/crystal/normalize.rs:268`, `crates/market_data/src/crystal/venue.rs:260`, `crates/market_data/src/crystal/event_book.rs:73`, `crates/market_data/src/crystal/replay.rs:90`, `crates/market_data/src/onchain/engine.rs:505`, `crates/runtime/src/bin/algo_mm_bot.rs:2024`, `crates/market_data/src/crystal/order_events_tests.rs:59`

The Crystal recorder applies router logs in log order. When a Fill log names an order that is not in the book, the normalizer publishes a trade only and keeps no record of the fill. When the buffered OrdersUpdated entry that places this order follows, the normalizer inserts the order with its initial size. The repository documents this log order for the level oracle, but the per-order normalizer has no equivalent step. The published book then holds an order, or a part of an order, that does not exist on the chain.

**Attacker.** A market participant on Crystal who controls the maker side and the taker side of one transaction. The same defect also occurs with no attacker, when a normal transaction places and fills one order in one call.

**Preconditions.** 1. The router emits the Fill of a new order before the buffered OrdersUpdated entry that places this order. The repository states this log order in a code comment and in a synthetic test fixture. The contract source is not in the repository, and the recorded mainnet test data does not show this case. This precondition is not confirmed. 2. One router call can hold the placement and a taker order. The repository names a `batchOrders` router function but does not show that a batch accepts a taker action. This is an assumption. 3. A self-trade is possible. Self-trade prevention is an option of the taker order, and a recorded mainnet receipt in the test data has one owner on the Fill log and on the Trade log. 4. The price of the phantom order is strictly inside the real spread. At or behind the best price, the taker order must first fill the orders of other makers. 5. A strategy uses the Crystal book as a pricing input.

**Attack path.**

1. The attacker sends one router call. The call places a limit order X at a price inside the spread and fills X with a taker order that does not use self-trade prevention.
2. The transaction emits the Fill log for X first. The OrdersUpdated entry that places X with its initial size follows.
3. CrystalVenue::apply_block applies each decoded event in log order and sends each update to the live stream (crates/market_data/src/crystal/venue.rs:257-261).
4. CrystalBookState::normalize_event gets the Fill. X is not in the book. The function publishes a trade only and returns (crates/market_data/src/crystal/normalize.rs:346-355).
5. normalize_event gets the Place entry. It inserts X with the initial size and publishes an OrderPlaced update (crates/market_data/src/crystal/normalize.rs:268, :279-283).
6. The stale-order rule removes nothing, because no order on the other side crosses the price of X.
7. X does not exist on the chain. X stays in the recorder book, in the minute book snapshots of the window, in the archive, and in the Feed of each consumer.

**Impact.** The live stream shows an order that does not exist. The attacker selects the side and the size, and a price inside the real spread. The cost is the taker fee of a self-trade (approximately 3 bps of the notional with the default fees) and gas. A real resting order gives a similar book change, so the gain for the attacker is a spoof with no execution risk and no locked funds. A strategy whose valuation reads the Crystal book can move its orders by less than the real spread. The attack does not forge fills or position, because order entry reads its own logs. The phantom stays until a trade goes through its price, a resting order on the other side crosses it, a later event uses the same `price:order_id` key, the publisher session changes, or a recorder book snapshot arrives while the Feed is not valid. The verification walk at the window boundary repairs the recorder book and the subsequent book snapshots only. It does not seed valid consumers again. Replay and strategy simulation use the same normalizer and show the same error. When the fill is partial, the book shows the filled part as extra size. The order entry documentation says that no funded order has gone through the Crystal adapter.

**Evidence.**

- `crates/market_data/src/crystal/event_book.rs:73`: `/// OrdersUpdated is buffered and may follow fills of newly placed orders.` The repository documents the log order. The level oracle sums the deltas of a block for this reason. The per-order normalizer does not.
- `crates/market_data/src/crystal/normalize.rs:347`: `if !tracked {` A Fill of an order that is not in the book goes into this branch. The branch pushes a trade update at line 350 and returns at line 354. It keeps no record of the fill.
- `crates/market_data/src/crystal/normalize.rs:268`: `self.insert(side, price_raw, order_id, size_raw);` The subsequent Place entry inserts the order with the initial size. No code subtracts an earlier fill.
- `crates/market_data/src/crystal/venue.rs:260`: `for update in state.books[index].apply_decoded(event, &ctx, &maker) {` apply_block applies each event in log order and pushes each update to the live output at line 261. There is no netting for each transaction.
- `crates/market_data/src/crystal/replay.rs:90`: `Ok(book.apply_decoded(decoded, &ctx, &maker))` Replay uses the same normalizer, so replay and strategy simulation build the same wrong book.
- `crates/runtime/src/bin/algo_mm_bot.rs:2024`: `} else if market_data.feed_is_valid(instrument) {` The live runtime drops a recorder book snapshot (line 2025, `continue;`) while the Feed is valid. Thus a repaired book snapshot does not correct a seeded consumer.

**Existing mitigations.** The stale-order rule removes the phantom when a trade or a new resting order crosses it (crates/market_data/src/crystal/normalize.rs:248). CrystalVenue::verify replaces the recorder book with a chain walk at each window boundary (crates/market_data/src/crystal/venue.rs:306-317, called only at crates/market_data/src/onchain/engine.rs:505). This repair changes the recorder book and the subsequent book snapshots only. docs/reference/market-data-spec/onchain-engine.md:204 says that no consumer is seeded again for the repair. A Crystal resting order must be post-only, so the chain refuses a strategy order that crosses the real book. Order entry gets fills from its own log polling (docs/venues/market-data/crystal.md:86).

**Recommendation.** First, confirm the log order against the Crystal contract source at the commit that docs/operations/data-backfill/crystal.md:99 pins, or against a recorded mainnet transaction that places and fills one order in one call. Then change CrystalBookState::normalize_event in crates/market_data/src/crystal/normalize.rs: in the untracked branch of the Fill arm, keep the fill (order key and remaining size) for the current transaction. In the Place arm, insert the remaining size when a kept fill exists for the key, and insert nothing when the remaining size is zero. Clear the kept fills at the end of the transaction. Add a normalizer test that runs CrystalBookState on tests/fixtures/crystal_event_book.json and compares the book of each block with EventBook. No such test exists: only order_events_tests.rs and event_book_tests.rs read the fixture, and neither test uses the normalizer. Start a new publisher session when CrystalVenue::verify finds a difference, so that consumers seed again from the repaired book.

**Verification.** Three verifiers examined the weakness and all three confirmed the code defect with changes. Each verifier decoded the synthetic fixture independently and got the same result (level oracle 3e18, per-order rules 5e18 at one price). All three decreased the severity from high to medium, because the log order is not confirmed against the contract or mainnet data, the phantom price is limited to the real spread, and the attack does not forge fills or position. They also corrected the attack path (one router call and no self-trade prevention are assumptions) and removed the claim of certain profit against moved quotes.

<a id="rec-11"></a>
### REC-11 · Medium · The Crystal verification walk runs on the recording task with no time limit, and the number of resting orders sets its duration

- Severity: Medium. Status: Verified. Category: denial-of-service.
- Components: Crystal recorder: window-boundary verification and seed walk; On-chain recorder engine (follow loop); Crystal live stream (default and proposed channels)
- Locations: `crates/market_data/src/onchain/engine.rs:505`, `crates/market_data/src/crystal/venue.rs:307`, `crates/market_data/src/crystal/venue.rs:89`, `crates/market_data/src/crystal/seed.rs:134`, `crates/market_data/src/crystal/seed.rs:142`, `crates/market_data/src/onchain/run.rs:280`, `crates/market_data/src/crystal/event_seed.rs:83`, `docs/venues/market-data/crystal.md:128`

At each window boundary, the on-chain recorder engine awaits the Crystal verification walk before it publishes the window and applies more blocks. The walk makes one `eth_call` for each price level and one for each resting order, in series, over the full depth of the book, with no time limit. A market participant who keeps many small orders resting makes the walk long, and the Crystal live stream is silent for the walk time. When the walk is longer than 30 s, each consumer Feed goes stale and the live runtime cancels every open order.

**Attacker.** A market participant on Crystal who keeps many small orders resting on a recorded market.

**Preconditions.** The Crystal recorder runs in follow mode, as the example production services config shows. The attacker has capital for the orders, and the capital returns when the attacker cancels them. The minimum order value in the recorded test market is small (5 USDC in the test data at crates/venues/src/crystal/definition.rs:306). The repository does not show a limit on resting orders for each account, and the exchange contract is not in the repository. The time for each call is an estimate: the documentation gives 546 serial calls in 25 s for the Perpl walk on the public endpoint, which is the default Crystal endpoint. With a dedicated RPC node, the attacker needs more orders in proportion.

**Attack path.**

1. The attacker places many small resting orders on a recorded market. The orders can be far from the best prices, because the walk reads the full tick distance (crates/market_data/src/crystal/event_seed.rs:83-90).
2. At a window boundary, Engine::record_to awaits venue.verify before it publishes the window and applies more blocks (crates/market_data/src/onchain/engine.rs:505).
3. The follow loop awaits record_to inside its select branch (crates/market_data/src/onchain/run.rs:280). The default channel and the proposed channel both stop during the walk.
4. CrystalVenue::verify walks each market, one after the other (crates/market_data/src/crystal/venue.rs:307, :88-89).
5. seed_orders makes one call for each price level and one call for each order, in series (crates/market_data/src/crystal/seed.rs:134, :141-142). At approximately 46 ms for each call, approximately 650 resting orders make the walk longer than 30 s.
6. During the walk, the recorder publishes no update and no book snapshot. After the walk, the first envelope has a block time that is as old as the walk.
7. A consumer marks the Feed stale when an update arrives more than 30 s old, or when no envelope arrives for 90 s. The live runtime then cancels every open order. The Feed becomes valid again only when an update arrives less than 2 s old.
8. An RPC error in the walk goes out of verify with the `?` operator. The recorder stops, and the restart runs the same walk in CrystalVenue::seed (crates/market_data/src/crystal/venue.rs:220).

**Impact.** The Crystal live stream stops at each 15-minute window boundary for the walk time. A strategy quotes on an old Crystal book during the walk, for a maximum of 90 s, and then cancels its orders with the trigger `stale_feed`. The attacker selects the walk time with the number of resting orders and knows the boundary times in advance. Fills and position stay correct, because order entry reads its own logs and not the live stream. Other Feeds continue. The loss from old quotes depends on how the strategy uses the Crystal book. At 100000 orders on one price level, the walk returns an error, and the recorder then fails at each start until the level becomes smaller. Each book event also costs time in proportion to the number of resting orders (quantity_at, crates/market_data/src/crystal/normalize.rs:169).

**Evidence.**

- `crates/market_data/src/onchain/engine.rs:505`: `self.venue.verify(&mut self.state, &self.last_block).await?;` The engine awaits the walk on the recording task before it publishes the window (line 507) and before it applies more blocks (line 518).
- `crates/market_data/src/onchain/run.rs:280`: `engine.record_to(source, settings, &mut tee, finalized).await?;` The follow loop awaits record_to in a select branch, so the task publishes no finalized block and no proposed block during the walk.
- `crates/market_data/src/crystal/venue.rs:307`: `let walks = self.walk_at(&at.hash).await?;` verify has no time limit. An error goes out with `?` and stops the recorder.
- `crates/market_data/src/crystal/seed.rs:134`: `let mut pointer = level_head(rpc, config, market, hash, price).await?;` One serial call for each price level.
- `crates/market_data/src/crystal/seed.rs:142`: `order_size_and_next(rpc, config, market, hash, price, pointer).await?;` One serial call for each resting order. The only limit is MAX_ORDERS_PER_LEVEL = 100_000 at seed.rs:32.
- `crates/runtime/src/bin/algo_mm_bot.rs:1501`: `const STALE_FEED_AGE_NS: u64 = 30_000_000_000;` A Feed goes stale when an update arrives more than 30 s old (algo_mm_bot.rs:1610). The on-chain silence limit is 60 s plus this value (crates/runtime/src/bin/algo_mm_bot/feed_silence.rs:28).

**Existing mitigations.** MAX_ORDERS_PER_LEVEL stops the walk of one price level at 100000 orders, with an error (crates/market_data/src/crystal/seed.rs:32, :137-140). The stale-age rule and the 90 s silence limit bound the time that a strategy quotes on an old book, and the live runtime cancels every open order when a Feed goes stale (docs/architecture/feed-validity.md:132-136). The walk retries on RPC state lag. The walk has no time limit and no depth limit: docs/venues/market-data/crystal.md:128-129 says that `CRYSTAL_DISTANCE` and `CRYSTAL_MAX_LEVELS` bound the walk, but event_seed::levels sends the full tick distance to the contract.

**Recommendation.** Move the walk off the recording task. In Engine::record_to (crates/market_data/src/onchain/engine.rs:505), start CrystalVenue::verify as a separate task on a copy of the book at the boundary block, continue to apply and publish blocks, and apply the result when it is complete. Give the walk a time limit below the 30 s stale age (STALE_FEED_AGE_NS). When the limit expires, log the event and continue to record without the repair. Send the `level_head` and `order_size_and_next` calls of seed_orders in JSON-RPC batches. Report the walk time and the number of walked orders as a metric. Correct docs/venues/market-data/crystal.md:128-129, or apply `CRYSTAL_DISTANCE` and `CRYSTAL_MAX_LEVELS` to the walk in crates/market_data/src/crystal/event_seed.rs.

**Verification.** Two verifiers examined the weakness and both confirmed it at medium, with changes. They corrected the threshold (the Feed goes stale after a walk of 30 s, thus approximately 650 orders are sufficient, not 2000), made the claim about trades against old quotes weaker (fills come from order entry, and the time on an old book has a maximum of 90 s), and found that the documented walk limits do not apply to the walk. The time for each call is an estimate from the Perpl walk on the public endpoint, and the absence of a limit on resting orders for each account is not confirmed.

**Related entries.** [REC-08](#rec-08)

<a id="rec-12"></a>
### REC-12 · Medium · The on-chain recorder core keeps each row of the open window in memory, and an on-chain participant sets the row count

- Severity: Medium. Status: Verified. Category: denial-of-service.
- Components: On-chain recorder core: window buffer (crates/market_data/src/onchain/engine.rs); Window writer and encoder (crates/market_data/src/onchain/window_writer.rs, crates/market_data/src/onchain/files.rs); KURU2 recorder and Perpl recorder; Recorder systemd unit (src/algo_trading/deployment/services.py)
- Locations: `crates/market_data/src/onchain/engine.rs:685`, `crates/market_data/src/onchain/engine.rs:50`, `crates/market_data/src/onchain/engine.rs:733`, `crates/market_data/src/onchain/window_writer.rs:68`, `crates/market_data/src/onchain/files.rs:207`, `crates/market_data/src/kuru2/venue.rs:225`, `crates/market_data/src/perpl/venue.rs:185`, `src/algo_trading/deployment/services.py:403`

The on-chain recorder core buffers each decoded row of the open 15-minute window in memory and writes nothing to disk before the window closes. The core has no limit on rows or bytes, and the recorder unit has no memory limit. A market participant who pays gas for many records of a recorded market in one window makes the recorder use all memory. After each restart the recorder reads the same window again, so the stop repeats.

**Attacker.** A market participant who sends transactions to a recorded on-chain market (KURU2 or Perpl). The attacker needs no special position and pays gas only.

**Preconditions.** The recorder follows the chain and records the market that the transactions name. The attacker pays the gas for sufficient records in one 15-minute window to make the buffered rows larger than the free memory of the host. The repository does not give the gas cost of one record or the heap size of one buffered row. The value of some kilobytes for each row is an estimate (the KURU2 row schema has 31 fields), and the attack needs approximately millions of records in one window.

**Attack path.**

1. The attacker sends transactions that make a recorded market emit many records in one window. KURU2 records one row for each decoded record, sentinels included (crates/market_data/src/kuru2/store.rs:4, crates/market_data/src/kuru2/venue.rs:225).
2. For Perpl, a refused order request is sufficient. The recorder builds one row for each order event of a recorded market (crates/market_data/src/perpl/venue.rs:185), and a code comment says that the exchange emits the request log before it validates the request (crates/market_data/src/perpl/mod.rs:315).
3. Engine::apply pushes each row, a decoded Avro value, to MarketWindow.rows (crates/market_data/src/onchain/engine.rs:685). No code counts the rows or the bytes.
4. The rows stay in memory until the first block at or after the window end (crates/market_data/src/onchain/engine.rs:507, docs/reference/market-data-spec/onchain-engine.md:62).
5. At the window end, publish_window moves the rows to a channel that has no bound (crates/market_data/src/onchain/engine.rs:733, crates/market_data/src/onchain/window_writer.rs:68). encode() then builds the complete file in a memory buffer and clones each row while it writes (crates/market_data/src/onchain/files.rs:193, crates/market_data/src/onchain/files.rs:207).
6. The process uses all memory and the kernel stops it. The recorder unit has Restart=always and no MemoryMax (src/algo_trading/deployment/services.py:403).
7. After the restart, the recorder fetches the open window again (crates/market_data/src/onchain/engine.rs:9). The chain data does not change, so the recorder builds the same rows and stops again.

**Impact.** The recorder of one venue stops again and again and cannot go past the window. Recording and the live stream of that venue stay down until an operator adds memory or changes the code. Each strategy that reads this live stream holds a stale Feed and stops quoting, which is a safe failure. The archive has a gap. Because the unit has no memory limit, other units on the same host can lose memory before the kernel stops the recorder, but the kernel most probably stops the recorder first. No funds, keys, or data integrity are at risk.

**Evidence.**

- `crates/market_data/src/onchain/engine.rs:50`: `rows: Vec<AvroValue>,` The buffer of the open window for one market holds decoded Avro values.
- `crates/market_data/src/onchain/engine.rs:685`: `Some(buffered) => buffered.rows.push(row),` Engine::apply appends each row. There is no count and no byte limit.
- `docs/reference/market-data-spec/onchain-engine.md:62`: `after the window end is processed. Rows are buffered in memory until then.` The specification confirms that the rows stay in memory until the window closes.
- `crates/market_data/src/onchain/window_writer.rs:68`: `let (jobs, job_receiver) = mpsc::channel::<Job>();` The queue of the window writer has no bound.
- `crates/market_data/src/perpl/mod.rs:316`: `/// submitting orders is permissionless, so a rejected order is still mined.` A refused Perpl order request also gives a log, so the attacker needs no valid order.
- `src/algo_trading/deployment/services.py:403`: `"Restart=always",` recorder_unit (lines 376 to 415) sets no MemoryMax. The Live Viewer unit sets one at line 458.

**Existing mitigations.** The gas cost of the records is the only limit for the attacker. BATCH_BLOCKS limits one log request, not the window. The window writer thread moves compression off the recording task, but its queue has no bound. Perpl clamps caller-chosen fields, so one request cannot stop the decoder (crates/market_data/src/perpl/mod.rs:321). The stop makes strategies stop quoting, and does not make them trade on bad data.

**Recommendation.** In crates/market_data/src/onchain/engine.rs, write the rows of the open window to a partial segment as encoded Avro blocks during the window, so that memory does not grow with the window. As an alternative, set a row limit or byte limit for each MarketWindow and split the segment at the limit. In WindowWriter::spawn (crates/market_data/src/onchain/window_writer.rs:68), use mpsc::sync_channel with a small bound. In encode() (crates/market_data/src/onchain/files.rs:190), write to the file and do not clone each row. In recorder_unit (src/algo_trading/deployment/services.py:376), add a MemoryMax line, as the Live Viewer unit has. Document an operator procedure to pass a window that is too large.

**Verification.** Two verifiers examined the weakness and confirmed each quoted line, the missing limit, and the restart loop, with severity medium. They corrected the calibration: the gas cost and the row size are estimates that the repository cannot confirm, and the main impact is a repeating stop of one venue recorder, not a host failure. A second reviewer reported the same path for Perpl with no verdict; the code supports its statements that this entry uses.

**Related entries.** [DEP-20](09-deploy.md#dep-20), [REC-25](#rec-25), [REC-29](#rec-29)

<a id="rec-13"></a>
### REC-13 · Low · A caller-chosen Perpl expiryBlock at or above 2^63 makes a segment unreadable for replay

- Severity: Low. Status: Verified. Category: memory-numeric-safety.
- Components: Perpl recorder (order event rows); Perpl replay reader; Perpl snapshot reader for recorder resume
- Locations: `crates/market_data/src/perpl/avro.rs:664`, `crates/market_data/src/perpl/replay.rs:339`, `crates/market_data/src/perpl/mod.rs:322`, `crates/market_data/src/perpl/decode.rs:18`, `crates/market_data/src/perpl/avro.rs:140`, `crates/market_data/src/avro_decode.rs:369`, `crates/market_data/src/replay/segments.rs:95`, `crates/market_data/src/perpl/recover.rs:47`

The Perpl recorder saturates a caller-chosen `expiryBlock` to `u64::MAX` and then casts it to `i64`, so a value of 2^63 or more becomes a negative Avro long in the OrderRequest row. The replay reader declares the field as `Option<u64>` and refuses the negative value, and the reader decodes all rows of a segment, so one such row makes the full segment fail. Any market participant can send one order request for each 15-minute window of a recorded market, and feed replay, signal sampling, and strategy simulation then fail for each replay window that reads that segment.

**Impact.** Offline replay, signal sampling, and strategy simulation fail for the segments that hold such a row. Recording, upload, the live stream, and live strategies continue. The recorded bytes stay intact, and a change to the reader type makes the segments readable again, so no data is lost. Not confirmed: if the exchange lets an order rest with such an `expiryBlock`, the same cast writes OrderPlaced rows and book snapshot rows (crates/market_data/src/perpl/avro.rs:457, crates/market_data/src/perpl/avro.rs:612), and the recorder resume would also fail at crates/market_data/src/perpl/recover.rs:47.

**Evidence.**

- `crates/market_data/src/perpl/avro.rs:664`: `.map(|value| Value::Union(1, Box::new(Value::Long(value as i64))))` The writer casts the saturated u64 (crates/market_data/src/perpl/mod.rs:322) to i64. A value of 2^63 or more becomes a negative long.
- `crates/market_data/src/perpl/replay.rs:339`: `expiry_block: Option<u64>,` The replay type is unsigned. The decoder calls `visitor.visit_i64` (crates/market_data/src/avro_decode.rs:369), and the u64 visitor refuses a negative value.

**Recommendation.** In `optional_u64_field` in crates/market_data/src/perpl/avro.rs, clamp the value to `i64::MAX` before the cast, or write null when the value is out of range. Make the readers tolerant so that existing segments stay readable: change `ArchivedOrderRequest.expiry_block` and `ArchivedOrder.expiry_block` in crates/market_data/src/perpl/replay.rs (lines 339 and 353) and the snapshot field in crates/market_data/src/perpl/recover.rs:47 to `i64` or to a visitor that saturates. Add a test that records a request with `u64::MAX` in each caller field and then replays the segment.

**Verification.** Two verifiers examined the weakness and both confirmed the write path and the read path from the code. Both lowered the severity from medium to low, because only offline tools fail and a reader change recovers all data, and both narrowed the impact to one segment for each transaction. The resting-order case that would also stop the recorder resume is not confirmed, because the repository does not contain the exchange contract.

<a id="rec-14"></a>
### REC-14 · Low · A first live run of the Perpl or Crystal recorder starts from an empty book, and consumers accept the incomplete book as valid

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

**Related entries.** [REC-24](#rec-24), [REC-41](#rec-41)

<a id="rec-15"></a>
### REC-15 · Low · A look-alike contract or token gets the canonical instrument ID, because names come from token symbols and KURU markets have no registry check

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

**Related entries.** [REC-34](#rec-34)

<a id="rec-16"></a>
### REC-16 · Low · A native ID from the recorded instruments file becomes a market directory name without a path check

- Severity: Low. Status: Verified. Category: path-traversal.
- Components: Databento recorder; Hyperliquid, Coinbase, and HelloTrade recorders; Shared rotating writer (crates/market_data/src/rotating_writer.rs); Deployment check for recorded instruments (src/algo_trading/deployment/recorded_instruments.py)
- Locations: `crates/market_data/src/rotating_writer.rs:218`, `crates/market_data/src/databento.rs:756`, `crates/market_data/src/databento/config.rs:79`, `crates/market_data/src/rotating_writer.rs:64`, `crates/market_data/src/avro_files.rs:112`, `crates/market_data/src/hyperliquid.rs:735`, `crates/market_data/src/coinbase.rs:661`, `src/algo_trading/deployment/recorded_instruments.py:85`

The Databento recorder uses the raw symbol from the recorded instruments file as the market directory, and the only check is that the value is trimmed, upper case, and not empty. A value with `/` and `..` components (for example `SPY/2026/../../../../..`) moves the startup recovery sweep of the rotating writer to the market data root or above it. The sweep then renames, rewrites, or removes each open `<digits>.avro` segment of the other recorders and writes early segment spool events for them. The Hyperliquid, Coinbase, and HelloTrade recorders build the directory the same way, but the venue listing must also contain the crafted ID.

**Impact.** Open segments of other venues on the host get finalized names and early segment spool events, or the sweep removes them when they have no readable row. The other recorders fail at their next rotation and start again, which interrupts their live streams. Data of live-only venues for those windows is lost or has a wrong registration. The sweep follows symbolic links, and more `..` components move it above the market data root to each matching file that the service user can write. No funds, keys, or code execution are in the path. A false symbol does not make the Databento recorder create a segment file outside its tree in normal use, because the recorder exits when the gateway does not map the symbol.

**Evidence.**

- `crates/market_data/src/databento.rs:756`: `market_dir: market.raw_symbol.clone(),` The raw symbol from the recorded instruments file becomes the market directory. The check at crates/market_data/src/databento/config.rs:79 accepts `/` and `..`.
- `crates/market_data/src/rotating_writer.rs:218`: `let mut dirs = vec![spec.dataset_dir.join(&spec.market_dir)];` The recovery sweep, which `RotatingAvroWriter::new` calls at line 64, starts at this joined path and goes into each subdirectory.

**Recommendation.** Add one shared check that `RotatingWriterSpec` construction (or `market_window_dir` and `recover_unfinalized_files` in crates/market_data/src/rotating_writer.rs) applies to `market_dir`: refuse a name that is empty, absolute, `.` or `..`, or that contains `/` or `\`. Apply the same single-component rule in `_valid_native_id` in src/algo_trading/deployment/recorded_instruments.py, so the deployment tools refuse the entry before installation.

**Verification.** Two verifiers examined the weakness, one for each report, and both confirmed the missing path check and the recovery sweep from the code; neither ran the path. They gave low and info; the entry uses low, because the code shows the removal and rename of open segments of other recorders. One verifier corrected the impact (no file creation outside the tree in normal use for Databento), added the precondition that the intermediate directories must exist, and added the deployment check to the recommendation.

<a id="rec-17"></a>
### REC-17 · Low · A short Databento record or metadata block causes a panic in the recorder, and the locked decoder accepts a record length that is not a multiple of 8

- Severity: Low. Status: Verified. Category: memory-numeric-safety.
- Components: Databento recorder record loop (crates/market_data/src/databento.rs); Databento symbol check (crates/market_data/src/databento/config.rs); dbn 0.69.0 `RecordRef` and `DbnFsm` (locked dependency); databento 0.61.0 live client (locked dependency)
- Locations: `crates/market_data/src/databento.rs:230`, `crates/market_data/src/databento.rs:232`, `crates/market_data/src/databento.rs:234`, `crates/market_data/src/databento/config.rs:140`, `crates/market_data/src/databento/config.rs:145`, `Cargo.lock:690`, `Cargo.lock:674`

The recorder reads each record with `record.get::<T>()`, which contains an `assert!` in the locked dbn 0.69.0 crate: a record with the correct record type but a length below the size of `T` causes a panic, because the decoder refuses only a length below 16 bytes. The locked client and decoder have the same fault for short SYSTEM and ERROR records, for short records on the version upgrade path, and for a metadata length of 100 to 103. The decoder also accepts a record length that is not a multiple of 8, and a release build then makes misaligned record references, which is undefined behavior in Rust.

**Impact.** Each panic stops the recorder process, and systemd starts it again after 5 s, so the attacker can hold the recorder in a restart loop. During that time, the Databento instruments have no live data and no recorded segments, and their feeds are invalid for strategies. A panic does not run `close_writers` in `App::run`; the `Drop` of the writer or the next start finalizes the open segments. The same attacker can already stop the recorder when it closes the connection. The verifier found no read or write outside the buffer, and no practical effect of the misaligned references on x86-64 or aarch64.

**Evidence.**

- `crates/market_data/src/databento.rs:230`: `if let Some(mbp1) = record.get::<Mbp1Msg>() {` `get` panics when the record type agrees but the record is shorter than the type. Lines 232 and 234 do the same for `Cmbp1Msg` and `TradeMsg`.
- `crates/market_data/src/databento/config.rs:140`: `if let Some(mapping) = record.get::<SymbolMappingMsg>() {` The same panic for a short symbol mapping record while the symbol check is not done. Line 145 does the same for `ErrorMsg`.

**Recommendation.** In crates/market_data/src/databento.rs:230-234 and crates/market_data/src/databento/config.rs:140-145, replace `record.get::<T>()` with `record.try_get::<T>()` (or compare `record.record_size()` with the size of the type first) and return an error, not a panic. Refuse a record whose `record_size()` is not a multiple of 8 before the recorder reads it. Report the panics in the client log path, the version upgrade path, and the metadata decoder, and the alignment check that is only a debug assertion, to the Databento maintainers. Use an encrypted and authenticated path to the gateway when the vendor supplies one.

**Verification.** One verifier examined the weakness and confirmed it at severity low from the recorder code and the locked crate sources. The verifier corrected these points: on the upgrade path the panic comes from the `assert!` in `get`, not from the `unwrap`; the two symbol check lines are reachable only in limited cases; and the alignment path needs a record type that the recorder ignores. The writer of this entry checked the repository lines only; the crate sources are not in the repository.

**Related entries.** [REC-04](#rec-04), [REC-25](#rec-25)

<a id="rec-18"></a>
### REC-18 · Low · A silent monadNewHeads websocket stops on-chain recording with no error and no restart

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

**Related entries.** [REC-27](#rec-27)

<a id="rec-19"></a>
### REC-19 · Low · Coinbase and Lighter recorders do not check venue sequence numbers, and the Kraken recorder waits without a time limit for a new book snapshot

- Severity: Low. Status: Verified. Category: trust-in-external-data.
- Components: crates/market_data/src/coinbase.rs; crates/market_data/src/lighter.rs; crates/market_data/src/kraken/mod.rs
- Locations: `crates/market_data/src/coinbase.rs:341`, `crates/market_data/src/coinbase.rs:357`, `crates/market_data/src/coinbase.rs:306`, `crates/market_data/src/coinbase.rs:602`, `crates/market_data/src/lighter.rs:340`, `crates/market_data/src/lighter.rs:342`, `crates/market_data/src/kraken/mod.rs:334`, `docs/architecture/feed-validity.md:346`

The Coinbase recorder copies `sequence_num` to `source_sequence`, and the Lighter recorder stores `nonce` and `begin_nonce`, but no code compares these values with the last value. If a venue fault drops one book message, the feed stays valid with a wrong level until a later update sets or crosses that level, or until the recorder starts again. The Kraken recorder detects the loss with the venue checksum and subscribes again, but its wait for the new book snapshot has no time limit.

**Impact.** A strategy can price from a level that is not in the venue book, for a bounded time. The archive has the same error, so replay and research results for that interval are also wrong.

**Evidence.**

- `crates/market_data/src/coinbase.rs:341`: `source_sequence: envelope.sequence_num,` The recorder only copies the venue sequence into the event. No code compares it with the last value. Line 357 does the same for book updates.
- `crates/market_data/src/lighter.rs:342`: `let begin_nonce = message.order_book.begin_nonce;` The recorder reads `begin_nonce` and `nonce` (line 340) and only stores them (lines 365 to 367). It does not require `begin_nonce` to be equal to the last `nonce`.

**Recommendation.** Make the recorder exit when the venue sequence shows a gap, so the service manager restarts it and it gets a new book snapshot. In crates/market_data/src/coinbase.rs, track `sequence_num` in `handle_text` for each message of the connection, including the `heartbeats` and `subscriptions` messages that line 306 drops, because the value is a connection counter. In `handle_order_book` in crates/market_data/src/lighter.rs, require `begin_nonce` to be equal to the last `nonce` of the market. In crates/market_data/src/kraken/mod.rs, add a deadline to the unsynced state at line 334 and exit when no snapshot arrives after the subscribe request.

**Verification.** Two verifiers examined the weakness and confirmed each code fact; one decoded the checked-in Lighter fixture again and confirmed that `beginNonce` continues the sequence of the row before on all book rows. The two verifiers changed the severity from medium to low, described the weakness as a fault-tolerance gap and not an attack path, and narrowed the Kraken part to the missing time limit.

<a id="rec-20"></a>
### REC-20 · Low · KURU2 recorder publishes the fill of an order that is not in its book without the order ID, and the strategy process then does not record the fill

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

**Related entries.** [CHN-02](04-chain.md#chn-02), [CHN-10](04-chain.md#chn-10), [CHN-39](04-chain.md#chn-39), [REC-01](#rec-01)

<a id="rec-21"></a>
### REC-21 · Low · RPC and ClickHouse answers have no size limit, so a malicious endpoint can use all recorder memory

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

**Related entries.** [CHN-12](04-chain.md#chn-12), [CHN-18](04-chain.md#chn-18)

<a id="rec-22"></a>
### REC-22 · Low · Recorders and data tools load .env from the working directory or a parent directory, and accept generic and clear-text endpoint settings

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

**Related entries.** [CHN-17](04-chain.md#chn-17), [CHN-19](04-chain.md#chn-19)

<a id="rec-23"></a>
### REC-23 · Low · The OKX recorder does not check prevSeqId or checksum, and no later book image corrects the book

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

<a id="rec-24"></a>
### REC-24 · Low · The Perpl recorder does not compare its live book with the chain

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

**Related entries.** [REC-14](#rec-14), [REC-41](#rec-41)

<a id="rec-25"></a>
### REC-25 · Low · The locked dbn metadata decoder lets the Databento gateway peer multiply recorder memory, and the recorder puts no time limit on `client.start()`

- Severity: Low. Status: Verified. Category: denial-of-service.
- Components: Databento recorder (crates/market_data/src/databento.rs); dbn 0.69.0 metadata decoder (locked dependency); databento 0.61.0 live client (locked dependency); recorder systemd unit (src/algo_trading/deployment/services.py)
- Locations: `crates/market_data/src/databento.rs:190`, `crates/market_data/src/databento.rs:240`, `src/algo_trading/deployment/services.py:403`, `Cargo.lock:690`, `Cargo.lock:674`, `Cargo.toml:53`

The recorder calls `client.start()` before its `tokio::select!` loop, with no time limit and no poll of the shutdown signal. In the locked dbn 0.69.0 crate, the metadata decoder accepts a metadata length up to 4 GiB and a 1-byte symbol length from the peer, so a peer that sends N bytes of metadata causes a short memory peak of approximately 25 x N to 57 x N in the recorder. The recorder unit has no `MemoryMax`, and the recorder shares the host with NATS and the strategy processes.

**Impact.** The memory of the host can become full during each session. The kernel then stops a process, most probably the recorder, which systemd starts again after 5 s. A stop of a strategy process is possible but not sure; such a process cannot cancel its orders. The peer can also hold the recorder in `start` with no data and no error for an unlimited time. The same attacker can already stop the Databento feed when it closes the connection. Secondary paths without a multiplier: the symbol map gets one entry for each symbol mapping record with no limit (crates/market_data/src/databento.rs:240), and the client reads the three authentication lines with no length limit.

**Evidence.**

- `crates/market_data/src/databento.rs:190`: `.start()` The call is at lines 189-192, before the `tokio::select!` loop at line 211. It has no time limit and does not poll the shutdown signal.
- `src/algo_trading/deployment/services.py:403`: `"Restart=always",` `recorder_unit` (lines 376-415) writes no `MemoryMax` line. The only `MemoryMax` in the deployment code is in the Live Viewer unit (line 458).

**Recommendation.** In `App::run_loop` (crates/market_data/src/databento.rs:189), put `client.start()` in a `tokio::time::timeout` and in a `tokio::select!` with the shutdown signal. Add a `MemoryMax` line to `recorder_unit` in src/algo_trading/deployment/services.py, as the Live Viewer unit has, so that the kernel stops only the recorder. Before `symbol_map.on_record` (databento.rs:240), accept only the mappings of recorded instruments and stop with an error when the map is larger than the subscription. Ask the dbn maintainers for a maximum on the metadata length and on the symbol length. Use an encrypted and authenticated path to the gateway when the vendor supplies one.

**Verification.** One verifier examined the weakness and confirmed it at severity low from the recorder code and the locked crate sources. The verifier corrected these points: a symbol length of 0 gives no multiplier (1 is the minimum), the attacker must send the full N bytes, the peak is short for each session, and two of the cited Cargo.lock checksum lines belong to other crates. The writer of this entry checked the repository lines only; the crate sources are not in the repository.

**Related entries.** [DEP-20](09-deploy.md#dep-20), [REC-04](#rec-04), [REC-12](#rec-12), [REC-17](#rec-17), [REC-29](#rec-29)

<a id="rec-26"></a>
### REC-26 · Low · The rotating writer takes the segment window from the row timestamp with no check against the local clock, and Databento rows carry the vendor timestamp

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

**Related entries.** [REC-30](#rec-30)

<a id="rec-27"></a>
### REC-27 · Low · The websocket helper has no handshake or idle time limit and no TCP keepalive, and some recorders have no silence limit

- Severity: Low. Status: Verified. Category: denial-of-service.
- Components: Shared websocket helper `connect_websocket` (crates/market_data/src/recorder_websocket.rs); Binance, Coinbase, Hyperliquid, and Lighter recorder loops
- Locations: `crates/market_data/src/recorder_websocket.rs:183`, `crates/market_data/src/recorder_websocket.rs:175`, `crates/market_data/src/binance/mod.rs:271`, `crates/market_data/src/coinbase.rs:176`, `crates/market_data/src/hyperliquid.rs:159`, `crates/market_data/src/lighter.rs:172`, `crates/market_data/src/recorder_common.rs:19`, `crates/market_data/src/kraken/mod.rs:133`

`connect_websocket` puts no time limit on the TLS handshake and the websocket handshake and sets no TCP keepalive, and the Binance, Coinbase, Hyperliquid, and Lighter recorder loops have no silence limit. When a party on the network path drops the packets of a venue connection without a FIN or RST, the recorder process stays alive after the attack stops, so `Restart=always` does not act, and the venue stream messages are missing from the archive and the live stream until an operator restarts the unit. For a recorder that publishes no minute book image (Coinbase, Hyperliquid, Lighter, and Binance with the partial stream) the strategy marks the feed stale after 30 s, cancels its orders, and does not trade; the Binance recorder with the diff stream and the Bybit recorder continue to publish minute book images from the stopped book, which is a different weakness with a higher severity.

**Impact.** The archive of each instrument of that recorder has a gap until an operator restarts the unit, and a live-only venue cannot fill the gap. A strategy that reads a feed with no minute book image stays held and does not trade. The open segment gets the name of its full window, so the name shows more coverage than the data has. During a stalled handshake the recorder does not read SIGINT, so systemd kills it after `TimeoutStopSec=60` (src/algo_trading/deployment/services.py:406).

**Evidence.**

- `crates/market_data/src/recorder_websocket.rs:183`: `let (ws, _) = client_async_tls_with_config(request, stream, Some(config), None).await?;` The TLS handshake and the websocket handshake have no time limit. Line 175 sets `set_nodelay(true)` only. The function sets no keepalive and no TCP_USER_TIMEOUT.
- `crates/market_data/src/kraken/mod.rs:133`: `if last_message.elapsed() > SILENCE_LIMIT {` The Kraken loop has a 15 s silence limit. The `select!` loops of Binance (binance/mod.rs:246-293), Coinbase (coinbase.rs:157-197), Hyperliquid (hyperliquid.rs:140-180), and Lighter (lighter.rs:153-198) have no such arm.

**Recommendation.** In `connect_websocket` (crates/market_data/src/recorder_websocket.rs), put `tokio::time::timeout` around `TcpStream::connect` and `client_async_tls_with_config`, as the HelloTrade recorder does with 15 s. Set TCP keepalive with short probes or `TCP_USER_TIMEOUT` on the socket. Add one shared silence limit to the `run_loop` of each recorder, as `SILENCE_LIMIT` in crates/market_data/src/kraken/mod.rs does, so that the recorder exits with an error and the service manager restarts it. For the Coinbase recorder, measure the heartbeats that it subscribes to (crates/market_data/src/coinbase.rs:306).

**Verification.** One verifier examined the weakness and confirmed all quoted lines, the missing limits, and the severity low. The verifier corrected one point: the kernel ends an unanswered TCP connect after approximately two minutes, so only the TLS and websocket handshakes can stall with no limit. The writer of this entry confirmed in the code that the Lighter loop sends pings but has no silence check, and that the Binance diff-stream and Bybit recorders do not go silent on the live stream, because their minute book image timers continue (crates/market_data/src/binance/mod.rs:250, crates/market_data/src/bybit/mod.rs:169).

**Related entries.** [REC-03](#rec-03), [REC-18](#rec-18)

<a id="rec-28"></a>
### REC-28 · Low · Venue text goes into error logs without a size limit and without an escape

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

<a id="rec-29"></a>
### REC-29 · Low · Venue websocket messages, REST replies, and writer queues have no byte limit, and recorder units have no memory limit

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

**Related entries.** [DEP-20](09-deploy.md#dep-20), [REC-12](#rec-12), [REC-25](#rec-25)

<a id="rec-30"></a>
### REC-30 · Low · A late row for a closed window makes the rotating writer open a second file for that window; the rename fails and the recorder exits

- Severity: Low. Status: Verified. Category: denial-of-service.
- Components: RotatingAvroWriter (crates/market_data/src/rotating_writer.rs); finalize_to (crates/market_data/src/avro_files.rs); Run loops of the websocket recorders; Databento recorder (crates/market_data/src/databento.rs)
- Locations: `crates/market_data/src/rotating_writer.rs:196`, `crates/market_data/src/rotating_writer.rs:108`, `crates/market_data/src/rotating_writer.rs:145`, `crates/market_data/src/rotating_writer.rs:157`, `crates/market_data/src/avro_files.rs:201`, `crates/market_data/src/binance/mod.rs:248`, `crates/market_data/src/binance/mod.rs:275`, `crates/market_data/src/databento.rs:499`

After `close_expired` closes a segment, `RotatingAvroWriter` keeps no record of the closed window. A row with a timestamp before the window end then opens a second file for the same window, the later rename to the finalized name fails in `finalize_to`, and the recorder exits. Normal timing at a window end can cause this, and a venue, a data vendor, or an attacker on the network path can cause it on purpose; for Databento one record with a vendor `ts_recv` before the window end is sufficient, because rotation uses the local clock.

**Impact.** The recorder unit exits and the service manager starts it again. All recorded instruments of that unit lose data for the restart time, and Strategies that read these Feeds get no updates and must seed the books again. After the restart, the archive can hold two segments that overlap for one window. No funds, keys, or risk limits are affected. The frequency in production is an estimate, because no party ran the code.

**Evidence.**

- `crates/market_data/src/rotating_writer.rs:202`: `live_segment_start_for(` With no open segment, `segment_start_for` computes the window from the row timestamp only, so a late row selects the window that is already closed and finalized.
- `crates/market_data/src/avro_files.rs:203`: `"refusing to rename {} to existing {}",` The second file for the window cannot get the finalized name. The error goes to the run loop and the process exits.

**Recommendation.** Keep the end time of the last closed segment in `RotatingAvroWriter`. In `segment_start_for`, when no segment is open and the row timestamp is before that end, use that end time as the input of `live_segment_start_for` so the row goes to the next window. For Databento, select the window with the local receive time or apply the same clamp in `MarketRuntime::append_event`. Add a test in crates/market_data/src/rotating_writer.rs that calls `close_expired(W)` and then `append(W - 1)`.

**Verification.** One verifier examined the weakness, traced the sequence through the writer, the background writer thread, and the Binance and Databento run loops, and confirmed it at severity low with no corrections. The verifier did not run the code, so the frequency is not measured.

**Related entries.** [REC-26](#rec-26)

<a id="rec-31"></a>
### REC-31 · Low · After a restart the Binance recorder publishes trades before it has a book and sends no book-lost marker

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

**Related entries.** [REC-40](#rec-40)

<a id="rec-32"></a>
### REC-32 · Low · Diagnostic keys from caller-chosen values grow with no limit and go to the log, the spool, and Postgres

- Severity: Low. Status: Verified. Category: denial-of-service.
- Components: SummarizedDiagnostics (crates/market_data/src/diagnostics.rs); Perpl recorder (crates/market_data/src/perpl/normalize_events.rs); Diagnostic spool ingestion (src/algo_trading/market_data/metadata_db.py)
- Locations: `crates/market_data/src/diagnostics.rs:79`, `crates/market_data/src/diagnostics.rs:37`, `crates/market_data/src/perpl/normalize_events.rs:277`, `crates/market_data/src/perpl/normalize_events.rs:60`, `crates/market_data/src/perpl/decode.rs:11`, `crates/market_data/src/diagnostics.rs:266`, `src/algo_trading/market_data/metadata_db.py:233`, `src/algo_trading/market_data/metadata_db.py:154`

The Perpl recorder reads the market ID of an order request from a caller-chosen word and records each ID that it does not record as a diagnostic key. SummarizedDiagnostics keeps each key in seen_keys and never removes one, and each new key writes one line to stderr, one object to the diagnostic spool, and one row to the Postgres table market_data_diagnostics. A market participant who pays gas for requests with many different market IDs makes the recorder memory, the journal, and that table grow, but each key is small and costs one on-chain request.

**Impact.** The recorder memory grows by one u64 key for each new market ID. The journal gets one line for each new key, and a journal rate limit can then drop other lines of the unit. The table market_data_diagnostics gets one row for each key and flush interval, which uses storage of the segment index database.

**Evidence.**

- `crates/market_data/src/diagnostics.rs:79`: `let first_seen_key = self.seen_keys.insert(key.clone());` record_at adds each key to seen_keys. flush_at clears only pending (line 138), and no code removes a key from seen_keys.
- `crates/market_data/src/perpl/decode.rs:11`: `perp_id: caller_word_to_u64(&words[0])?,` The market ID comes from a caller-chosen word. normalize_event records it as an unconfigured market at crates/market_data/src/perpl/normalize_events.rs:277 to 279, and the log filter has no market filter (crates/market_data/src/perpl/venue.rs:297 to 302).

**Recommendation.** In SummarizedDiagnostics::record_at (crates/market_data/src/diagnostics.rs:71), limit the number of different keys in seen_keys and in pending, for example to 1,024, and count all other keys under one overflow key. In record_unconfigured_market (crates/market_data/src/perpl/normalize_events.rs:50), limit the rate of the first-seen log line.

**Verification.** One verifier examined the weakness and confirmed each quote, the missing key limit, and the path to the log, the spool, and Postgres, with severity low and no corrections. A second reviewer reported the same unlimited key set and log line with no verdict; the code supports it. The claim that a refused request emits a log comes from a code comment only.

<a id="rec-33"></a>
### REC-33 · Low · KURU2 recorder overstates the size of orders that use minSizeAfterBlock, and a failed getL2Book comparison only writes a log line

- Severity: Low. Status: Verified. Category: trust-in-external-data.
- Components: crates/market_data/src/kuru2/book.rs (Kuru2Book::apply_book); crates/market_data/src/kuru2/venue.rs (Kuru2Venue::verify)
- Locations: `crates/market_data/src/kuru2/book.rs:198`, `crates/market_data/src/kuru2/book.rs:222`, `crates/market_data/src/kuru2/book.rs:206`, `crates/market_data/src/kuru2/venue.rs:269`, `crates/market_data/src/kuru2/venue.rs:283`, `crates/market_data/src/kuru2/venue.rs:261`, `docs/venues/market-data/kuru2.md:173`

`Kuru2Book::apply_book` inserts an order that uses `minSizeAfterBlock` with its full record size and never applies the cap that, as the code comment says, the contract applies later without an event. `Kuru2Venue::verify` compares the top levels with `getL2Book` once in each window, but on a difference it only prints a line and returns `Ok(())`, so the live stream stays valid with the overstated depth. The contract is not in the repository, so the cap rule comes from the repository comments and documentation only.

**Impact.** Signals that read depth or book imbalance on KURU2 take depth that the venue does not show, and a Feed receives no status that the book is wrong. The participant cannot forge a price or a trade with this weakness.

**Evidence.**

- `crates/market_data/src/kuru2/book.rs:201`: `// book keeps the full size, so depth can overstate it.` The comment at lines 199 to 201 states the limit. Line 222 inserts `size_raw: record.size`. The warning at line 202 occurs one time for each market in each process run, because line 206 sets an in-memory flag.
- `crates/market_data/src/kuru2/venue.rs:269`: `if local != chain {` The branch only calls `eprintln!` (lines 270 to 274) and the function ends with `Ok(())` at line 283. Line 261 skips the check for blocks older than the age limit.

**Recommendation.** As the first step, count the differences in `Kuru2Venue::verify` (crates/market_data/src/kuru2/venue.rs:269), export the count, and publish a status on the live stream that makes the Feed invalid, or send an alarm. Then model the cap: apply `min_size_after_block` to the order size at block boundaries in `Kuru2Book`. Write the warning at crates/market_data/src/kuru2/book.rs:202 for each order of this type, with a rate limit.

**Verification.** Two verifiers examined the weakness and confirmed the code facts; neither can confirm the cap rule of the contract or that the hidden size cannot trade, because the contract is not in the repository. One verifier kept medium and one assigned low; this entry uses low because a normal order gives the same depth at fill risk and a fill corrects the size. The verifiers added the fill mitigation and the fact that the warning flag is in memory only.

<a id="rec-34"></a>
### REC-34 · Low · On-chain recorders read the token symbol at each start with no length limit and no check against the earlier name

- Severity: Low. Status: Verified. Category: denial-of-service.
- Components: On-chain market definition resolver (crates/venues/src/evm/market_definition.rs); On-chain recorders (KURU2, KURU, UNIV3, UNIV4, Crystal); Live stream publisher (crates/market_data/src/live_publish.rs); Segment spool ingestion (src/algo_trading/market_data/metadata_db.py)
- Locations: `crates/venues/src/evm/market_definition.rs:138`, `crates/venues/src/evm/market_definition.rs:123`, `crates/venues/src/evm/market_definition.rs:78`, `crates/venues/src/kuru2/definition.rs:127`, `crates/venues/src/clmm.rs:87`, `crates/market_data/src/kuru2/archive.rs:181`, `crates/market_data/src/live_publish.rs:308`, `src/algo_trading/market_data/metadata_db.py:700`

At each start, an on-chain recorder reads `symbol()` of each token and makes the instrument ID from it. `symbol_part` sets no maximum length, and no code compares the new name with the name in the earlier segments. A token owner who changes the symbol can stop the recorder start with a name collision (`ensure_distinct_names` fails for all markets of the recorder), can make the live stream subject too long for the NATS server, or can make a segment index row that Postgres refuses, which blocks spool ingestion for the host.

**Impact.** The impact is availability only. A name collision stops recording and the live stream for each market of the recorder until an operator removes the entry. A very long name makes the live stream lose envelopes, or stops segment registration and upload for the host until an operator removes the spool event. A plain symbol change also changes the instrument ID, so consumers of the old subject get no more data. There is no direct fund loss.

**Evidence.**

- `crates/venues/src/evm/market_definition.rs:141`: `.filter(char::is_ascii_alphanumeric)` `symbol_part` filters the characters and refuses only an empty result. It sets no maximum length.
- `crates/market_data/src/kuru2/archive.rs:181`: `ensure_distinct_names(` One name collision returns an error for the full `resolve_markets` call, so all markets of the recorder stop.

**Recommendation.** Set a maximum length for a symbol part (for example 32 characters) in `symbol_part` in crates/venues/src/evm/market_definition.rs. At recorder start, compare the resolved instrument ID with the name in the newest segment header of the market directory, and refuse only that market when the name is different. Make `resolve_markets` drop only the market that collides or does not resolve. In `ingest_segment_spool`, isolate an event that fails (one transaction for each event, or a quarantine directory) so that one row cannot block the queue.

**Verification.** One verifier examined the weakness and confirmed all code facts and the severity low, with no corrections. The limits of the NATS control line and of the Postgres index row are behavior of external software, and no party ran these services.

**Related entries.** [REC-15](#rec-15)

<a id="rec-35"></a>
### REC-35 · Low · One log that a venue decoder refuses stops the on-chain recorder for all markets of the venue, and each restart reads the same log again

- Severity: Low. Status: Verified. Category: denial-of-service.
- Components: crates/market_data/src/onchain/engine.rs (Engine::apply); crates/market_data/src/clmm/venue.rs (PoolVenue::apply_block); crates/market_data/src/univ3/events.rs; crates/market_data/src/kuru2/venue.rs; crates/market_data/src/perpl/decode.rs; crates/market_data/src/perpl/venue.rs
- Locations: `crates/market_data/src/onchain/engine.rs:650`, `crates/market_data/src/clmm/venue.rs:309`, `crates/market_data/src/univ3/events.rs:145`, `crates/market_data/src/clmm/abi.rs:27`, `crates/market_data/src/kuru2/venue.rs:216`, `crates/market_data/src/perpl/venue.rs:407`, `crates/market_data/src/perpl/decode.rs:156`, `crates/market_data/src/perpl/mod.rs:309`

Each venue `apply_block` returns an error when one log does not decode, and `Engine::apply` returns that error, so the recorder process stops for all markets of the venue. The service manager restarts the recorder, the recorder resumes from a block before the failed block, and the same log stops it again until an operator removes the market or changes the code. The confirmed trigger is a UNIV3 Swap amount outside int128, which needs a recorded pool of a token with a raw supply of 2^127 or more; the Perpl decoder has the same strict behavior for fields wider than u64 in `UnableToCancelOrder`, `OrderPostFailed`, and `OrderChanged`, but the repository does not show that a market participant controls those fields.

**Impact.** The recorder of the venue stops for all recorded instruments, not only for the market with the log. The live stream of the venue goes silent, and consumers hold their feed invalid until an operator removes the market or deploys a code change. No funds, keys, or recorded data are at risk.

**Evidence.**

- `crates/market_data/src/univ3/events.rs:145`: `amount0: signed(word(0)?, 128)?,` The UNIV3 Swap event has int256 amounts. The helper `signed` at crates/market_data/src/clmm/abi.rs:27 returns an error for a value outside int128.
- `crates/market_data/src/clmm/venue.rs:309`: `let Some(event) = P::decode(log)? else {` The loop covers the logs of all pools of the venue, so one decode error ends `apply_block` for all pools. `Engine::apply` returns the error at crates/market_data/src/onchain/engine.rs:650. The KURU2 and Perpl venues have the same structure at crates/market_data/src/kuru2/venue.rs:216 and crates/market_data/src/perpl/venue.rs:407.

**Recommendation.** Isolate the failure to one market. In `PoolVenue::apply_block` (crates/market_data/src/clmm/venue.rs:309), the KURU2 `apply_block` (crates/market_data/src/kuru2/venue.rs:216), and the Perpl `apply_block` (crates/market_data/src/perpl/venue.rs:407), catch the decode error, write an alarm with the block number and log index, stop publication for that market only, and continue the other markets. Decode the UNIV3 Swap amounts as 256-bit integers in crates/market_data/src/univ3/events.rs:145 and convert them for the trade. In crates/market_data/src/perpl/decode.rs, use the saturating `caller_word_to_u64` for the diagnostic fields of `OrderPostFailed` and `UnableToCancelOrder` (lines 149, 155, and 156), which the book does not use. Ask the Perpl exchange team which logs copy caller-chosen values.

**Verification.** One verifier confirmed the UNIV3 path and the fail-all structure at severity low, and added that UNIV4 shares the same `apply_block` and that the proposed channel calls the same function. Two verifiers examined the Perpl path and found the recorder side correct, but they could not confirm from the repository that a market participant controls a wide value in the decoded logs; they set that path to low as a hardening gap, and to medium only if the exchange contract confirms the echo of a caller value. One member has no verdict; the code supports its statement of the same structure.

**Related entries.** [REC-43](#rec-43)

<a id="rec-36"></a>
### REC-36 · Low · Order-keyed recorders scan all resting orders for each record and write all orders and bands in each snapshot, with no limit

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

**Related entries.** [BUS-13](01-bus.md#bus-13)

<a id="rec-37"></a>
### REC-37 · Low · Perpl checkpoint and archive files have no integrity check, and temporary files have fixed names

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

**Related entries.** [DAT-21](08-data-files.md#dat-21)

<a id="rec-38"></a>
### REC-38 · Low · The Binance snapshot fetcher has no request budget and does not obey Retry-After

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

<a id="rec-39"></a>
### REC-39 · Low · The Lighter recorder can publish a level update as a full book snapshot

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

<a id="rec-40"></a>
### REC-40 · Low · The OKX recorder drops the subscribe venue snapshot when its venue time is older than the start lookback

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

**Related entries.** [REC-31](#rec-31)

<a id="rec-41"></a>
### REC-41 · Low · The Perpl recorder does not bind its two forced-removal rules to the account and the order of the context log

- Severity: Low. Status: Verified. Category: trust-in-external-data.
- Components: Perpl recorder: event normalizer (crates/market_data/src/perpl/normalize_events.rs); Perpl recorder: order context (crates/market_data/src/perpl/types.rs); Perpl recorder: book (crates/market_data/src/perpl/book.rs)
- Locations: `crates/market_data/src/perpl/normalize_events.rs:90`, `crates/market_data/src/perpl/types.rs:171`, `crates/market_data/src/perpl/types.rs:180`, `crates/market_data/src/perpl/normalize_events.rs:188`, `crates/market_data/src/perpl/normalize_events.rs:141`, `crates/market_data/src/perpl/book.rs:453`, `crates/market_data/src/onchain/mod.rs:249`

A ClearingRemainingOrderLockBeyondBalance log sets a flag for the full order request, and the flag then forces the removal of each later maker order that the request fills, with no comparison of the account or the order. The PositionClosed rule compares only the order type and a distance of 1 or 2 log indexes, not the account. If the exchange emits such a sequence, the recorder removes a real resting order from the live stream, the book snapshots, and the archived segments, drops its later fills and Change requests with no diagnostic, and the Perpl venue has no comparison with the chain in follow mode.

**Impact.** The error is limited to one order for each event. The published Perpl book and the archived segments lose a real order, so a strategy that prices from the Perpl book, and replay and strategy simulation, can use a wrong best price or a wrong depth. The error ends when the real order leaves the chain, or for the live book when the recorder restarts and walks the chain; segments that are already written stay wrong. Fills and position of a strategy come from order entry, so position accounting stays correct.

**Evidence.**

- `crates/market_data/src/perpl/normalize_events.rs:90`: `context.clearing_remaining_order = true;` The normalizer sets a flag for the request context. It does not store the account or the order of the clearing log. Only a new OrderRequest, OrderBatchCompleted, a new transaction, or a new block replaces the context.
- `crates/market_data/src/perpl/types.rs:171`: `if self.clearing_remaining_order {` maker_fill_forces_removal returns true on the next line for each later maker fill in the request. The function gets only the log index and the order type. The PositionClosed rule at lines 174 to 181 also does not compare accounts.

**Recommendation.** In `EventNormalizer::update_order_context`, store the perpetual, the account, and the order of the ClearingRemainingOrderLockBeyondBalance log in `PendingOrderContext` in place of the `clearing_remaining_order` flag. In `PendingOrderContext::maker_fill_forces_removal`, force the removal only for the maker fill of that order, then clear the stored value. Store the account of the PositionClosed log with `position_closed_at_log_index` and compare it with the account of the maker order. Add tests with two makers in one request after each context log. Give PerplVenue a `verify` that compares the book with the chain in follow mode and reports a difference without a stop of the recording, as the Kuru2 and Crystal venues have. Write a diagnostic when a maker fill (`PerplMarketState::fill`, crates/market_data/src/perpl/book.rs:452) or a Change request (crates/market_data/src/perpl/normalize_events.rs:138) names an order that the book does not hold.

**Verification.** Three verifiers examined the weakness. All three confirmed the code property and its consequences; two gave the verdict confirmed with changes and one gave unverifiable, because the repository does not contain the exchange contract and the recorded segments show no instance of the trigger. All three corrected the severity from medium to low and changed the statement from a demonstrated attack to a robustness gap; the severity can go to medium if the contract or a recorded segment shows a maker fill of a different order after a ClearingRemainingOrderLockBeyondBalance log in one request.

**Related entries.** [REC-14](#rec-14), [REC-24](#rec-24)

<a id="rec-42"></a>
### REC-42 · Low · The on-chain recorder core does not split an eth_getLogs range that the provider refuses, so each restart fails at the same range

- Severity: Low. Status: Verified. Category: denial-of-service.
- Components: Engine::record_to (crates/market_data/src/onchain/engine.rs); RpcLogSource::logs (crates/market_data/src/onchain/source.rs); EvmRpcClient retry policy (crates/market_data/src/evm_rpc.rs)
- Locations: `crates/market_data/src/onchain/engine.rs:481`, `crates/market_data/src/onchain/engine.rs:473`, `crates/market_data/src/onchain/source.rs:143`, `crates/market_data/src/onchain/source.rs:54`, `crates/market_data/src/evm_rpc.rs:33`, `crates/market_data/src/onchain/run.rs:89`, `crates/market_data/src/onchain/run.rs:239`, `docs/architecture/recording.md:213`

During catch-up, `record_to` requests logs in batches of `BATCH_BLOCKS` blocks (default 100) and sends one `eth_getLogs` for each filter over the full batch range. The RPC client retries only HTTP 429, 5xx, and transport faults, and no caller splits a range that the provider refuses with a 4xx status or a JSON-RPC error. A market participant who pays the gas for a burst of logs in the open window can thus make each restart of the recorder fail at the same range until an operator sets a smaller `BATCH_BLOCKS`.

**Impact.** The recorder of the venue cannot start until an operator sets a smaller `BATCH_BLOCKS`. No update of that venue reaches the live stream or the archive in that time. Strategies lose the Feed and cancel their orders, which is a safe failure.

**Evidence.**

- `crates/market_data/src/onchain/engine.rs:481`: `let mut blocks = group_by_block(source.logs(&filters, from, to).await?);` An error from the full batch range ends `record_to`. No code makes the range smaller.
- `crates/market_data/src/evm_rpc.rs:34`: `status.as_u16() == 429 || status.is_server_error()` The client retries only these statuses. The comment at lines 30-32 says the caller handles a JSON-RPC error such as `block range too large`, but no caller does.

**Recommendation.** In `RpcLogSource::logs` (crates/market_data/src/onchain/source.rs), when `eth_getLogs` fails with a JSON-RPC error or a 4xx status for a range of more than one block, divide the range in two and try again, down to one block. Write a log line for each split. Keep the fatal error only for a range of one block.

**Verification.** One verifier examined the weakness, confirmed the code path and the absence of range splitting, and confirmed severity low with no corrections. The provider limit on reply size and the gas cost of the necessary logs are outside the repository and are not confirmed.

<a id="rec-43"></a>
### REC-43 · Low · UNIV3 and UNIV4 recorder panics when a recorded pool is at the minimum tick, and the panic repeats at each restart

- Severity: Low. Status: Verified. Category: denial-of-service.
- Components: crates/market_data/src/clmm/pool.rs (PoolState::liquidity_by_tick); crates/market_data/src/clmm/book.rs (PoolBook::draw); crates/market_data/src/clmm/venue.rs
- Locations: `crates/market_data/src/clmm/pool.rs:96`, `crates/market_data/src/clmm/book.rs:198`, `crates/market_data/src/clmm/pool.rs:78`, `crates/market_data/src/clmm/venue.rs:322`, `crates/market_data/src/clmm/venue.rs:287`, `crates/market_data/src/onchain/engine.rs:650`, `crates/venues/src/univ4/mod.rs:32`

When a Swap event puts a recorded pool at tick -887272, `PoolBook::draw` sets `from` equal to the pool tick, and `PoolState::liquidity_by_tick` then calls `BTreeMap::range` with a start larger than its end, which panics for a map that is not empty. The panic stops the one process that records all pools of the venue, and the restart seeds from an archived book snapshot before the swap and applies the same log again. The attack is practical only for a pool with no position near the lowest ticks, and the result is a stopped reference feed.

**Impact.** The recorder stops for all pools that it records, and the live stream and archive of these instruments stop until an operator removes the pool, moves the archive of the pool away, or changes the code. A strategy that reads the feed sees a stale feed and cancels its orders. If the chain state of the pool stays at the minimum tick, `PoolBook::new` in `seed` (crates/market_data/src/clmm/venue.rs:287) panics and the recorder cannot start.

**Evidence.**

- `crates/market_data/src/clmm/book.rs:198`: `let from = (center - DEPTH_TICKS).max(MIN_TICK);` For a pool tick equal to `MIN_TICK` (-887_272, crates/venues/src/univ4/mod.rs:32), `from` is equal to the pool tick. The check at crates/market_data/src/clmm/pool.rs:78 passes for this value.
- `crates/market_data/src/clmm/pool.rs:96`: `let mut nets = self.net.range(from + 1..=self.tick).rev().peekable();` The range start is one more than the range end. `BTreeMap::range` panics for such a range when the map is not empty. The `Result` return type does not catch the panic.

**Recommendation.** In `PoolState::liquidity_by_tick` (crates/market_data/src/clmm/pool.rs:96), skip the downward range when `from` is equal to `self.tick`, or use a half-open range that cannot have a start larger than its end. Add tests with the pool at `MIN_TICK` and at `MAX_TICK - 1`. Return an error and do not panic on chain data, and when one pool fails in `apply_block`, hold that pool and continue to record the other pools.

**Verification.** Two verifiers traced the path from the Swap log to the panic and confirmed it from the code; no verifier ran the code, so the panic relies on the documented behavior of the standard library. One verifier kept medium and one assigned low because the precondition on the pool is strong and the impact is a stopped reference feed; this entry uses low, and it includes the added case of the panic at seed.

**Related entries.** [REC-35](#rec-35)

<a id="rec-44"></a>
### REC-44 · Info · The ClickHouse client does not escape the backslash in SQL string literals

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

<a id="rec-45"></a>
### REC-45 · Info · UNIV4 selects the pool of a log by the pool ID topic only and does not compare the log address with the pool manager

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

<a id="rec-46"></a>
### REC-46 · Info · Venue book fields are accepted without a presence check or a range check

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

<a id="rec-47"></a>
### REC-47 · Info · The KURU1 recorder removes a full maker level after a trade, because the trade price and the order price use different floating-point conversions

- Severity: Info. Status: Verified. Category: memory-numeric-safety.
- Components: KURU1 recorder (crates/market_data/src/kuru)
- Locations: `crates/market_data/src/kuru/market.rs:96`, `crates/market_data/src/kuru/market.rs:46`, `crates/market_data/src/kuru/normalize.rs:396`, `crates/market_data/src/kuru/decode.rs:109`, `crates/market_data/src/kuru/decode.rs:127`, `crates/market_data/src/kuru/decode.rs:183`, `crates/market_data/src/kuru/venue.rs:247`, `crates/feed/src/lib.rs:1120`

The KURU1 recorder converts an order price with one f64 division by the price precision, but it converts a trade price from an integer at scale 10^18 that rounds above 2^53. The two results can differ by one unit in the last place, and the strict crossing rule then removes each order at the maker level before the recorder applies the trade. Book snapshots from a KURU1 backfill of a high-priced market lose resting orders, so replay, signal sampling, and strategy simulation on that market start from a book with missing depth.

**Impact.** Book snapshots of a high-priced KURU1 market lose the remaining size of the maker order and the other orders of its level. Replay seeds its book from these snapshots. The live book of the recorder has the same error. Replay of the incremental rows stays exact.

**Evidence.**

- `crates/market_data/src/kuru/market.rs:96`: `price: scaled_biguint_to_f64(price_raw, &price_scale)?,` The trade price uses a conversion at scale 10^18. The order price at line 46 uses price_raw_to_f64 with the price precision.
- `crates/market_data/src/kuru/decode.rs:109`: `let count = remove_orders_crossed_by(&mut ArchiveOrders { orders, params }, evidence);` The recorder removes snapshot orders that the trade price crosses. The bound in crates/feed/src/lib.rs:1120 is strict, so a difference of one unit removes the maker level.

**Recommendation.** In KuruIncrementalAction::crossing_evidence (crates/market_data/src/kuru/normalize.rs:396), use the resting price of the maker order as the evidence for a trade. As an alternative, convert the raw trade price to the price_precision scale as an integer and then call price_raw_to_f64. Run the affected backfills again if the archived snapshots of high-priced KURU1 markets are in use.

**Verification.** One verifier examined the weakness and confirmed the two conversions, the strict crossing rule, and the order of removal before the trade, with a standalone check of the arithmetic. The verifier made no correction, but the repository does not show that the trade price in the event is exactly the maker order price at scale 10^18.
