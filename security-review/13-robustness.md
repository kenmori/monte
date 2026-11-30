# Panics, numeric safety, and resource limits

This file has the findings with the prefix `ROB` of the security review of commit `471d225f`. [README.md](README.md) has the summary, the method, and the meaning of each field.

| ID | Severity | Status | Finding |
| --- | --- | --- | --- |
| [ROB-01](#rob-01) | Medium | Verified | A wake that writes its eventfd after a take clears the flag makes the default live loop spin and read no market data |
| [ROB-02](#rob-02) | Low | Verified | A config can stop the process: the Expression parser and the dependency sort have no recursion limit, and TimeClock accepts an interval of 1 ns |
| [ROB-03](#rob-03) | Low | Verified | The Crystal adapter keeps each order for the life of the process and copies the full order state for each receipt |
| [ROB-04](#rob-04) | Low | Verified | The venue keeps every order of the session and copies the full state for each receipt |
| [ROB-05](#rob-05) | Low | Verified | A full data file system puts each recorder in a 5 s restart loop, and the strategy process continues to trade with no post-trade records and no strategy log file |
| [ROB-06](#rob-06) | Low | Verified | An order-by-order Feed has no limit on levels or orders, and the work for one update grows with the number of orders at the level |
| [ROB-07](#rob-07) | Low | Verified | A Perpl change that lands on a later order with a reused order number stops the venue |
| [ROB-08](#rob-08) | Info | Verified | PriceForRestingQuantity has no upper limit for max_depth_bps, so the bid fallback price can be zero or negative |
| [ROB-09](#rob-09) | Info | Verified | Reject fingerprints in SubmitRejectPolicy are removed only when the same fingerprint is examined again |
| [ROB-10](#rob-10) | Info | Verified | Release binaries have no integer overflow checks because the workspace manifest sets no release profile |
| [ROB-11](#rob-11) | Info | Verified | The Python signals package uses exponential time for a shared signal graph in `id` and `closure` |
| [ROB-12](#rob-12) | Info | Verified | The live post-trade CSV writer keeps a display ID entry for each order for the life of the strategy process |
| [ROB-13](#rob-13) | Info | Verified | The order manager keeps each Filled order for the life of the strategy process |
| [ROB-14](#rob-14) | Info | Verified | merge_duplicate_prices adds two order counts without an overflow check |
| [ROB-15](#rob-15) | Info | Verified | A Binance hot-add can make the recorder exit because the SUBSCRIBE reply is not a combined-stream envelope |

<a id="rob-01"></a>
### ROB-01 · Medium · A wake that writes its eventfd after a take clears the flag makes the default live loop spin and read no market data

- Severity: Medium. Status: Verified. Category: denial-of-service.
- Components: crates/execution live_wake (LiveWake); crates/market_data live_consume (NatsClient::wait_readable_or, has_pending); crates/runtime algo_mm_bot live loop (next_live_message, drain_venue); crates/venues worker (WorkerOutput)
- Locations: `crates/execution/src/live_wake.rs:107`, `crates/execution/src/live_wake.rs:117`, `crates/execution/src/live_wake.rs:144`, `crates/execution/src/live_wake.rs:160`, `crates/market_data/src/live_consume.rs:225`, `crates/runtime/src/bin/algo_mm_bot.rs:773`, `crates/runtime/src/bin/algo_mm_bot/live.rs:107`, `crates/market_data/src/live_consume.rs:449`

LiveWake::wake sets the pending flag and then writes the eventfd as a second step, with no lock between the two steps. A take on the loop thread can read the empty eventfd and clear the flag between these steps, and the late write then leaves the fd readable while the flag is clear. No later take reads the fd, so the default live loop on Linux gets Readiness::Other on each wait, reads no market data, and runs no timed event while unread bytes wait on the connection. The Strategy keeps its resting orders at old prices and the silent-feed check does not run until a later wake repairs the state.

**Attacker.** No attacker is necessary. This is a concurrency defect in normal operation. A market participant cannot see or control the timing in the process. A local user who loads the CPUs of the venue threads makes the race window longer, but that user has a stronger position already.

**Preconditions.** The Strategy runs live on Linux without --busy-poll, which is the default. A take on the loop thread falls between the flag swap and the eventfd write of a wake on a venue thread. No other venue event follows soon after that wake, so only the last venue event of a burst leaves the loop in this state.

**Attack path.**

1. A venue thread calls LiveWake::wake. The swap at crates/execution/src/live_wake.rs:107 sets the flag and returns false. The thread has not yet run the write at crates/execution/src/live_wake.rs:117.
2. The loop thread calls wake.take() in drain_venue (crates/runtime/src/bin/algo_mm_bot/live.rs:443). take_with loads the flag as true (live_wake.rs:144), reads the eventfd while its counter is 0 (live_wake.rs:154), and clears the flag (live_wake.rs:160).
3. The venue thread runs the write. The eventfd counter is now 1, the fd is readable, and the flag is clear.
4. Each later take returns at crates/execution/src/live_wake.rs:144-146 before the read. No other code reads the eventfd.
5. NatsClient::wait_readable_or returns Readiness::Other when the wake fd is readable, also when the connection has data (crates/market_data/src/live_consume.rs:216-217 and 225-226). The poll returns immediately.
6. next_live_message maps Readiness::Other to None and does not read the connection (crates/runtime/src/bin/algo_mm_bot.rs:773). The flag is clear, so the result is LiveRead::Idle (algo_mm_bot.rs:782-783). The loop does continue (crates/runtime/src/bin/algo_mm_bot/live.rs:143-150) and spins.
7. A timed event runs only when has_pending_data is false (crates/runtime/src/bin/algo_mm_bot/live.rs:106-108). On an active feed, unread bytes arrive almost immediately. From that time, clock ticks, deadline cycles, and hold_silent_feeds (crates/runtime/src/bin/algo_mm_bot.rs:1279) do not run.
8. The state ends when a venue thread calls wake again, when an operator sends a control command that causes a venue reply, or when a signal stops the process.

**Impact.** The Strategy applies no market data and sends no new orders. Its resting orders stay at old prices, and a fill at an old price causes loss. The loss is limited to the orders that rest at that time. The silent-feed hold, which is a risk control, does not run. On a venue that reports fills from its own thread, the first fill calls wake and repairs the state, and the loop then reads the unread market data in order. On a venue whose maker fills come from market data (docs/venues/order-entry/kuru2.md:17), a fill causes no wake, so the Strategy does not see its fills until an operator acts. has_pending reports a closed connection as pending (crates/market_data/src/live_consume.rs:449), so a NATS disconnect does not stop the Strategy in this state. The loop publishes no status on the idle path without venue events or a released feed hold (crates/runtime/src/bin/algo_mm_bot/live.rs:273-283), so a stale status is the only sign for an operator. The loop also uses a full CPU. The shadow-live loop uses the same next_live_message, but it sends no real orders.

**Evidence.**

- `crates/execution/src/live_wake.rs:107`: `if self.pending.swap(true, Ordering::AcqRel) {` wake sets the flag first. Only a wake that finds the flag clear continues to the write.
- `crates/execution/src/live_wake.rs:117`: `libc::write(self.fd.as_raw_fd(), (&raw const one).cast(), 8);` The eventfd write is a later step. No lock joins it to the swap, so a full take can run between the two steps.
- `crates/execution/src/live_wake.rs:144`: `if !self.pending.load(Ordering::Acquire) {` take returns early when the flag is clear. It then never reads the eventfd that the late write made readable.
- `crates/market_data/src/live_consume.rs:225`: `Ok(if fds[1].revents != 0 {` A readable wake fd gives Readiness::Other, also when the connection has data.
- `crates/runtime/src/bin/algo_mm_bot.rs:773`: `Readiness::Other | Readiness::Timeout => None,` On Readiness::Other the loop does not read the connection. With the flag clear the result is LiveRead::Idle.
- `crates/runtime/src/bin/algo_mm_bot/live.rs:107`: `&& match client.has_pending_data() {` A timed event runs only when no data waits. Unread market data thus blocks the silent-feed check and the clock events.

**Existing mitigations.** With --busy-poll the loop reads only the flag (crates/runtime/src/bin/algo_mm_bot.rs:765), so that mode is not affected. The window between the swap and the write is short unless the scheduler preempts the venue thread. A request normally causes a timing wake and then a reply wake (crates/venues/src/worker.rs:136, 145, 168), and each later wake repairs the state. Signals and operator control commands continue to work (crates/runtime/src/bin/algo_mm_bot/live.rs:96-99 and 270). A test covers a wake between the read and the clear (crates/execution/src/live_wake.rs:207-215), but no test covers a write that occurs after the clear.

**Recommendation.** In LiveWake::take_with (crates/execution/src/live_wake.rs:143), read the eventfd on each call, also when the flag is clear. Alternatively, use the eventfd counter as the only state. As a second protection, in next_live_message (crates/runtime/src/bin/algo_mm_bot.rs:771-774), read the connection when wait_readable_or returns Readiness::Other and no wake is pending. As a third protection, run hold_silent_feeds from the wall clock on each pass of the loop, independently of has_pending_data. Add a test in crates/execution/src/live_wake.rs in which the write of a wake occurs after the take clears the flag.

**Verification.** Two verifiers examined the weakness by reading the code and both confirmed the race and its result at medium severity. Neither ran the Strategy or measured the probability. They corrected the attacker (a defect in normal operation, not an attack by a market participant), the timed-event step (timed events stop only when unread bytes wait), and the impact (a fill ends the state only on a venue that reports fills from its own thread; status goes stale; a NATS disconnect does not stop the Strategy). The behavior of the NATS server toward a client that reads nothing is not confirmed.

**Related entries.** [BUS-09](01-bus.md#bus-09)

<a id="rob-02"></a>
### ROB-02 · Low · A config can stop the process: the Expression parser and the dependency sort have no recursion limit, and TimeClock accepts an interval of 1 ns

- Severity: Low. Status: Verified. Category: denial-of-service.
- Components: crates/signals: Expression parser; crates/signals: SignalGraph build; crates/config: signal dependency validation; crates/signals: TimeClock; crates/engine: event loop
- Locations: `crates/signals/src/signals/expression.rs:542`, `crates/signals/src/signals/expression.rs:568`, `crates/signals/src/signals/expression.rs:597`, `crates/signals/src/signals/expression.rs:175`, `crates/signals/src/lib.rs:1410`, `crates/config/src/validation.rs:2037`, `crates/signals/src/signals/time_clock.rs:92`, `crates/engine/src/event_loop.rs:335`

The Expression parser, `Expr::eval`, and the two dependency sorts recurse with no depth limit, so a config with deep nesting or a long chain of Signals overflows the stack and aborts the process. TimeClock accepts an interval of 1 ns, which gives 1e9 clock events for each second of replay data and a clock event that is always due in live trading. The result is a stopped or busy process, with no code execution and no memory corruption.

**Impact.** The process aborts on a stack overflow or uses all CPU time. Rust stops on a stack overflow, so there is no memory corruption.

**Evidence.**

- `crates/signals/src/signals/expression.rs:542`: `Ok(Expr::Neg(Box::new(self.parse_unary()?)))` `parse_unary` calls itself with no depth counter. `parse_primary` calls `parse_comparison` at line 568 in the same way, and the dependency sort recurses one frame for each Signal at crates/signals/src/lib.rs:1410 and crates/config/src/validation.rs:2037.
- `crates/signals/src/signals/time_clock.rs:92`: `if !interval_ns.is_finite() || interval_ns < 1.0 || interval_ns > u64::MAX as f64 {` The check accepts an interval of 1 ns. Replay calls `handler.on_clock_tick(tick)?` for each clock time before the cutoff (crates/engine/src/event_loop.rs:311-339).

**Recommendation.** Add a nesting counter to `Parser` in crates/signals/src/signals/expression.rs and refuse an Expression above a fixed depth, and add a length limit in `parse_expression`. Replace the recursive `visit` in crates/signals/src/lib.rs and `visit_signal` in crates/config/src/validation.rs with an iterative topological sort. In `time_clock_interval_ns`, refuse an interval below a minimum, for example 1 ms.

**Verification.** One verifier examined the weakness and confirmed each cited line and the severity low, at the bottom of that level. The verifier removed the `max_depth_bps` item from this weakness because it is not a denial of service, and narrowed the real exposure to research files from a different person.

<a id="rob-03"></a>
### ROB-03 · Low · The Crystal adapter keeps each order for the life of the process and copies the full order state for each receipt

- Severity: Low. Status: Verified. Category: denial-of-service.
- Components: Crystal order entry adapter state (crates/venues/src/crystal/venue.rs); Crystal receipt reconcile (crates/venues/src/crystal/venue/reconcile.rs)
- Locations: `crates/venues/src/crystal/venue.rs:206`, `crates/venues/src/crystal/venue.rs:336`, `crates/venues/src/crystal/venue.rs:416`, `crates/venues/src/crystal/venue.rs:295`, `crates/venues/src/crystal/venue/reconcile.rs:313`

`submit` and `replace` insert each order into `state.orders`, and no code removes an entry; a terminal order only gets `live = false`. `try_poll` clones the full `State` for each receipt, `submit` scans all orders to find a free cloid, and `cloid_owner` scans all orders for each `Order` and `Fill` event. Thus memory use and the time for each receipt and each submit grow with the number of orders that the process sent, and after a long run the `crystal-oe` worker reports events and sends orders late.

**Impact.** The order entry worker becomes slower in proportion to the order count of the run. If the operator sets a memory limit on the unit, the limit can kill the process, and then orders can stay on the book. No attacker gets funds or keys.

**Evidence.**

- `crates/venues/src/crystal/venue.rs:206`: `let mut staged = self.state.clone();` The loop over receipts copies the full state, which includes the map of all orders of the run, one time for each receipt.
- `crates/venues/src/crystal/venue.rs:336`: `self.state.orders.insert(` `submit` inserts here and `replace` inserts at line 416. The only `remove` in the adapter is on `state.pending` (crates/venues/src/crystal/venue/reconcile.rs:12).

**Recommendation.** In `apply` in crates/venues/src/crystal/venue/reconcile.rs, remove an order from `state.orders` when it has a terminal state and no entry in `state.pending` refers to it. Add an index from cloid to the resting order to `State` and use it in `cloid_owner` and in the cloid search of `submit`. In `try_poll` in crates/venues/src/crystal/venue.rs, apply a receipt with an undo log, or copy only the entries that the receipt changes, in place of `self.state.clone()`.

**Verification.** One verifier examined the weakness and confirmed each code fact and the severity low. The verifier added two precision notes: the cloid search costs up to 1023 scans only when many cloids are in use, and the memory-limit kill needs a memory limit on the unit.

<a id="rob-04"></a>
### ROB-04 · Low · The venue keeps every order of the session and copies the full state for each receipt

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

<a id="rob-05"></a>
### ROB-05 · Low · A full data file system puts each recorder in a 5 s restart loop, and the strategy process continues to trade with no post-trade records and no strategy log file

- Severity: Low. Status: Verified. Category: denial-of-service.
- Components: Default /data layout (market data, post-trade output, research output); Post-trade writer (crates/post_trade); Strategy log file (algo_mm_bot strategy_control); Recorder writers (crates/market_data); Recorder systemd units (src/algo_trading/deployment/services.py)
- Locations: `crates/post_trade/src/async_sink.rs:200`, `crates/post_trade/src/async_sink.rs:96`, `crates/post_trade/src/async_sink.rs:79`, `crates/runtime/src/bin/algo_mm_bot/strategy_control.rs:324`, `crates/market_data/src/background_avro_writer.rs:86`, `src/algo_trading/deployment/services.py:403`, `crates/runtime/src/lib.rs:458`, `src/algo_trading/market_data/colo.py:35`

With the default paths, the recorded segments, the post-trade output, and the research output are all below /data, and the repository has no free-space check, no retention job for local segments, and no start limit on the recorder units. When the file system is full, each recorder exits at its first failed write and systemd starts it again after 5 s, so recording and the live stream of the host stop until an operator frees space. The strategy process only counts each failed post-trade write and closes its strategy log file after one failed write, so it continues to send orders and to get fills with no Action records and no fill records for that time.

**Impact.** Recording and the live stream of each venue on the host stop until an operator frees space. A strategy process that continues to trade writes no Action record and no fill record, so post-trade analysis and an incident review have no data for that time. The only signals are stderr lines and counters in the status line; the status payload for the Live Viewer has no field for them, and the strategy mode does not change. No key or fund is directly at risk.

**Evidence.**

- `crates/post_trade/src/async_sink.rs:201`: `counters.write_errors.fetch_add(1, Ordering::Relaxed);` The writer thread counts a failed post-trade write and prints one stderr line. The sink error type is Infallible (crates/post_trade/src/async_sink.rs:96), so the strategy loop never sees the failure.
- `src/algo_trading/deployment/services.py:403`: `"Restart=always",` The recorder unit restarts after each exit, with RestartSec=5 at line 404 and no StartLimit setting. A recorder returns the stored writer error at its next append (crates/market_data/src/background_avro_writer.rs:86) and exits.

**Recommendation.** Add a free-space floor to the recorder writers (BackgroundAvroWriter and the on-chain window writer) so that a recorder stops with a clear error before the file system is full, and add a retention job that removes local segments after their upload. Add StartLimitIntervalSec and StartLimitBurst, or a restart backoff, to the recorder unit in src/algo_trading/deployment/services.py. Put the post-trade counters (write_errors, dropped_full) in the strategy status payload, and add an option that puts the strategy in a no-quote mode when run_writer fails for a set time. Make open_post_trade_sink do a flushed test write at start. Document a disk alarm for /data and a separate file system or quota for /data/post_trade in docs/operations/deployment.md, and remove old job directories below /data/historical_outputs.

**Verification.** One verifier examined the weakness and confirmed the code facts and the severity low. The verifier corrected four points: the strategy process drops the open handle of the strategy log file and does not remove the file; the post-trade writers flush after each record, so errors start at the first record and not after 1 MiB; a start on a full file system succeeds only when the files can still be created; and the statement that a strategy process resumes its quotes between recorder restarts is a possibility, not a code fact.

<a id="rob-06"></a>
### ROB-06 · Low · An order-by-order Feed has no limit on levels or orders, and the work for one update grows with the number of orders at the level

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

<a id="rob-07"></a>
### ROB-07 · Low · A Perpl change that lands on a later order with a reused order number stops the venue

- Severity: Low. Status: Verified. Category: denial-of-service.
- Components: Perpl order entry: receipt reconcile for a change request (crates/venues/src/perpl/venue/reconcile.rs); Perpl venue health and on-chain worker stop (crates/venues/src/perpl/venue.rs, crates/venues/src/evm/live.rs)
- Locations: `crates/venues/src/perpl/venue/reconcile.rs:308`, `crates/venues/src/perpl/venue.rs:252`, `crates/venues/src/evm/live.rs:277`, `docs/venues/order-entry/perpl.md:174`

The Perpl exchange reuses an order number after its order leaves the book. When a change request names a number that the exchange gave to a later order of the same account, the reconcile returns an error, the venue becomes unhealthy, and the strategy stops until an operator starts it again. A market participant who fills the resting orders of a Quoter in `modify` mode again and again can cause this race; the stop is a documented, fail-safe design decision, and the probability of the race is not known from the repository.

**Impact.** The strategy stops and stays down until an operator starts it again, and the Position stays open with no quotes. The stop sweeps the resting orders. The attacker pays for the taker fills at the prices of the strategy.

**Evidence.**

- `crates/venues/src/perpl/venue/reconcile.rs:308`: `if owner(state, order_id)? != Some(replacement.parent.clone()) {` The reconcile returns the error `Perpl change landed on an order other than the one replaced`. The venue stores it in `health` (crates/venues/src/perpl/venue.rs:252) and the worker stops (crates/venues/src/evm/live.rs:277).
- `docs/venues/order-entry/perpl.md:174`: `- A change that lands that way would move the later order, which the venue` The documentation records the stop as the designed behavior.

**Recommendation.** In the change branch of `apply` in crates/venues/src/perpl/venue/reconcile.rs, do not return an error for this case: report the later order as ended and the replacement as accepted under the order number, with the price and the lot from `OrderChanged`. As an alternative, hold a change request until each placement in flight lands.

**Verification.** One verifier examined the weakness and confirmed each code fact and the severity low. The verifier added that the behavior is a documented design decision, that the attacker can only repeat fills until the race occurs, and that same-account reuse of a number is shown only by a test with synthetic receipts.

<a id="rob-08"></a>
### ROB-08 · Info · PriceForRestingQuantity has no upper limit for max_depth_bps, so the bid fallback price can be zero or negative

- Severity: Info. Status: Verified. Category: input-validation.
- Components: crates/signals: PriceForRestingQuantity parameter checks; crates/signals: book_pricing
- Locations: `crates/signals/src/signals/price_for_resting_quantity.rs:70`, `crates/signals/src/book_pricing.rs:139`

The parameter check of PriceForRestingQuantity refuses only a negative `max_depth_bps`. A value of 10000 or more makes the fallback price on the bid side zero or negative. This is a missing input check on a config that the operator supplies, and it has no direct attack.

**Impact.** The Signal can give a zero or negative price when the book has less depth than the target quantity. The person who writes the config already controls prices and sizes, so the effect is a config error that the build does not find.

**Evidence.**

- `crates/signals/src/signals/price_for_resting_quantity.rs:70`: `if max_depth_bps < 0.0 {` This is the only check on `max_depth_bps`.
- `crates/signals/src/book_pricing.rs:139`: `let fallback_price = reference_price * (1.0 - depth_multiplier);` `depth_multiplier` is `max_depth_bps / 10_000.0` (line 126), so 10000 bps or more gives a fallback price of zero or less.

**Recommendation.** In the builder in crates/signals/src/signals/price_for_resting_quantity.rs, refuse a `max_depth_bps` that is not finite or is 10000 or more, with a `BuildError::InvalidField` for the field `max_depth_bps`.

**Verification.** One verifier examined the item and confirmed both cited lines. The verifier said that the item is a separate missing input check and not a denial of service; the writer of this entry gives it the severity info for that reason.

<a id="rob-09"></a>
### ROB-09 · Info · Reject fingerprints in SubmitRejectPolicy are removed only when the same fingerprint is examined again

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

<a id="rob-10"></a>
### ROB-10 · Info · Release binaries have no integer overflow checks because the workspace manifest sets no release profile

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

<a id="rob-11"></a>
### ROB-11 · Info · The Python signals package uses exponential time for a shared signal graph in `id` and `closure`

- Severity: Info. Status: Verified. Category: denial-of-service.
- Components: Python signals package (src/algo_trading/signals/signal.py, src/algo_trading/signals/serde.py); Signal Viewer builder (src/algo_trading/signal_sampling/signal_viewer)
- Locations: `src/algo_trading/signals/signal.py:119`, `src/algo_trading/signals/signal.py:295`, `src/algo_trading/signals/signal.py:282`, `src/algo_trading/signals/serde.py:48`, `src/algo_trading/signals/component.py:694`, `src/algo_trading/signal_sampling/signal_viewer/_builder.py:218`

The `id` property of a Signal has no cache, and `_collect_signal_closure` has no check for a signal that it visited before. A crafted strategy file with layers of signal specs that share dependencies makes `load_signal` and `closure()` use time that doubles for each layer. The result is a local Python tool, for example the Signal Viewer, that does not complete until the operator stops it. No fund, key, or data impact exists.

**Impact.** The Python tool uses one CPU core and gives no output. The operator can stop the process. The realistic effect is a CPU hang, not memory exhaustion, because `closure()` keeps only one entry for each unique signal. The label of `readable_str()` grows only when a parameter that `_readable_value` formats holds signal references, for example the `weights` of a `LinearCombination` spec.

**Evidence.**

- `src/algo_trading/signals/signal.py:119`: `digest = canonical_json_digest(_json_value(self.params, signal_refs=True), 16)` The `id` property has no cache. It calculates the ID of each dependency again for each reference.
- `src/algo_trading/signals/signal.py:295`: `_collect_signal_closure(dep, signals)` The recursion has no visited check. It walks a shared dependency one time for each path to it.

**Recommendation.** Keep the result of `Signal.id` after the first calculation in src/algo_trading/signals/signal.py. Give `_collect_signal_closure` a visited set, and examine it before the recursion. In `_readable_value`, show a Signal by its name or ID. In `load_signal` in src/algo_trading/signals/serde.py, refuse a strategy file with more signals or more depth than a fixed limit.

**Verification.** One verifier examined the weakness and confirmed the missing cache, the missing visited check, and the Signal Viewer path. A standalone model of the recursion reproduced the growth. The verifier corrected two claims: the label growth occurs only for signal references in a parameter that `_readable_value` formats, and the effect is a CPU hang, not memory exhaustion.

**Related entries.** [WEB-15](10-web.md#web-15)

<a id="rob-12"></a>
### ROB-12 · Info · The live post-trade CSV writer keeps a display ID entry for each order for the life of the strategy process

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

<a id="rob-13"></a>
### ROB-13 · Info · The order manager keeps each Filled order for the life of the strategy process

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

<a id="rob-14"></a>
### ROB-14 · Info · merge_duplicate_prices adds two order counts without an overflow check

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

<a id="rob-15"></a>
### ROB-15 · Info · A Binance hot-add can make the recorder exit because the SUBSCRIBE reply is not a combined-stream envelope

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
