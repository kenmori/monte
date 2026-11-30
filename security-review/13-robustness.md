# Panics, numeric safety, and resource limits

This file has the findings with the prefix `ROB` of the security review of commit `471d225f`. [README.md](README.md) has the summary, the method, and the meaning of each field.

| ID | Severity | Status | Finding |
| --- | --- | --- | --- |
| [ROB-01](#rob-01) | Medium | Verified | A wake that lands during a take leaves the wake fd readable with the flag clear, and the default live loop then reads no market data |
| [ROB-02](#rob-02) | Low | Verified | The venue keeps every order of the session and copies the full state for each receipt |
| [ROB-03](#rob-03) | Low | Verified | An order-by-order Feed has no limit on levels or orders, and the work for one update grows with the number of orders at the level |
| [ROB-04](#rob-04) | Low | Verified | NatsClient allocates a payload buffer of the size in the MSG line without a limit |
| [ROB-05](#rob-05) | Info | Verified | Reject fingerprints in SubmitRejectPolicy are removed only when the same fingerprint is examined again |
| [ROB-06](#rob-06) | Info | Verified | Release binaries have no integer overflow checks because the workspace manifest sets no release profile |
| [ROB-07](#rob-07) | Info | Verified | The live post-trade CSV writer keeps a display ID entry for each order for the life of the strategy process |
| [ROB-08](#rob-08) | Info | Verified | The order manager keeps each Filled order for the life of the strategy process |
| [ROB-09](#rob-09) | Info | Verified | merge_duplicate_prices adds two order counts without an overflow check |
| [ROB-10](#rob-10) | Info | Verified | A Binance hot-add can make the recorder exit because the SUBSCRIBE reply is not a combined-stream envelope |

<a id="rob-01"></a>
### ROB-01 · Medium · A wake that lands during a take leaves the wake fd readable with the flag clear, and the default live loop then reads no market data

- Severity: Medium. Status: Verified. Category: denial-of-service.
- Components: crates/execution live_wake (LiveWake), with the live loop in crates/runtime and NatsClient::wait_readable_or
- Locations: `crates/execution/src/live_wake.rs:107`, `crates/execution/src/live_wake.rs:117`, `crates/execution/src/live_wake.rs:144`, `crates/execution/src/live_wake.rs:154`, `crates/execution/src/live_wake.rs:160`, `crates/market_data/src/live_consume.rs:216`, `crates/market_data/src/live_consume.rs:225`, `crates/runtime/src/bin/algo_mm_bot.rs:773`

**Attacker.** No attacker is necessary. The trigger is a thread timing race in normal operation. A market participant who causes many fills raises the number of wakes. A local user who loads the CPUs of the venue threads makes the race window longer.

**Preconditions.** The Strategy process runs on Linux without --busy-poll, which is the default. A venue thread calls wake at the time the loop thread runs take.

**Attack path.**

1. Venue thread: LiveWake::wake runs pending.swap(true) and gets false (live_wake.rs:107). It has not yet run libc::write (live_wake.rs:117).
2. Loop thread: drain_venue calls wake.take() (live.rs:442-443). take_with reads the flag as true (live_wake.rs:144), reads the eventfd while its counter is 0 (live_wake.rs:154), and clears the flag (live_wake.rs:160).
3. Venue thread: libc::write sets the eventfd counter to 1. Now the flag is clear and the fd is readable.
4. Each later take returns at live_wake.rs:144-146 and does not read the fd.
5. NatsClient::wait_readable_or returns Readiness::Other when the wake fd is readable, also when the connection has data (live_consume.rs:216-220 and 225-230). next_live_message returns LiveRead::Idle (algo_mm_bot.rs:773 and 782-783). The loop does continue (live.rs:143-150).
6. Timed events run only when no data waits on the connection (live.rs:106-110). Market data waits, so clock ticks, hold_silent_feeds, and deadline cycles do not run.
7. The state ends only when a venue thread calls wake again (for example for a fill), when an operator sends a control command that causes a venue reply, or when a signal stops the process.

**Impact.** The Strategy keeps its resting orders but applies no market data. The stale-feed and silent-feed checks do not run. Quotes stay at old prices until a fill or an operator action. Fills at stale prices cause loss. The loop also uses a full CPU.

**Evidence.**

- `crates/execution/src/live_wake.rs:107`: `` `if self.pending.swap(true, Ordering::AcqRel) {` crates/execution/src/live_wake.rs:117: `libc::write(self.fd.as_raw_fd(), (&raw const one).cast(), 8);` crates/execution/src/live_wake.rs:144-146: `if !self.pending.load(Ordering::Acquire) { return false; }` crates/execution/src/live_wake.rs:154: `libc::read(self.fd.as_raw_fd(), (&raw mut count).cast(), 8);` crates/execution/src/live_wake.rs:160: `self.pending.swap(false, Ordering::AcqRel);` crates/execution/src/live_wake.rs:136-138 (the claim that the race breaks): `Only a wake that sets the flag writes the fd, so none can write between the read and the clear` crates/market_data/src/live_consume.rs:191-192: `When both are ready it answers [`Readiness::Other`], so that work goes first.` crates/market_data/src/live_consume.rs:225-226: `Ok(if fds[1].revents != 0 { Readiness::Other` crates/runtime/src/bin/algo_mm_bot.rs:773: `Readiness::Other | Readiness::Timeout => None,` crates/runtime/src/bin/algo_mm_bot.rs:782-783: `None if wake.is_some_and(LiveWake::is_pending) => LiveRead::VenueWoke, None => LiveRead::Idle,` crates/runtime/src/bin/algo_mm_bot/live.rs:106-108: `let event_runs = live_event_due(runtime.next_timed_event_ns(), now) && match client.has_pending_data() { Ok(waiting) => !waiting,` ``

**Existing mitigations.** With --busy-poll the loop reads only the flag (algo_mm_bot.rs:765). The window between the swap and the write is short when the venue thread is not preempted. The next wake repairs the state. Signals and control commands still work (live.rs:96-101). A test covers a wake that occurs between the read and the clear (live_wake.rs:207-215), but not a write that occurs after the clear.

**Recommendation.** In take, read the eventfd on each call, also when the flag is clear. Alternatively, use the eventfd counter as the only state. In next_live_message, read the connection when wait_readable_or returns Other and no wake is pending. Add a test in which the write of a wake occurs after the take clears the flag.

**Verification.** 2 of 2 verifier checks confirm the weakness. Correction from a verifier: Attack path step 6: timed events still run while no bytes wait on the connection. They stop when the first unread byte arrives, which is almost immediate on an active feed. Attack path step 7 and impact: a fill does not end the state on each venue. On KURU2, maker fills come from market data and not from a venue thread (docs/venues/order-entry/kuru2.md:17 `Maker fills come from the market data, not the venue.`). There, a fill on a stale resting order causes no wake. The Strategy stays in the state and does not see its fills until an operator sends a control command that causes a venue reply, or stops the process. On a venue that reports fills from its own thread, the first fill repairs the state. Add to impact: a NATS server disconnect does not stop the Strategy, because the loop never reads the connection and `has_pending` reports a closed connection as pending (crates/market_data/src/live_consume.rs:449). Status publication on the idle path occurs only after venue events or a released feed hold (crates/runtime/src/bin/algo_mm_bot/live.rs:273-283), so the status goes stale. A stale status is the only sign for an operator. The shadow-live loop uses the same `next_live_message` (crates/runtime/src/bin/algo_mm_bot.rs:599), but it sends no real orders. Severity stays medium. Probability for each wake is low and I did not measure it. Correction from a verifier: 1. Attacker: describe the finding as a concurrency defect in normal operation. Do not describe it as an attack by a market participant. Fills that a participant causes add wakes, but each later wake also repairs the state. The participant cannot control the timing in the process. 2. Probability: the state needs two conditions. A take must fall between the swap at crates/execution/src/live_wake.rs:107 and the write at crates/execution/src/live_wake.rs:117. No other venue event must follow soon. A request normally causes a timing wake and then a reply wake (crates/venues/src/worker.rs:136, 145, 168). Thus only the last event of a burst can leave the loop in this state. 3. Impact: add that the first fill at an old price ends the state, because the fill event calls wake. The loss is bounded by the resting orders at that time. After the repair, the loop reads the unread market data in order. The repository does not show what the NATS server does with a client that reads nothing for a long time. If the server closes the connection, the read error path can then stop the Strategy with a cancel of all orders (crates/runtime/src/bin/algo_mm_bot/live.rs:154, stop_after_feed_error). I did not confirm this server behavior. 4. Impact: add that the loop does not publish status in this state, because publish_status_if_due runs only after venue events, strategy cycles, or a feed hold release (crates/runtime/src/bin/algo_mm_bot/live.rs:274-285). An operator can thus see old telemetry. 5. Locations: all the given line numbers are correct. Add crates/market_data/src/live_consume.rs:449 (has_pending returns true for each `peeked >= 0`) and crates/runtime/src/bin/algo_mm_bot.rs:1279 (hold_silent_feeds runs only in on_timed_event). 6. Recommendation: the recommendation is correct. The simplest correction is to read the eventfd on each take, also when the flag is clear. A second protection is to read the connection when wait_readable_or returns Other and no wake is pending. A third protection is to let the silent-feed check use the wall clock on each pass of the loop, independently of unread data.

<a id="rob-02"></a>
### ROB-02 · Low · The venue keeps every order of the session and copies the full state for each receipt

- Severity: Low. Status: Verified. Category: denial-of-service.
- Components: Perpl order entry: venue state and poll loop
- Locations: `crates/venues/src/perpl/venue.rs:245`, `crates/venues/src/perpl/venue.rs:356`, `crates/venues/src/perpl/venue.rs:431`, `crates/venues/src/perpl/venue/reconcile.rs:588`, `crates/venues/src/perpl/venue/forwarding.rs:183`, `crates/venues/src/perpl/rpc.rs:421`, `crates/venues/src/perpl/rpc.rs:427`

submit and replace add an entry to state.orders, and no code removes an entry; the reconcile code only sets an order to not live. try_poll copies the full state for each receipt, and the log filter has only event topics, so a receipt comes from each exchange transaction of any account. The cost of each receipt thus increases with the number of orders sent in the session, and a market participant who sends many small exchange transactions multiplies the cost; the size of the effect is not measured.

**Impact.** The order-entry worker becomes slower during the session, so order requests and cancels wait behind the polls and quotes stay at old prices for longer. Memory use increases until a restart.

**Evidence.**

- `crates/venues/src/perpl/venue.rs:245`: `let mut staged = self.state.clone();` The poll copies the full state, with the full orders map, for each receipt, before it knows that the receipt concerns this account.
- `crates/venues/src/perpl/venue.rs:356`: `self.state.orders.insert(` submit adds an entry; replace does the same at line 431. No code removes an entry, and owner reads all entries for each event (crates/venues/src/perpl/venue/reconcile.rs:588).

**Recommendation.** In crates/venues/src/perpl/venue/reconcile.rs, remove an order from state.orders when it is not live and has no pending request, and remove its created_by entry after success. Keep an index from the exchange order ID to the live order for owner. In try_poll, apply a receipt without a copy of the full state, for example with a list of changes that the code can undo.

**Verification.** One verifier examined the weakness and confirmed each quote, the missing removal, and the severity low, with no corrections. The size of the slowdown is not measured.

<a id="rob-03"></a>
### ROB-03 · Low · An order-by-order Feed has no limit on levels or orders, and the work for one update grows with the number of orders at the level

- Severity: Low. Status: Verified. Category: denial-of-service.
- Components: crates/feed (set_order_quantity, apply_order_book_update, SideLevels::aggregate); crates/engine (SourceExchange::caps_book_depth); crates/runtime (algo_mm_bot stale Feed check)
- Locations: `crates/feed/src/lib.rs:1598`, `crates/feed/src/lib.rs:1609`, `crates/feed/src/lib.rs:161`, `crates/feed/src/lib.rs:922`, `crates/feed/src/lib.rs:751`, `crates/feed/src/side_levels.rs:57`, `crates/engine/src/market_data.rs:173`, `crates/runtime/src/bin/algo_mm_bot.rs:1501`

A Feed for an order-by-order venue has no depth cap, so it keeps each level and each order that the venue shows. Each update to one order scans, sorts, and sums all orders at that price level, and the Perpl queue_sequence path also scans the levels of the side from the best price. A market participant who pays gas and funds many small resting orders can thus increase the memory and the CPU time of each consumer, but the cost for each update is linear and no measurement shows that a practical order count causes lag.

**Impact.** The memory and CPU use of each consumer grow with order counts that the attacker controls. If the live loop falls behind, a consumer can quote from old data until the Feed age exceeds the 30 s stale limit, and then the Strategy stops its quotes. This lag is not measured.

**Evidence.**

- `crates/feed/src/lib.rs:1598`: `orders.retain(|order| order.order_id.is_some());` set_order_quantity scans all orders of the level for each update. A second retain or find (lines 1600-1603), sort_orders (line 1609), and the quantity sum (line 161) follow.
- `crates/feed/src/lib.rs:467`: `` /// `None` keeps every level, which is what an order feed always does: `` An order-by-order Feed has no depth cap. trim_to_depth returns immediately at lines 751-753 when the cap is None, and caps_book_depth is false for these venues (crates/engine/src/market_data.rs:173-179).

**Recommendation.** In crates/feed/src/lib.rs, index the orders of a FeedBookLevel by order ID so that set_order_quantity does not scan, sort, and sum the full level for one update. In the queue_sequence path of the order book update (line 922), use level_search in place of the linear find. Add a configured limit and an alarm for the number of levels and orders in one Feed, and measure the update time with a large order count at one price.

**Verification.** One verifier examined the weakness and confirmed it at low severity. The verifier corrected three points: the level lookup in set_order_quantity is a binary search and only the scans of the orders are linear, the linear level scan applies only to Perpl and grows with the distance from the best price, and the one-thread live loop and a practical lag are not traced or measured.

<a id="rob-04"></a>
### ROB-04 · Low · NatsClient allocates a payload buffer of the size in the MSG line without a limit

- Severity: Low. Status: Verified. Category: denial-of-service.
- Components: NatsClient::read_message (crates/market_data/src/live_consume.rs)
- Locations: `crates/market_data/src/live_consume.rs:371`, `crates/market_data/src/live_consume.rs:368`, `crates/market_data/src/nats_auth.rs:293`

The NATS client parses the size in a MSG line and allocates a buffer of that size with no limit, and it does not read max_payload from the INFO line. A party in the position of the NATS server can send a MSG line with a very large size. A size that the allocator refuses aborts the full process, so a strategy process stops without a graceful shutdown and its orders stay on the book.

**Impact.** A strategy process aborts and leaves its open orders on the venue. A size above isize::MAX causes a panic that stops only the thread that reads, for example the control listener thread.

**Evidence.**

- `crates/market_data/src/live_consume.rs:371`: `let mut payload = vec![0_u8; size];` The size comes from the MSG line at lines 368-370 with no upper limit.

**Recommendation.** In read_server_info (crates/market_data/src/nats_auth.rs:293), read max_payload from the INFO line. In the MSG parser (crates/market_data/src/live_consume.rs:368-371), refuse a size above that value, or above a fixed limit such as 8 MB plus a margin, before the allocation.

**Verification.** One verifier confirmed the allocation without a limit and that no code reads max_payload. The verifier corrected the effect: a size above isize::MAX panics and stops only the thread, and only a smaller size that the allocator refuses aborts the full process.

<a id="rob-05"></a>
### ROB-05 · Info · Reject fingerprints in SubmitRejectPolicy are removed only when the same fingerprint is examined again

- Severity: Info. Status: Verified. Category: denial-of-service.
- Components: crates/strategy SubmitRejectPolicy
- Locations: `crates/strategy/src/submit_reject_policy.rs:209`, `crates/strategy/src/submit_reject_policy.rs:388`

SubmitRejectPolicy::record_rejected_order inserts one fingerprint in same_intent_blocked_until for each rejected submit. The only removal is in blocked_until, when a new intent has the same fingerprint after the cooldown time. An entry for a price and quantity that the Actor does not submit again stays for the life of the strategy process.

**Impact.** Memory use increases slowly, by some thousands of small entries each day at most. No attacker gets a practical effect.

**Evidence.**

- `crates/strategy/src/submit_reject_policy.rs:209`: `self.same_intent_blocked_until.insert(` One entry for each rejected submit. No size limit exists.
- `crates/strategy/src/submit_reject_policy.rs:388`: `blocked_until.remove(key);` The only removal. It occurs only when the same key is examined again after its time.

**Recommendation.** In SubmitRejectPolicy::record_rejected_order in crates/strategy/src/submit_reject_policy.rs, remove the expired entries of same_intent_blocked_until before the insert (for example with retain on the until time), or do this removal at a regular interval.

**Verification.** One verifier examined the weakness and confirmed the insert and the single removal path. The verifier corrected two details: the fingerprint also contains the order type, the time in force, and the post-only flag, and two reject reasons add no fingerprint.

<a id="rob-06"></a>
### ROB-06 · Info · Release binaries have no integer overflow checks because the workspace manifest sets no release profile

- Severity: Info. Status: Verified. Category: memory-numeric-safety.
- Components: Cargo workspace manifest (Cargo.toml); scripts/deployment/build-release.sh
- Locations: `Cargo.toml:83`, `scripts/deployment/build-release.sh:60`, `AGENTS.md:276`, `docs/operations/host-roles.md:278`

Cargo.toml has profile settings for dev only, thus release builds use the Cargo defaults: integer overflow checks are off and debug_assert! is removed. Recorders, strategy processes, and the Live Viewer run release builds, while the tests run dev builds that keep these checks. An arithmetic defect that stops a test build with a panic gives a silently wrapped number in production. No attacker-controlled arithmetic path to a price, quantity, or position is shown.

**Impact.** An integer overflow in a production binary wraps silently and the process continues with an incorrect value. This is a hardening observation.

**Evidence.**

- `Cargo.toml:83`: `[profile.dev]` The only profile sections are for dev (lines 83 and 86). No [profile.release] section and no overflow-checks setting exist.
- `AGENTS.md:276`: `` - Leave it unset (`dev`) for tests, locally and in CI: `dev` compiles faster `` The next line says that dev keeps overflow checks and debug_assert!s. docs/operations/host-roles.md:278 says the same.

**Recommendation.** Add a [profile.release] section with overflow-checks = true to Cargo.toml and measure the cost on the hot paths. If the cost is too high, set it with [profile.release.package.&lt;name>] for the crates that compute order sizes, prices, positions, and signed payloads.

**Verification.** One verifier examined the weakness and confirmed that no release profile, RUSTFLAGS setting, or .cargo config enables overflow checks, and that build-release.sh builds with --release. The verifier made no correction to the code facts and added one concrete example of unchecked addition on external data.

<a id="rob-07"></a>
### ROB-07 · Info · The live post-trade CSV writer keeps a display ID entry for each order for the life of the strategy process

- Severity: Info. Status: Verified. Category: denial-of-service.
- Components: crates/post_trade PostTradeCsvContext; crates/runtime post-trade sink of the strategy process
- Locations: `crates/post_trade/src/csv.rs:488`, `crates/post_trade/src/csv.rs:435`, `crates/post_trade/src/csv.rs:490`, `crates/post_trade/src/async_sink.rs:79`

PostTradeCsvContext::record_submit inserts the internal order ID of each Submit, IocSubmit, and Modify action in display_internal_order_ids, and no code removes an entry. The growth is approximately 100 bytes for each order, which is approximately 9 MB each day at 1 order each second. For a Quoter that cancels most of its orders, this map is the primary per-order structure without a bound, and the strategy unit has no memory limit in the deployment tools.

**Impact.** Memory use of the strategy process increases slowly without a limit. A stop by the kernel after a very long run is a reliability risk, not a direct attack.

**Evidence.**

- `crates/post_trade/src/csv.rs:488`: `.insert(raw_id.clone(), self.next_display_internal_order_id);` The insert into display_internal_order_ids. The other uses are contains_key at line 485 and get at line 512. No use removes an entry.
- `crates/post_trade/src/csv.rs:490`: `self.submit_actions.entry(raw_id).or_insert(action.clone());` This copy is removed only on a final response. The queue drops a response when it is full (crates/post_trade/src/async_sink.rs:79), which is a rare path with the default capacity of 65,536.

**Recommendation.** In crates/post_trade/src/csv.rs, remove the entry from display_internal_order_ids in finish_response when the order gets to a final state, or write the internal order ID directly and delete the map. Give submit_actions and cancel_actions a size limit. Set a MemoryMax value for the strategy unit in src/algo_trading/deployment/services.py.

**Verification.** One verifier examined the weakness and confirmed it with changes: the map has no removal and the path is in the live strategy process. The verifier removed the incorrect statement that the order manager keeps each order, classified the submit_actions and cancel_actions growth as a rare path, and added the growth rate. The verifier did not confirm that a cancel_actions entry stays when an order fills before its cancel response.

<a id="rob-08"></a>
### ROB-08 · Info · The order manager keeps each Filled order for the life of the strategy process

- Severity: Info. Status: Verified. Category: denial-of-service.
- Components: crates/execution OrderManager; crates/strategy StrategyEngine::cancel_all_intents; crates/runtime KURU2 fill match
- Locations: `crates/execution/src/manager.rs:745`, `crates/execution/src/manager.rs:345`, `crates/strategy/src/engine.rs:624`, `crates/runtime/src/lib.rs:72`

The order manager prunes only orders with the status Canceled, Rejected, or Expired, 120 s after they end. Each Filled order stays in the order map until the process stops. Memory use and the cost of the functions that read all orders (the cancel-all intents and the KURU2 fill match) increase slowly with the number of fills.

**Impact.** Memory use and cycle time increase slowly for the life of the process. No attacker gets a practical effect.

**Evidence.**

- `crates/execution/src/manager.rs:745`: `OrderStatus::Canceled | OrderStatus::Rejected | OrderStatus::Expired` The function is_pruned_status does not include Filled. The comment at line 741 says that a Filled order is kept.
- `crates/runtime/src/lib.rs:72`: `runner.engine.order_manager.orders().values().collect(),` The KURU2 fill match collects all orders for each packet that has a KURU2 trade against a resting order.

**Recommendation.** Add OrderStatus::Filled to the prune path in crates/execution/src/manager.rs: put a Filled order in a retention queue and remove it in the same way as prune_ended_unfilled does, after a retention time that is longer than the latest possible late fill or cancel response. As an alternative, keep only the IDs of Filled orders in a bounded structure.

**Verification.** One verifier examined the weakness and confirmed that is_pruned_status excludes Filled and that prune_ended_unfilled is the only removal from the order map. The verifier kept the severity at info. One member has no verdict, and the code supports its statements that this entry uses.

<a id="rob-09"></a>
### ROB-09 · Info · merge_duplicate_prices adds two order counts without an overflow check

- Severity: Info. Status: Verified. Category: memory-numeric-safety.
- Components: crates/feed merge_duplicate_prices
- Locations: `crates/feed/src/lib.rs:1521`, `crates/feed/src/lib.rs:1504`

The function merge_duplicate_prices adds the u32 order counts of two book levels at one price with a plain addition. A book snapshot from the live stream or from a crafted segment can have two levels at one price with large counts. In a release build the count wraps, and in a dev build (tests and the default Python wrappers) the process panics.

**Impact.** An incorrect order count in a release build, or a panic in a dev build of a research tool. No code reads the order count for prices, sizes, or queue positions.

**Evidence.**

- `crates/feed/src/lib.rs:1521`: `.map(|(a, b)| a + b);` A plain addition of two Option&lt;u32> counts. The statement starts at line 1518.
- `crates/feed/src/lib.rs:1505`: `merge_duplicate_prices(&mut levels);` The function sorted_levels calls the merge for each book that is built from levels.

**Recommendation.** In merge_duplicate_prices in crates/feed/src/lib.rs, replace the map with and_then(|(a, b)| a.checked_add(b)), so that the count becomes None on overflow.

**Verification.** One verifier examined the weakness and confirmed the unchecked addition, the path from the live consumer to it, and that nothing uses the count for trading. The verifier made no correction. The writer of this entry corrected the line of the addition to 1521.

<a id="rob-10"></a>
### ROB-10 · Info · A Binance hot-add can make the recorder exit because the SUBSCRIBE reply is not a combined-stream envelope

- Severity: Info. Status: Verified. Category: other.
- Components: crates/market_data/src/binance/mod.rs (refresh_config, subscribe_market, handle_text); docs/operations/recorder-setup/README.md
- Locations: `crates/market_data/src/binance/mod.rs:406`, `crates/market_data/src/binance/mod.rs:341`, `crates/market_data/src/binance/mod.rs:898`, `crates/market_data/src/binance/mod.rs:277`, `crates/market_data/src/binance/mod.rs:110`, `crates/market_data/src/binance/mod.rs:324`, `docs/operations/recorder-setup/README.md:18`, `docs/operations/recorder-setup/README.md:142`

On a config refresh, the Binance recorder sends a `SUBSCRIBE` request with an `id`, but `handle_text` parses each text message as `WsCombinedEnvelope`, in which `stream` and `data` are mandatory. The venue documentation gives a reply with `result` and `id` only, so the parse fails, `run_loop` returns the error, and the process exits. The documentation says that an added instrument needs no restart; no attacker starts this sequence.

**Impact.** All markets of that Binance category get a recording gap and a new publisher session, and each market needs a new REST snapshot. `refresh_config` calls `add_market` before the reply arrives, so the recorder also opens a short first segment for the new market and closes it at exit. After the restart, the recorder records the new market.

**Evidence.**

- `crates/market_data/src/binance/mod.rs:406`: `let envelope: WsCombinedEnvelope = serde_json::from_str(text)` Each text message goes through this strict parse. No branch before it looks for an `id` or a `result` field, and line 277 propagates the error.
- `crates/market_data/src/binance/mod.rs:341`: `"method": "SUBSCRIBE",` The hot-add path sends a request with an `id`, to which the venue sends a reply on the same connection.

**Recommendation.** In `handle_text` (crates/market_data/src/binance/mod.rs), ignore a message that has an `id` field and no `stream` field, and return an error only when that reply has an `error` field. Add a test with a fake websocket that answers `SUBSCRIBE` after `refresh_config`.

**Verification.** One verifier examined the weakness and confirmed each code fact and the documentation claim. The verifier added locations and the short first segment to the impact, and stated that the reply shape comes from the venue documentation and was not tested against the venue.
