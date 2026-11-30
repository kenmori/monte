# Risk limits, order logic, and config

This file has the findings with the prefix `RSK` of the security review of commit `471d225f`. [README.md](README.md) has the summary, the method, and the meaning of each field.

| ID | Severity | Status | Finding |
| --- | --- | --- | --- |
| [RSK-01](#rsk-01) | Medium | Verified | A Feed that becomes unseeded after it was valid holds the Actors but cancels no open order, and a change to `Stopped` mode cancels nothing during that hold |
| [RSK-02](#rsk-02) | Medium | Verified | One far order or one very small order moves PriceForSize and PriceForNotional: the default book walk has no depth limit, and the depth limit starts at the best level |
| [RSK-03](#rsk-03) | Medium | Verified | The order manager does not compare the price or the fee of a fill with the order, so one forged KURU2 passive fill can make the drawdown check ineffective |
| [RSK-04](#rsk-04) | Medium | Verified | A batch that fails before the send leaves cancels marked as sent, and the shutdown that follows does not cancel those orders |
| [RSK-05](#rsk-05) | Medium | Verified | No bound limits the distance of an order price from the book of the traded instrument, and Actors use each valid fair value without a check |
| [RSK-06](#rsk-06) | Medium | Not verified | The auto-ratio relative price recipe has no limit on its ratio, and its tolerance is an absolute price difference |
| [RSK-07](#rsk-07) | Low | Verified | A change to a cancel-only mode cancels open orders only through Actor callbacks, and some cycles do not run the callbacks |
| [RSK-08](#rsk-08) | Low | Verified | A very large shutdown_grace_secs passes validation and makes graceful shutdown panic before it sends a cancel |
| [RSK-09](#rsk-09) | Low | Verified | A zero drawdown threshold passes validation and disables the PnL monitor, and the reference pages do not say so |
| [RSK-10](#rsk-10) | Low | Verified | Clocked and held Signals stay valid when an input is invalid, have no age limit, and start again from one sample after a reset |
| [RSK-11](#rsk-11) | Low | Verified | Config validation gives no upper limit for the exit skews, `num_levels`, and other numeric fields |
| [RSK-12](#rsk-12) | Low | Verified | EMA Signals sample again on each dependency change while the clock or weight is not zero, so a market participant controls the number of samples |
| [RSK-13](#rsk-13) | Low | Verified | Graceful shutdown returns a success status while orders are still open |
| [RSK-14](#rsk-14) | Low | Verified | HelloTrade, Crystal, and KURU2 startup does not check that the configured market is the market that the instrument names |
| [RSK-15](#rsk-15) | Low | Verified | One level update at an extreme price removes the opposite side of a level venue's book, and the Feed stays valid |
| [RSK-16](#rsk-16) | Low | Verified | SIGHUP, SIGQUIT, and a panic stop the strategy process and send no cancels |
| [RSK-17](#rsk-17) | Low | Verified | A single-level Quoter in cancel_and_submit mode examines one order for each side, so an order whose cancel the venue rejects stays without control |
| [RSK-18](#rsk-18) | Low | Verified | OrderManager ignores a late fill for a pruned order without a log line, and event timestamps from the venue control the pruning |
| [RSK-19](#rsk-19) | Low | Verified | Signals report a number that is not finite as valid, and the drawdown limits do not operate while the PnL mark is NaN |
| [RSK-20](#rsk-20) | Low | Verified | Some config sections accept unknown keys, and all sections accept duplicate keys without an error |
| [RSK-21](#rsk-21) | Low | Verified | The Feed accepts a price or quantity that is not finite, and a NaN price corrupts the book while the Feed stays valid |
| [RSK-22](#rsk-22) | Low | Verified | The first PnL mark and stateful Signals take values from a Feed that is not valid, because source Signals do not read Feed validity |
| [RSK-23](#rsk-23) | Low | Verified | Thirty level updates of any kind make a Feed valid, so a market participant can select the book that a new consumer starts with |
| [RSK-24](#rsk-24) | Low | Not verified | An order event cycle uses the venue timestamp as the current time for reject cooldowns, rate-limit waits, and the PnL mark resume delay |
| [RSK-25](#rsk-25) | Low | Not verified | Feed age, feed silence, hold timers, and trading hours use the wall clock, so a clock step hides stale and silent Feeds |
| [RSK-26](#rsk-26) | Info | Verified | Live trading starts with optional order caps and an optional short limit, and an explicit drawdown limit of 0 turns the drawdown stop off, with no warning |
| [RSK-27](#rsk-27) | Info | Verified | The Aggressor does not decrease an IOC to the remaining position limit, but the documentation says that it does |

<a id="rsk-01"></a>
### RSK-01 · Medium · A Feed that becomes unseeded after it was valid holds the Actors but cancels no open order, and a change to `Stopped` mode cancels nothing during that hold

- Severity: Medium. Status: Verified. Category: risk-control-bypass.
- Components: crates/strategy StrategyEngine (collect_cycle_from, on_manual_control); crates/engine MarketDataEngine::apply_book_snapshot; crates/feed Feed::from_levels; crates/runtime algo_mm_bot live loop; docs/architecture/feed-validity.md
- Locations: `crates/strategy/src/engine.rs:891`, `crates/strategy/src/engine.rs:875`, `crates/strategy/src/engine.rs:353`, `crates/engine/src/market_data_engine.rs:987`, `crates/feed/src/lib.rs:527`, `crates/runtime/src/bin/algo_mm_bot.rs:2014`, `crates/runtime/src/bin/algo_mm_bot/live.rs:759`, `docs/architecture/feed-validity.md:46`

A book snapshot with no levels on a level venue Feed makes a seeded Feed unseeded again. The strategy cycle then returns before it evaluates an Actor, and the strategy process sends cancels only for the stale, crossed, and gapped cases. The open orders stay on the venue at their last prices while no price is evaluated. A change to `Stopped` mode during this hold uses the same early return, so it also sends no cancel.

**Attacker.** No attacker is necessary. A level venue recorder that loses its book publishes a book snapshot with no levels; the documentation names the Binance diff-depth recorder. A party that fills the old quotes gets the benefit. A publisher on the live stream subject of the Feed can cause the same condition, but the documentation already accepts that such a publisher can replace a book.

**Preconditions.** The strategy has resting orders. One Feed in the strategy config is a level venue Feed, and it was valid before. The source continues to send envelopes for the Feed, so the Feed does not become silent.

**Attack path.**

1. An envelope for a seeded level venue Feed has a book snapshot with no bid level and no ask level.
2. `without_seeded_recorder_snapshots` returns the packet unchanged, because the update is not a recorder book snapshot and the venue is not order-by-order (crates/runtime/src/bin/algo_mm_bot.rs:2009-2016).
3. `apply_book_snapshot` builds a new Feed with `Feed::from_levels` and replaces the old Feed (crates/engine/src/market_data_engine.rs:978-987). `from_levels` sets `valid` to false when the two sides are empty (crates/feed/src/lib.rs:527).
4. In `collect_cycle_from`, only `cancel_all_on_newly_crossed_feed` can add cancels before the return (crates/strategy/src/engine.rs:874-875). An empty book is not crossed. The branch `if !feeds_valid` returns at line 936 with only crossed cancels and owed rate-limit cancels (crates/strategy/src/engine.rs:891-937). No Actor runs.
5. The live loop calls `cancel_all_for_invalid_feed` only for the stale, silent, and gapped holds (crates/runtime/src/bin/algo_mm_bot/live.rs:759, 797, 851). No call site exists for a Feed that becomes unseeded.
6. Each envelope for the Feed resets the silence timer (crates/runtime/src/bin/algo_mm_bot/feed_silence.rs:80-83). The orders keep their last prices while the market moves.
7. An operator sets `Stopped` mode. `on_manual_control` calls `collect_cycle` with forced evaluation (crates/strategy/src/engine.rs:349-359), but the `!feeds_valid` return applies first. The Quoter cancels only when it runs (crates/actors/src/quoter.rs:118-119), and it does not run. A drawdown stop in the same cycle has the same result.
8. The orders stay until an order event comes, the Feed has no envelope for the silence limit, the Feed is valid again, or the process shuts down.

**Impact.** The strategy has quotes on the book while it evaluates no price. Other parties can fill these quotes at old prices. One sweep can fill all resting orders before the first order event causes the cancels. An operator who sets `Stopped` mode gets a strategy that still has open orders. The loss is not more than the resting quantity times the price move.

**Evidence.**

- `crates/strategy/src/engine.rs:891`: `if !feeds_valid` Start of the early return. The block returns at line 936 before the Actor evaluation, also when the evaluation is forced.
- `crates/strategy/src/engine.rs:875`: `self.cancel_all_on_newly_crossed_feed(timestamp, fair_values, &books)?;` The only cancel source before the return. It reacts to a crossed Feed, not to an unseeded Feed.
- `crates/feed/src/lib.rs:527`: `let valid = !buy_levels.is_empty() || !sell_levels.is_empty();` A snapshot with no levels gives a Feed that is not valid.
- `crates/engine/src/market_data_engine.rs:987`: `*self.feeds.at_mut(index) = feed;` The new Feed replaces the seeded Feed.
- `crates/runtime/src/bin/algo_mm_bot.rs:2014`: `if !packet.updates().iter().any(needs_a_look) {` A venue snapshot of a level venue goes to the engine after seeding.
- `docs/architecture/feed-validity.md:46`: `- Resting orders: left alone for an unseeded feed (a strategy has none before` The documented reason is true only before the first seeding. Line 99 says that seeding is not a latch.

**Existing mitigations.** A Feed with no envelope for 30 s (off-chain) or 90 s (on-chain) becomes stale, and the strategy process then cancels all orders. While a Feed that was valid is invalid, each order event causes a cancel of all cancelable orders (crates/strategy/src/engine.rs:779-780). A process shutdown cancels directly, without the Actors (crates/strategy/src/engine.rs:546-554). A seeded order-by-order Feed drops venue book snapshots (crates/runtime/src/bin/algo_mm_bot.rs:2027-2043). The documentation states the behavior for an unseeded Feed.

**Recommendation.** In `collect_cycle_from` (crates/strategy/src/engine.rs), adjacent to the call of `cancel_all_on_newly_crossed_feed`, cancel all open orders when `feed_invalid_since_seen_valid` changes from false to true. Use the same path as `cancel_all_for_invalid_feed`, and write a log entry. In `on_manual_control`, when the mode permits only cancels, call `cancel_all_open_orders` directly. Do not make this cancel depend on Feed validity, on a book, or on Actor evaluation. Correct docs/architecture/feed-validity.md lines 11-12 and 46-47. Add a test with a resting order and a book snapshot with no levels.

**Verification.** Two verifiers examined the weakness and confirmed each step in the code at severity medium. They corrected two points: the live stream publisher variant adds little, and the `Stopped` mode gap has an effect only when the Feed is unseeded after it was valid, because the stale, crossed, and gapped cases already cancel all open orders.

<a id="rsk-02"></a>
### RSK-02 · Medium · One far order or one very small order moves PriceForSize and PriceForNotional: the default book walk has no depth limit, and the depth limit starts at the best level

- Severity: Medium. Status: Verified. Category: configuration-default.
- Components: crates/signals book walk (book_pricing.rs); crates/signals PriceForSize and PriceForNotional; src/algo_trading/signals/book.py; docs/concepts/signals.md; crates/actors Quoter and Aggressor
- Locations: `crates/signals/src/signals/price_for_size.rs:69`, `crates/signals/src/signals/price_for_notional.rs:71`, `crates/signals/src/book_pricing.rs:406`, `crates/signals/src/book_pricing.rs:407`, `crates/signals/src/signals/book_price.rs:65`, `src/algo_trading/signals/book.py:109`, `docs/concepts/signals.md:49`, `docs/reference/signal-types.md:96`

`max_depth_bps` is optional for PriceForSize and PriceForNotional, and the default is no depth limit. On a thin side, one resting order far from the market then counts as depth and gives a valid Signal with a wrong price. When a limit is set, the limit starts at the best level with no check of its quantity, so one very small order inside a wide spread puts the real depth outside the limit. A market participant thus moves a valuation or a PnL mark signal with an order that has almost no cost.

**Attacker.** A market participant who can put resting orders on the venue of a walked instrument.

**Preconditions.** Case A: the Signal has no `max_depth_bps`. The displayed quantity near the best price on one side is less than the target. The Feed keeps the far level: a Feed of a venue without a depth cap keeps all levels (Hyperliquid, Kuru, KURU2, Perpl, Crystal), and a capped Feed keeps all levels of a side with 20 levels or fewer. Case B: the Signal has `max_depth_bps`, and the spread is larger than the limit. In the two cases, the valuation or the PnL mark signal of the strategy uses the Signal.

**Attack path.**

1. Case A. The strategy uses PriceForSize or PriceForNotional without `max_depth_bps` (crates/signals/src/signals/price_for_size.rs:69, src/algo_trading/signals/book.py:109). The example at docs/concepts/signals.md:49-53 has this shape.
2. The near depth on one side is less than the target. With the default `invalid_if_out_of_size=true`, the Signal is invalid (crates/signals/src/book_pricing.rs:192-193).
3. The attacker puts a resting order far from the market on that side, with a quantity that fills the target. The repository test uses 0.5 units at 100 and then a 5-unit bid at 0.02.
4. `depth_limit_price` returns no limit (crates/signals/src/book_pricing.rs:406). `extend_until` walks the levels until the cumulative quantity gets to the target (crates/signals/src/book_pricing.rs:176-179).
5. The Signal becomes valid with the price 50.01 (crates/signals/src/signals/price_for_size.rs:367-369). The `mean` metric has no check that the bid price is not more than the ask price, and gives approximately 75.5 with an ask at 101 (crates/signals/src/signals/book_price.rs:65).
6. The Quoter computes its prices directly from this fair value (crates/actors/src/quoter.rs:192-195). `post_only` is false by default (crates/config/src/actor_config.rs:210-211), so an order can cross the book. The Aggressor computes its limits from the same fair value (crates/actors/src/aggressor.rs:41-42).
7. When the Signal is a PnL mark, one wrong mark can increase the high-water mark (crates/strategy/src/state.rs:186-188). When the attacker cancels the order, the drawdown can be larger than a threshold (crates/strategy/src/state.rs:190-203).
8. Case B. The Signal uses `max_depth_bps` and `invalid_if_out_of_size=true`. The attacker puts a very small order inside a spread that is wider than the limit. `depth_limit_price` measures the limit from that order (crates/signals/src/book_pricing.rs:407). The real depth is outside the limit, the Signal becomes invalid, and the Quoter cancels its orders (crates/actors/src/quoter.rs:122-123).

**Impact.** In case A, an invalid Signal becomes a valid Signal with a wrong price. A Quoter sends quotes around the wrong fair value, and other parties can fill them at prices far from the market. An Aggressor can buy or sell at a wrong limit. A wrong PnL mark can put the strategy in `ReducePosition` or `Stopped` mode after the order goes away. The Position limits and the per-order limits put a limit on the loss. On a capped venue with more than 20 levels on a side, the error stays within approximately 200 bps of the midpoint. In case B, one very small order stops the quotes while it stays in the book; with `invalid_if_out_of_size=false`, the price moves by not more than the spread minus the limit, which is a small effect.

**Evidence.**

- `crates/signals/src/signals/price_for_size.rs:69`: `let max_depth_bps = optional_f64_param(config, "max_depth_bps")?;` The parameter is optional. PriceForNotional has the same line at crates/signals/src/signals/price_for_notional.rs:71.
- `crates/signals/src/book_pricing.rs:406`: `let depth_multiplier = max_depth_bps? / 10_000.0;` Without the parameter, the walk has no limit.
- `crates/signals/src/book_pricing.rs:407`: `let best_price = feed_levels.front()?.price;` The limit starts at the best level, with no check of the quantity at that level.
- `crates/signals/src/signals/price_for_size.rs:368`: `assert_signal_number_close(&runtime, "PriceForSize:unbounded", 50.0 + 0.5 * 0.02);` The repository test records the result of case A: a stray bid at 0.02 gives a valid price of 50.01.
- `crates/signals/src/signals/book_price.rs:65`: `(Some(bid), Some(ask)) => Some((bid + ask) / 2.0),` The `mean` metric uses the walked prices with no plausibility check.
- `docs/reference/signal-types.md:96`: `The default is no depth limit.` The documentation states the default. docs/core-workflow/signal-library.md:177-183 says that a stray far-away order can dominate the walk.

**Existing mitigations.** The `max_depth_bps` parameter is available. The Python fit signals use 25 bps by default (src/algo_trading/fit_signals/book.py:21, 84). docs/core-workflow/signal-library.md:14-17 and 177-183 give a warning. PriceForRestingQuantity makes `max_depth_bps` mandatory (crates/signals/src/signals/price_for_resting_quantity.rs:69). A capped Feed drops levels more than 200 bps from the midpoint when a side has more than 20 levels (crates/feed/src/lib.rs:34, 1476-1481). The Position limits, `ExecutionLimits`, and the drawdown control put a limit on the loss.

**Recommendation.** Make `max_depth_bps` mandatory in the builders of PriceForSize and PriceForNotional (use `required_f64_param`, as PriceForRestingQuantity does), or give it a finite default in Rust and in `src/algo_trading/signals/book.py`. In `depth_limit_price`, measure the limit from the price at which a minimum quantity is available, not from `feed_levels.front()`. In the `mean` metric of `book_price.rs`, make the Signal invalid when the bid price is more than the ask price. Put `max_depth_bps` in the examples of docs/concepts/signals.md and docs/core-workflow/build-a-strategy.md. Add a price band between the fair value and the book in the Quoter and the Aggressor.

**Verification.** Two verifiers examined the weakness and confirmed the two cases at severity medium. They calibrated the claims: case A has its full effect only on venues without a Feed depth cap, and case B alone is low, with its important effect only when `invalid_if_out_of_size` is true.

<a id="rsk-03"></a>
### RSK-03 · Medium · The order manager does not compare the price or the fee of a fill with the order, so one forged KURU2 passive fill can make the drawdown check ineffective

- Severity: Medium. Status: Verified. Category: risk-control-bypass.
- Components: crates/execution transitions::apply_fill; crates/runtime process_kuru_market_data_order_fills and Kuru2PassiveFill; crates/strategy StrategyState (apply_fill, drawdown check)
- Locations: `crates/execution/src/transitions.rs:129`, `crates/execution/src/transitions.rs:132`, `crates/runtime/src/lib.rs:187`, `crates/runtime/src/lib.rs:189`, `crates/runtime/src/lib.rs:155`, `crates/strategy/src/state.rs:272`, `crates/strategy/src/state.rs:190`, `crates/runtime/src/bin/algo_mm_bot/multi_venue.rs:412`

`apply_fill` accepts each positive finite price and each finite fee. It does not compare the fill price with the limit price of the order, and it has no limit for the fee. The strategy process makes KURU2 passive fills from live stream updates and copies the price, the quantity, and the fee from the update. One forged update for a known venue order ID thus puts an arbitrary value into the PnL, which can make the drawdown thresholds ineffective for the remaining time of the run or can set `Stopped` mode.

**Attacker.** A party that can publish on the KURU2 live stream subject on NATS. The default deployment binds NATS to 127.0.0.1 with no authentication (src/algo_trading/deployment/nats_server.py:14), so this party is a local account or a compromised service account on the host.

**Preconditions.** A KURU2 venue is in the strategy config. The strategy has an open order, or a canceled order that the order manager still holds. The attacker knows the venue order ID of that order, which is public on the chain. The attacker can publish on the live stream subject.

**Attack path.**

1. The attacker publishes a KURU2 `TradeOrder` update. The `order_id` is the venue order ID of a resting sell order of the strategy, `maker_side` is sell, and `filled_size` is not more than the remaining quantity. The `price` is very large, for example 1e30, or `maker_fee_quote` is a very large negative number.
2. The live runtime calls `process_kuru_market_data_order_fills` for each packet when a KURU2 venue is configured (crates/runtime/src/bin/algo_mm_bot/multi_venue.rs:412).
3. `kuru2_fill_order` finds the order by instrument and venue order ID only (crates/runtime/src/lib.rs:155-158). This path does not compare `maker_account_id` with the account of the strategy.
4. `Kuru2PassiveFill::new` copies the price, the quantity, and the fee from the update (crates/runtime/src/lib.rs:187-189). The fields are plain `f64` values (crates/engine/src/market_data.rs:494, 507).
5. `apply_fill` checks a positive finite price and quantity, a finite fee, the fill ID, the side, and the remaining quantity (crates/execution/src/transitions.rs:129-168). It accepts the fill.
6. `StrategyState::apply_fill` adds `price * quantity - fee` to `quote_pnl` (crates/strategy/src/state.rs:272).
7. The drawdown check sets the high-water mark to the new PnL (crates/strategy/src/state.rs:186-188). A later real loss is smaller than one f64 step at that magnitude, so `drawdown` stays 0 (crates/strategy/src/state.rs:190) and the thresholds do not trigger.
8. Other path: a forged buy fill at a very large price gives a very large drawdown and `Stopped` mode when `drawdown_shutdown` is enabled (crates/strategy/src/state.rs:191-197).

**Impact.** One forged fill makes the automatic drawdown limits ineffective for the remaining time of the run, or stops the strategy at a time that the attacker selects. The PnL records and the status are false. The effect on the drawdown check needs a magnitude above the f64 precision of the real losses (approximately 1e19 or more for losses of thousands of quote units); a moderately wrong sell price moves the PnL and the high-water mark by the same quantity and does not disable the check. The position change from forged fills is limited to the order quantities.

**Evidence.**

- `crates/execution/src/transitions.rs:129`: `validate_positive_finite("price", price)?;` The only price check. No line compares the price with the limit price of the order.
- `crates/execution/src/transitions.rs:132`: `if !fee_quote.is_finite() {` The only fee check. A negative fee is accepted as a rebate, with no limit.
- `crates/runtime/src/lib.rs:187`: `price: trade.price,` The passive fill takes its price from the live stream update. Lines 188 and 189 copy the quantity and the fee in the same way.
- `crates/runtime/src/lib.rs:157`: `&& order.venue_order_id.as_ref() == Some(venue_order_id)` The order match uses the instrument and the venue order ID only.
- `crates/strategy/src/state.rs:272`: `self.quote_pnl += fill.price * fill.quantity - fill.fee_quote;` The fill values go directly into the PnL.
- `crates/strategy/src/state.rs:190`: `let drawdown = self.high_water_mark - pnl;` With a high-water mark near 1e30, a real loss does not change the result.

**Existing mitigations.** A fill cannot be larger than the remaining quantity of the order (crates/execution/src/transitions.rs:163). The side must agree (crates/execution/src/transitions.rs:157). A repeated fill ID has no effect (crates/execution/src/transitions.rs:139). A fill for an unknown order is an error (crates/execution/src/manager.rs:268). The status snapshot shows the PnL and the high-water mark (crates/runtime/src/bin/algo_mm_bot/strategy_control/snapshot.rs:168-169), so an operator who looks sees the false value. No automatic control reacts. NATS listens on the loopback address in the default deployment.

**Recommendation.** In `apply_fill` (crates/execution/src/transitions.rs), reject a fill whose price is worse than the limit price of the order by more than one tick: above the limit price for a buy order, below it for a sell order. For a KURU2 passive fill, require the price of the order, and compare `maker_account_id` with the account of the strategy before `kuru2_market_data_order_fill` makes the event. Limit the absolute value of `fee_quote` to a ratio of `price * quantity`. In `mark_to_position_value_at`, treat a PnL that is not finite as an invalid PnL mark and pause or stop. Enable NATS authentication for the live stream.

**Verification.** Two verifiers traced the KURU2 path from the live stream to the drawdown check and confirmed it at severity medium, with corrections: the realistic attacker is a local account on the host, only a very large magnitude disables the drawdown check, and the forced `Stopped` mode path gives that publisher little that is new. The variant with a NaN or infinite PnL mark is not confirmed and is not in this entry; a claim of one unverified member about a repeated venue order ID in `apply_accepted` is also not in this entry.

<a id="rsk-04"></a>
### RSK-04 · Medium · A batch that fails before the send leaves cancels marked as sent, and the shutdown that follows does not cancel those orders

- Severity: Medium. Status: Verified. Category: risk-control-bypass.
- Components: crates/execution OrderManager::apply_intents; crates/execution GuardedExecutionVenue::send_batch; crates/strategy StrategyEngine::cancel_all_intents and StrategyRunner send path; crates/actors Quoter (single-level path); crates/runtime algo_mm_bot live shutdown; crates/venues evm worker (Crystal, Perpl) and KURU2 direct order entry
- Locations: `crates/execution/src/manager.rs:549`, `crates/execution/src/manager.rs:372`, `crates/execution/src/limits.rs:168`, `crates/strategy/src/runner.rs:513`, `crates/strategy/src/engine.rs:627`, `crates/execution/src/order.rs:90`, `crates/runtime/src/bin/algo_mm_bot/live.rs:403`, `crates/runtime/src/bin/algo_mm_bot/multi_venue.rs:74`

`OrderManager::apply_intents` sets an order to `PendingCancel` before the cancel request goes to the venue. When a later intent in the same batch fails validation, or the per-order cap wrapper refuses the batch, the cancel request is dropped and no code restores the order state. The strategy process then stops, and the shutdown cancel step skips each order in `PendingCancel`. On Crystal, Perpl, and KURU2 with direct order entry, no sweep runs, so the orders stay on the book with no process to manage them.

**Attacker.** A malicious or compromised venue, data vendor, or recorder that controls a reference Feed of the strategy, where the signal graph can turn the Feed values into a fair value that is not finite or is zero. No attacker is necessary when the fair value falls below one price grid step on a venue with no minimum order value, or when a price move puts an order above a configured per-order cap.

**Preconditions.** A Quoter has a resting order on Crystal, Perpl, or KURU2 with direct order entry. One cycle makes a batch that contains a cancel and then fails before the send. For a Quoter in `cancel_and_submit` mode (the config default), the cancel and the invalid submit come from the same side. For `modify` and `submit_then_cancel` modes, a cancel is lost only if it comes earlier in the same batch, for example from the other side of the Quoter or from another Actor. The invalid price needs a fair value that is valid and +infinity (from signal arithmetic such as a division in an Expression signal), or a price that rounds down to 0 on a venue where the minimum order value is 0.

**Attack path.**

1. The fair value of a Quoter becomes +infinity and stays valid, or the bid price rounds down to 0. `ActorContext::fair_value_number` has no finite check (crates/actors/src/lib.rs:133), and `OrderSizeRules::meets_minimum` passes a price of +infinity, and a price of 0 when `min_notional` is 0 (crates/actors/src/order_rules.rs:60).
2. The Quoter finds its resting order outside the band. In `cancel_and_submit` mode it pushes `OrderIntent::Cancel` and then a `SubmitLimit` with the invalid price (crates/actors/src/quoter.rs:326, crates/actors/src/quoter.rs:331).
3. `OrderManager::apply_intents` handles the cancel first. `cancel_by_id` sets the order to `PendingCancel` and puts the request in a local list (crates/execution/src/manager.rs:549, crates/execution/src/manager.rs:160).
4. `submit_order` fails `validate_positive_finite` (crates/execution/src/manager.rs:372). The `?` at crates/execution/src/manager.rs:183 returns the error and drops the local list. No cancel goes to the venue. The dropped cancels include those of each Actor that comes earlier in the batch.
5. The error goes up through `StrategyEngine::apply_order_intents` (crates/strategy/src/engine.rs:1315) to the live loop, which calls `stop_after_error` and then `graceful_shutdown` (crates/runtime/src/bin/algo_mm_bot/live.rs:180, crates/runtime/src/bin/algo_mm_bot/live.rs:311).
6. `StrategyEngine::cancel_all_intents` selects only orders for which `is_cancelable_with` is true (crates/strategy/src/engine.rs:627). `PendingCancel` is not cancelable (crates/execution/src/order.rs:90). The shutdown sends no cancel for these orders.
7. The shutdown loop waits for the shutdown grace and returns `Ok` with `open_orders` larger than 0 (crates/runtime/src/bin/algo_mm_bot/live.rs:403). The exit message says `graceful shutdown completed` (crates/runtime/src/bin/algo_mm_bot/live.rs:322).
8. `sweep_after_shutdown` returns `Ok(None)` for each venue that is not KURU2 (crates/runtime/src/bin/algo_mm_bot/multi_venue.rs:74), and the KURU2 sweep is `None` for direct order entry (crates/venues/src/kuru/mod.rs:826). The EVM worker of Crystal and Perpl returns with no sweep when the venue object drops (crates/venues/src/evm/live.rs:157). The orders stay on the book.
9. A second path has the same result: all intents pass, but `GuardedExecutionVenue::send_batch` finds an order above `max_order_quantity` or `max_order_quote_notional` and sends nothing (crates/execution/src/limits.rs:168). `StrategyRunner::send_and_write_action_records` returns the error and changes only its pending action records (crates/strategy/src/runner.rs:493, crates/strategy/src/runner.rs:513).

**Impact.** The strategy process stops and all Actors of the strategy stop. The orders with a recorded but unsent cancel stay on the venue at old prices. The documented strategy unit uses `Restart=no` (docs/operations/users-and-permissions.md:89), so the orders stay until an operator starts the process again or cancels them. A counterparty can fill them while no process manages the position. The loss is limited to the size of those orders. No key, credential, or risk limit configuration is exposed.

**Evidence.**

- `crates/execution/src/manager.rs:552`: `OrderStatus::PendingCancel` `cancel_by_id` changes the order state before the request goes to the venue.
- `crates/execution/src/manager.rs:372`: `validate_positive_finite("price", draft.price)?;` A later submit in the same batch fails here. The `?` at line 183 drops the local `requests` list that holds the cancel.
- `crates/execution/src/limits.rs:168`: `// Check the whole batch first so a breach sends nothing.` A per-order cap breach refuses the full batch, including its cancels, after the order manager changed state.
- `crates/strategy/src/engine.rs:629`: `.is_cancelable_with(self.order_manager.cancel_identifier_for(&order.instrument))` The shutdown cancel step selects only cancelable orders.
- `crates/execution/src/order.rs:92`: `OrderStatus::PendingSubmit | OrderStatus::Resting` `PendingCancel` is not in the cancelable set, so the shutdown sends no cancel for the order.
- `crates/runtime/src/bin/algo_mm_bot/live.rs:403`: `if open_orders == 0 || Instant::now() >= deadline {` The shutdown returns `Ok` at the deadline with open orders. The caller reports that the graceful shutdown completed.

**Existing mitigations.** The error stops the strategy process, so the process does not continue with a wrong order state. The shutdown summary line shows the `open_orders` count. KURU2 through Kuru Relay sweeps the account after the shutdown cancels (crates/runtime/src/bin/algo_mm_bot/multi_venue.rs:73). The Hyperliquid session cancels the orders that it knows when it stops (crates/venues/src/hyperliquid/live.rs:194). Crystal and Perpl have `sweep_after_fatal`, but the worker calls it only after a venue fatal (crates/venues/src/evm/live.rs:177), not after a strategy error. `replace_one` validates the price before it changes order state (crates/execution/src/manager.rs:484). The live stream cannot carry a value that is not finite in a Feed field, so +infinity must come from signal arithmetic. The next start cancels the resting orders of the account.

**Recommendation.** Make `OrderManager::apply_intents` validate all intents before it changes an order, or undo the state changes when it returns an error. In `StrategyRunner::send_and_write_action_records`, when the send returns an error, apply a `CancelRejected` event with a not-sent reason to each cancel that did not go out, and a `Rejected` event to each submit that did not go out. In `StrategyEngine::cancel_all_intents`, include orders in `PendingCancel` whose cancel request did not go to the venue. On a strategy error, call the venue sweep (`sweep_after_fatal`) for Crystal, Perpl, and KURU2 with direct order entry before the worker returns. In `ActorContext::fair_value_number`, reject a fair value that is not finite or not positive, and make the single-level Quoter path drop a price that is not positive and finite. In `cancel_open_orders_for_shutdown`, return an error when `open_orders` is larger than 0 at the deadline.

**Verification.** Two verifiers examined the invalid-price path and both confirmed it at medium with changes: a resting order is necessary only for the stale orders, the `modify` and `submit_then_cancel` modes lose only cancels that come earlier in the batch, and +infinity must come from signal arithmetic. No verifier gave a verdict on the per-order cap path; the writer of this entry read the cited lines and the code supports the state change and the absent rollback, but did not trace that path through each venue adapter.

<a id="rsk-05"></a>
### RSK-05 · Medium · No bound limits the distance of an order price from the book of the traded instrument, and Actors use each valid fair value without a check

- Severity: Medium. Status: Verified. Category: trust-in-external-data.
- Components: crates/actors (ActorContext::fair_value_number, Aggressor, Quoter); crates/signals (Midpoint, Expression, LinearCombination); crates/strategy (gate_intent, default PnL mark signal); crates/execution (OrderManager::submit_order, ExecutionLimits)
- Locations: `crates/actors/src/lib.rs:137`, `crates/actors/src/aggressor.rs:41`, `crates/actors/src/helpers.rs:248`, `crates/actors/src/quoter.rs:193`, `crates/actors/src/quoter.rs:405`, `crates/strategy/src/runtime.rs:692`, `crates/execution/src/manager.rs:372`, `crates/strategy/src/engine.rs:1458`

An Actor computes each order price from its fair value only. No code limits the distance of that price through the opposite side of the book of the traded instrument, and no code refuses a fair value that is not finite, not positive, or far from the last value. A party that controls an input of the valuation thus makes the strategy buy above or sell below the market price of its instrument. The default PnL mark signal is the same valuation, so the drawdown monitor does not show the loss while the value stays false.

**Attacker.** A party that controls or changes an input of the valuation of an Actor. Examples: a malicious or compromised reference venue, data vendor, or RPC node; a local process on the host that publishes on the live stream while NATS has no authentication; a market participant that moves a thin reference book or pool with real trades. To take the money, the attacker also trades on the venue of the strategy.

**Preconditions.** The attacker controls an input of the valuation. The live stream path needs a local process on the host, because the NATS server listens on 127.0.0.1 (src/algo_trading/deployment/nats_server.py:14) and authentication is not mandatory (docs/operations/nats-server.md:115). The strategy is in `Normal` or `ReducePosition` mode. The strategy has an Aggressor, or a Quoter with `post_only: false`, which is the default (crates/config/src/actor_config.rs:211). `max_order_quote_notional` is not set, or the order stays below it. The book of the traded instrument is thin in relation to the order quantity, or the remaining quantity of a Quoter order rests at the false price.

**Attack path.**

1. The attacker changes an input of the valuation. The simplest path on the live stream is a forged book snapshot for the reference instrument with a false bid and a false ask. The documentation records that a forged publisher session can replace a book while NATS has no authentication (docs/architecture/feed-validity.md:308-310). Other paths are a reference venue or vendor that sends false finite prices, and real trades in a thin reference book.
2. The Feed stays valid, because the false book is seeded, fresh, in sequence, and not crossed (crates/engine/src/feeds.rs:104). The documentation records a wrong book that is not crossed as a known gap of Feed validity (docs/architecture/feed-validity.md:348).
3. `Midpoint` accepts each pair of positive prices with bid at or below ask (crates/signals/src/signals/midpoint.rs:69). `Expression` divides without a finite check (crates/signals/src/signals/expression.rs:188). `LinearCombination` adds `weight * value` with no limit for one input (crates/signals/src/signals/linear_combination.rs:85). `set_value_and_validity` marks each value that it gets as valid (crates/signals/src/lib.rs:1146).
4. `fair_value_number` returns the number when `is_valid` is true (crates/actors/src/lib.rs:133-138). It does not check that the number is finite, positive, or near the book.
5. The Aggressor computes `buy_limit` and `sell_limit` from the fair value only (crates/actors/src/aggressor.rs:41-42). `executable_sell` uses the best bid only to start the IOC, and the order price is the limit from the fair value (crates/actors/src/helpers.rs:245-249). A Quoter prices each side from the fair value in the same way (crates/actors/src/quoter.rs:192-195), and only a post-only Quoter compares the price with the book (crates/actors/src/quoter.rs:405-407).
6. `gate_intent` checks the strategy mode and the side only (crates/strategy/src/runtime.rs:692-734). `submit_order` checks only that the price is positive and finite (crates/execution/src/manager.rs:372). The per-order caps are optional (crates/execution/src/limits.rs:13-14, crates/config/src/validation.rs:1112-1126).
7. The order goes to the venue. It fills against the resting orders, best price first, down to the false limit. The attacker gets the fills at the false price after the better levels are empty, or from the remaining quantity of a Quoter order that rests at the false price.
8. The Actor continues until the position is at `iterations_max`, which counts base units and not quote value. The PnL mark signal is the valuation of the Actor when `pnl_mark_signal` is not set (crates/strategy/src/engine.rs:1454-1459), so the drawdown monitor marks the position at the false value.

**Impact.** The strategy buys above or sells below the market price of its instrument. The loss for each order is at most the order quantity times the distance that the order goes through the real book to the false limit. The position limit is `iterations_max` times `quantity` for each Actor and direction, in base units. Without `max_order_quote_notional`, the Engine does not limit the quote amount of a buy order. The cycle can occur again after a reversal of the false value when the drawdown thresholds are 0 or large. A threshold above 0 changes the strategy mode when the valuation returns to the true value, but it does not stop the first leg. Non-finite values have a smaller effect. An infinite fair value makes an order price that `submit_order` refuses, and the verifiers report that the strategy process then stops. A NaN fair value makes a single-level Quoter send no order, but a Quoter with `num_levels` larger than 1 keeps its resting orders, because each comparison with NaN is false (crates/actors/src/quoter/levels.rs:234-240). A venue stream cannot give a non-finite price through the recorder parser (crates/market_data/src/recorder_common.rs:258-262). The live stream consumer accepts a string such as `inf` (crates/market_data/src/live_consume.rs:916-918), and `Expression` can divide by zero.

**Evidence.**

- `crates/actors/src/lib.rs:137`: `self.fair_value.value.as_f64()` `fair_value_number` returns the value after the `is_valid` check only. No finite, positive, or range check.
- `crates/actors/src/aggressor.rs:42`: `let sell_limit = fair_value * (1.0 + edges.sell_edge_bps / 10_000.0);` The IOC limit comes from the fair value only.
- `crates/actors/src/helpers.rs:248`: `(bid.price >= limit_price).then_some(limit_price)` The best bid only starts the IOC. The order price is the limit, not the book price.
- `crates/actors/src/quoter.rs:405`: `if self.post_only && post_only_price_crosses_book(ctx, side, price) {` Only a post-only Quoter compares its price with the book of its instrument.
- `crates/execution/src/manager.rs:372`: `validate_positive_finite("price", draft.price)?;` The only price check in the order manager.
- `crates/strategy/src/engine.rs:1458`: `.or_insert_with(|| actor.valuation().clone());` The default PnL mark signal is the valuation of the Actor.

**Existing mitigations.** `Midpoint` refuses prices that are not positive and a crossed top of book. Feed validity holds the Actors when a Feed is not seeded, stale, gapped, or crossed. The Aggressor sends an IOC only when the best opposite price is inside its limit. A post-only Quoter does not send a price that crosses the book of its instrument (crates/actors/src/quoter.rs:405-407), and config validation requires `post_only` on the two venues that set `requires_post_only` (crates/config/src/validation.rs:482, crates/core/src/venue_capabilities.rs:165). An order below the minimum order value of the venue is not sent (crates/actors/src/order_rules.rs:59-61), which stops most sales at a price near zero. The optional caps `max_order_quantity` and `max_order_quote_notional` refuse an order above the cap, but the quote cap does not bound a sale at a low price. `iterations_max` is required and limits the position in base units. The PnL mark runs before the Actors (crates/strategy/src/engine.rs:857-858), so a drawdown threshold above 0 can change the strategy mode first when a false move goes against the current position. A threshold of 0 is off (crates/strategy/src/state.rs:383-385). The NATS server listens on 127.0.0.1.

**Recommendation.** Add a price band to the strategy risk gates as the primary control: in `StrategyRuntime::collect_actor_intents_phase` or `gate_intent`, refuse an order whose price is more than a configured distance in basis points through the opposite best price of its instrument, cancel the open orders of the Actor, and write a log entry. Add a configured maximum change of fair value for one cycle, or a second reference, because the band does not help when the valuation is the midpoint of the traded instrument. Make `fair_value_number` and `side_fair_value_number` in crates/actors/src/lib.rs return `None` for a value that is not finite or not positive. Use `SignalContext::valid_finite_number` in `Expr::eval` (crates/signals/src/signals/expression.rs:174), and add a finite check to the string branch of the numeric parser in crates/market_data/src/live_consume.rs:916. For live trading, require `max_order_quote_notional` and drawdown thresholds above 0, or a `pnl_mark_signal` that does not use the valuation inputs. Require NATS authentication with publish permissions for each subject, because a band against the local book does not stop a publisher that forges each Feed.

**Verification.** Three verifiers examined one member and all three confirmed the missing price bound and the missing finite check; the second member has no verdict and the code supports its statements. Two verifiers set medium and one kept high for a compromised reference venue; this entry uses medium because each path needs control of a trusted valuation input and the loss has bounds. The verifiers corrected the fill model (fills occur at the resting prices, best price first), the live stream path (a forged update needs a false bid and a false ask or a full snapshot, and a local process on the host), the reversal claim, and they removed the claim that control of the Feed of the traded instrument alone moves an order price.

<a id="rsk-06"></a>
### RSK-06 · Medium · The auto-ratio relative price recipe has no limit on its ratio, and its tolerance is an absolute price difference

- Severity: Medium (as reported). Status: Not verified. Category: input-validation.
- Components: Python fit signals (src/algo_trading/fit_signals) and the Signal graph that runs them in live trading
- Locations: `src/algo_trading/fit_signals/relative_price.py:83`, `src/algo_trading/fit_signals/relative_price.py:128`, `src/algo_trading/fit_signals/relative_price.py:129`, `src/algo_trading/fit_signals/relative_price.py:130`, `src/algo_trading/fit_signals/relative_price.py:131`, `src/algo_trading/signal_families/relative_price.py:63`, `crates/signals/src/signals/hold.rs:83`, `crates/signals/src/signals/expression.rs:188`

**Attacker.** A market participant who can move the book of the traded instrument for some seconds (a thin on-chain book makes this cheap) and who has resting orders on that instrument. For high-priced pairs no attacker is necessary: normal noise gives the same effect.

**Preconditions.** 1. The valuation or the PnL mark signal of a live Strategy contains `AutoRatioRelativePriceFitSignal` with a regression weight that is not near zero. The fit workflow makes such a valuation (a `LinearCombination` of the recipe Signals). 2. The reference price is much larger than the default tolerance 0.00001. The tolerance is an absolute price difference, not a relative one. For a reference price of 0.019 the tolerance is 5.3 bps and limits the effect. For a reference price of 3000 it is 3e-9 of the price and has no effect. 3. For a direct loss: the Actor is an Aggressor, or a Quoter with `post_only: false` (the default). This is the same condition as finding strategy-1.

**Attack path.**

1. `AutoRatioRelativePriceFitSignal.get_signal` builds `ratio = trade_delta / ref_delta` (relative_price.py:128). The two deltas are differences of a short EMA and a long EMA of `PriceForNotional`.
2. `safe_ratio = Hold(ratio, abs(ref_delta) > tol)` (relative_price.py:129-130). `HoldSignal::update_active` takes the input each time the update Signal is finite and not zero (crates/signals/src/signals/hold.rs:83-86). `Expression` divides with no check (crates/signals/src/signals/expression.rs:188). No code limits the ratio or its sign.
3. The attacker watches the public reference data. When the reference short EMA and long EMA are almost equal (`ref_delta` is small but larger than 0.00001), the attacker pushes the book of the traded instrument by some bps for some seconds. `trade_delta` becomes large in relation to `ref_delta`. The ratio becomes thousands, positive or negative.
4. The recipe output is `trade_short + safe_ratio * (ref_price - ref_short)` (relative_price.py:131-134). A normal reference move of less than 1 bps multiplied by the ratio moves the output far from the market.
5. `fitted_delta_signal` puts the recipe Signal into a `LinearCombination` with its fit weight (src/algo_trading/fitting/regression.py:384). docs/core-workflow/fitting-a-model.md:3-10 tells the user to run this Signal graph live.
6. The Actor prices its orders from this fair value. No code compares the price with the book (finding strategy-1, finding engine-risk-3). The orders cross the book and fill against the resting orders of the attacker. A fair value at or below zero gives an order price that the order manager refuses, and the strategy process stops (finding strategy-3). I confirmed steps 1 to 4 with a standalone model of the EMA, Hold, and Expression rules (/home/ubuntu/algo-trading-security-review-work/tmp/fu-venues-engine-5/auto_ratio_model.py). With a reference and a traded price of 3000, a 25 bps push of the traded book for 10 s gives a recipe output of 788 for a traded price of 3008 (ratio -9402). With a price of 60000 the output is 11173 for a traded price of 59943. With no attacker and 1 bps of independent noise on the traded price, the output is 1942 for a traded price of 3002 (ratio 3484). With a price of 0.019 the Hold never becomes valid in the model, and with a price of 1.0 the error is 0.8 %.

**Impact.** The fair value of the Strategy moves by a large fraction of the price, or becomes negative, after a small and cheap move of the traded book. The Strategy then buys above the market or sells below the market up to `iterations_max * quantity` (see strategy-1), or the strategy process stops on an invalid price (see strategy-3). If the same Signal is the PnL mark signal, one extreme mark sets a false high-water mark or a false drawdown. The effect is larger than in strategy-1 and signals-2, because the price error is not the error that the attacker injects: the recipe multiplies it by a ratio that has no limit.

**Evidence.**

- `src/algo_trading/fit_signals/relative_price.py:83`: `` `tol: int | float = 0.00001` src/algo_trading/fit_signals/relative_price.py:128 `ratio = Expression("s0 / s1", [trade_delta, ref_delta])` src/algo_trading/fit_signals/relative_price.py:129 `safe_ratio_update = Expression("abs(s0) > s1", [ref_delta, Constant(self.tol)])` src/algo_trading/fit_signals/relative_price.py:130 `safe_ratio = Hold(ratio, safe_ratio_update)` src/algo_trading/fit_signals/relative_price.py:131-134 `return Expression("s0 + s1 * (s2 - s3)", [trade_short, safe_ratio, ref_price, ref_short])` src/algo_trading/signal_families/relative_price.py:63 `tol: int | float = 0.00001,` (the family builder uses the same absolute default and only checks that it is positive, line 77-80) crates/signals/src/signals/hold.rs:83-86 `ctx.valid_number(&self.update_signal).is_some_and(|value| value.is_finite() && value != 0.0)` crates/signals/src/signals/expression.rs:188 `BinaryOp::Div => left / right,` src/algo_trading/fitting/regression.py:384 `return LinearCombination(weights=weights, signals=signals)` docs/core-workflow/fitting-a-model.md:3 `Fit on values from the same Signal graph that will run live.` Related findings: strategy-1, engine-risk-3, signals-2 (they give the downstream path; they do not contain this recipe or its ratio). ``

**Existing mitigations.** `max_depth_bps` (default 25) limits each book walk, so one stray order far from the best price does not move `PriceForNotional`. The Hold keeps the last ratio while `abs(ref_delta)` is at or below `tol`; this is effective only for instruments with a price near 0.01 (the checked-in fixture uses such a pair and shows a maximum error of 13 bps). `tol` is a parameter. A regression usually gives a low weight to a feature with large spikes, and docs/core-workflow/fitting-a-model.md tells the user to examine valuation outliers. The mitigations of strategy-1 apply after the fair value: a post-only Quoter, the optional order caps, `iterations_max`, and the optional drawdown limits. The order manager refuses a non-positive price.

**Recommendation.** Make the tolerance relative to the reference price (for example `abs(ref_delta) > tol_bps * ref_long`). Limit the ratio to a configured range (for example 0 to a small maximum) and make the recipe output invalid when the ratio is out of the range. Add a signal sampling test with a high-priced pair and a short push of the traded book. Add a general limit between an order price and the book of the traded instrument (the recommendation of strategy-1).

**Verification.** No verifier examined this report.

<a id="rsk-07"></a>
### RSK-07 · Low · A change to a cancel-only mode cancels open orders only through Actor callbacks, and some cycles do not run the callbacks

- Severity: Low. Status: Verified. Category: risk-control-bypass.
- Components: crates/strategy (StrategyEngine, runtime); crates/actors (Quoter)
- Locations: `crates/strategy/src/engine.rs:806`, `crates/strategy/src/engine.rs:782`, `crates/strategy/src/engine.rs:737`, `crates/strategy/src/engine.rs:889`, `crates/strategy/src/engine.rs:891`, `crates/strategy/src/runtime.rs:501`, `crates/strategy/src/runtime.rs:628`, `docs/concepts/strategies/README.md:139`

The `StrategyEngine` cancels open orders for `Stopped`, paused, and outside-trading-hours modes only when an Actor callback runs in the new mode. In an order event cycle, the Actors quote before the PnL mark that can set `Stopped` mode, and the next market data cycle does not force an evaluation, so the orders stay open until a valuation of the Actor changes. A manual mode change while a Feed is invalid, and an Actor whose instrument has no book entry, also run no callback.

**Impact.** Open orders, and one last set of quotes sent in the same cycle immediately before the mode change, stay on the venue while the docs describe the mode as cancel-only. The time is short when the valuation changes frequently. No new order goes out after the mode is set.

**Evidence.**

- `crates/strategy/src/engine.rs:806`: `let metrics = self.mark_to_fair_value_from(fair_values, timestamp);` The PnL mark, which can set `Stopped` mode, runs after the Actor intents are collected at line 782 and applied at line 792.
- `crates/strategy/src/engine.rs:889`: `|| self.strategy.state.mode != prior_mode` The forced evaluation compares with `prior_mode` read at line 856 of the same cycle. A mode change in an earlier order event cycle does not force it. Line 891 returns before the Actors when a Feed is invalid.

**Recommendation.** In `StrategyEngine`, cancel with `cancel_all_open_orders_with` when the mode changes to a cancel-only mode, in each cycle type and also when a Feed is invalid. In `on_order_event_with_context`, mark the PnL before the call to `collect_actor_intents_from_order_event`. Keep a flag for a mode change in an order event cycle and set `force_all` from it in the subsequent `collect_cycle_from`.

**Verification.** One verifier examined the weakness and confirmed the three cases at severity low. The verifier corrected the invalid Feed case, which needs an order that the invalid-feed cancel did not remove, and corrected the impact: the new orders go out immediately before the mode change, not after it.

<a id="rsk-08"></a>
### RSK-08 · Low · A very large shutdown_grace_secs passes validation and makes graceful shutdown panic before it sends a cancel

- Severity: Low. Status: Verified. Category: input-validation.
- Components: crates/config venue validation; algo_mm_bot live shutdown path; crates/venues EVM order entry worker
- Locations: `crates/runtime/src/bin/algo_mm_bot/live.rs:390`, `crates/config/src/validation.rs:1106`, `crates/config/src/lib.rs:505`, `crates/runtime/src/onchain.rs:51`, `crates/runtime/src/bin/algo_mm_bot/multi_venue.rs:479`, `crates/venues/src/evm/live.rs:157`, `crates/venues/src/evm/transport.rs:390`

`validate_nonzero_options` refuses only 0 for `shutdown_grace_secs`, and the field is a `u64` with no upper limit. `cancel_open_orders_for_shutdown` calculates `Instant::now() + grace` before the first cancel request, so a value near 2^63 or more makes the main thread panic at shutdown. No cancel is sent, the venue sweep after shutdown does not run, and the Crystal and Perpl worker returns with no cancel when its queue closes.

**Impact.** Resting Crystal, Perpl, and KURU2 orders stay on the venue without supervision after the strategy process exits, the exit after a fatal error included, until the next startup cancels them. The process exits with a panic message, so the failure is visible to the operator.

**Evidence.**

- `crates/config/src/validation.rs:1106`: `if *value == Some(0) {` The only check on `shutdown_grace_secs`. No upper limit exists.
- `crates/runtime/src/bin/algo_mm_bot/live.rs:390`: `let deadline = Instant::now() + grace;` The unchecked addition runs before the first `request_shutdown_cancels` call at live.rs:395 and before the sweep at live.rs:348.

**Recommendation.** Give `shutdown_grace_secs` and `pending_timeout_secs` an upper limit in `validate_nonzero_options` or its callers (crates/config/src/validation.rs:1104), for example one hour. Use `Instant::checked_add` for the deadline in `cancel_open_orders_for_shutdown` (crates/runtime/src/bin/algo_mm_bot/live.rs:390) and at crates/venues/src/evm/transport.rs:390.

**Verification.** One verifier examined the weakness and confirmed it at severity low. The verifier added two precision points: a value slightly below 2^63 can also cause the panic, and the panic exit is visible to the operator.

<a id="rsk-09"></a>
### RSK-09 · Low · A zero drawdown threshold passes validation and disables the PnL monitor, and the reference pages do not say so

- Severity: Low. Status: Verified. Category: risk-control-bypass.
- Components: crates/config validation (pnl_monitor_params); crates/strategy drawdown state; Config reference documentation
- Locations: `crates/config/src/validation.rs:1755`, `crates/config/src/validation.rs:557`, `crates/strategy/src/state.rs:384`, `crates/strategy/src/runtime.rs:817`, `docs/reference/config-schema.md:70`, `docs/concepts/strategies/config.md:177`

`validate_pnl_monitor_params` refuses only a negative `drawdown_reduce` or `drawdown_shutdown`, and the Strategy applies a threshold only when the value is more than 0. Thus a config with the two thresholds at 0 passes `--validate-only` and `--dry-run` with no warning, and the Strategy has no drawdown limit. Only docs/concepts/strategies/README.md:126 gives the zero rule; the two reference tables do not, so an operator can think that 0 is the most strict limit.

**Impact.** The Strategy does not go to `ReducePosition` or `Stopped` when it loses money. The position limits of each Actor stay in effect.

**Evidence.**

- `crates/config/src/validation.rs:1755`: `if value < 0.0 {` `validate_non_negative_option` refuses only a negative value. It has no zero check and no finite check.
- `crates/strategy/src/state.rs:384`: `value > 0.0` `threshold_enabled` makes a zero threshold inactive. state.rs:191 applies the shutdown threshold only when this function returns true.

**Recommendation.** In `validate_pnl_monitor_params` (crates/config/src/validation.rs:553), refuse a zero threshold and a non-finite threshold, or add an explicit field that disables the monitor and print a warning in `--validate-only` and `--dry-run` when the monitor is off. Add the zero rule to the `drawdown_reduce` and `drawdown_shutdown` rows in docs/reference/config-schema.md and docs/concepts/strategies/config.md.

**Verification.** One verifier examined the weakness and confirmed the zero-threshold path with changes. The verifier removed the crafted-config attack as a new capability, and did not confirm the claim that a number such as 1e999 becomes an infinite threshold; this entry does not use that claim. The severity stays low and is near info.

<a id="rsk-10"></a>
### RSK-10 · Low · Clocked and held Signals stay valid when an input is invalid, have no age limit, and start again from one sample after a reset

- Severity: Low. Status: Verified. Category: trust-in-external-data.
- Components: crates/signals: EMA, WeightedEMA, VolumeClockedEMA, BollingerBand, Hold
- Locations: `crates/signals/src/signals/ema.rs:57`, `crates/signals/src/signals/ema.rs:103`, `crates/signals/src/signals/weighted_ema.rs:59`, `crates/signals/src/signals/weighted_ema.rs:112`, `crates/signals/src/signals/volume_clocked_ema.rs:89`, `crates/signals/src/signals/volume_clocked_ema.rs:124`, `crates/signals/src/signals/bollinger_band.rs:124`, `crates/signals/src/signals/hold.rs:72`

EMA, WeightedEMA, VolumeClockedEMA, BollingerBand, and Hold keep their value and stay valid when an input becomes invalid between clock pulses, and Hold and trade-clocked Signals have no maximum age. When a clock pulse arrives while the input is invalid, the Signal becomes invalid and loses its history, and the subsequent valid sample becomes the full value with no warmup. A market participant on a thin book who makes the input invalid at one clock pulse and then shows a selected price sets the smoothed value, which then decays only at the configured length.

**Impact.** A fair value can stay valid while its source is invalid or old, and one sample after a reset sets a value that stays for many samples. The error in the fair value is bounded, and the attacker pays a cost to make the book input invalid at a clock pulse. With a TimeClock the old value stays for one interval at most; the condition without a time limit applies to a trade clock and to Hold.

**Evidence.**

- `crates/signals/src/signals/ema.rs:57`: `if !self.clock_active(ctx) {` `on_signal_valid_update` returns no change while the clock is zero, so the EMA stays valid with the old value when its input becomes invalid. WeightedEMA has the same check at weighted_ema.rs:59, and Hold at hold.rs:72.
- `crates/signals/src/signals/ema.rs:103`: `input` When the EMA is not valid, the next clocked sample becomes the full value. The same reset to one sample is at weighted_ema.rs:112, volume_clocked_ema.rs:124, and bollinger_band.rs:124 with 138-142.

**Recommendation.** In `on_signal_valid_update` of `EmaSignal`, `WeightedEmaSignal`, `VolumeClockedEmaSignal`, and `BollingerBandSignal`, make the Signal invalid when the input becomes invalid, or add a config parameter that selects this behavior. After a reset, keep the Signal invalid for a configured minimum number of samples. Add a maximum age parameter to `HoldSignal` and to trade-clocked Signals. In `update_if_volume_clocked`, make the Signal invalid when the weight is invalid. Correct docs/concepts/signals.md:86 to give the exception for clocked and held Signals.

**Verification.** One verifier examined the weakness and confirmed each cited line and the severity low. The verifier added the shipped recipe locations, limited the condition without a time limit to a trade clock and to Hold, and corrected the documentation wording to "required dependency".

<a id="rsk-11"></a>
### RSK-11 · Low · Config validation gives no upper limit for the exit skews, `num_levels`, and other numeric fields

- Severity: Low. Status: Verified. Category: input-validation.
- Components: crates/config (validation); crates/strategy (strategy build); crates/actors (Quoter)
- Locations: `crates/config/src/validation.rs:401`, `crates/config/src/validation.rs:653`, `crates/config/src/validation.rs:1891`, `crates/actors/src/helpers.rs:64`, `crates/actors/src/helpers.rs:112`, `crates/actors/src/quoter.rs:270`, `crates/strategy/src/runtime.rs:1290`, `crates/actors/src/quoter/levels.rs:198`

Validation requires only that `prop_skew_exit` and `prop_skew_global_exit` are not negative, so a sum above 1 gives a negative edge at full skew and the Quoter quotes through fair value; with `prop_maintain` above 0 and a small tick, it also reprices the order at each evaluation in all order modes except `SubmitThenCancel`. `num_levels` is a `u64` with only a minimum of 1, so a very large value blocks the strategy thread and uses all memory on the sell side, and a value in the thousands sends that number of submits. The KURU2 gas limits, `max_fee_per_gas_gwei`, and `post_trade.async_queue_capacity` also accept each positive value; these are protections against operator error, because the strategy config is trusted input.

**Impact.** The Quoter loses edge on each fill and uses gas and the venue rate limit for repeated cancels and submits. A very large `num_levels` stops the strategy process or sends a very large number of orders. A very large fee cap is the same as no cap.

**Evidence.**

- `crates/actors/src/helpers.rs:64`: `let exit = -prop_skew_exit * prop;` The exit term has no lower limit. Line 113 multiplies the baseline edge by `(1.0 + local.sell + global.map_or(0.0, |global| global.sell)),` with no minimum of zero.
- `crates/config/src/validation.rs:1891`: `if quoter.num_levels < 1 {` The only check of `num_levels`. crates/strategy/src/runtime.rs:1290 then casts the value to `usize`.

**Recommendation.** In `validate_actors`, refuse a config where `prop_skew_exit` plus `prop_skew_global_exit` is more than 1, or limit each edge to a minimum of zero in `skewed_edges`. In `validate_quoter_levels`, set a maximum for `num_levels`. Add upper limits for the KURU2 gas fields, `max_fee_per_gas_gwei`, and `post_trade.async_queue_capacity`, and use checked arithmetic in `Kuru2Gas::packed` (crates/venues/src/kuru/v2/mod.rs:142).

**Verification.** One verifier examined the skew and `num_levels` member and confirmed it at severity low. The verifier added the conditions for the reprice loop, limited the ladder problem to the sell side, and changed the attacker to operator error. The member about the other numeric fields has no verdict; the writer of this entry confirmed the gas, fee cap, and queue capacity lines only.

<a id="rsk-12"></a>
### RSK-12 · Low · EMA Signals sample again on each dependency change while the clock or weight is not zero, so a market participant controls the number of samples

- Severity: Low. Status: Verified. Category: trust-in-external-data.
- Components: crates/signals: EMA, WeightedEMA, VolumeClockedEMA, BollingerBand with an impulse clock or weight
- Locations: `crates/signals/src/signals/ema.rs:84`, `crates/signals/src/signals/ema.rs:53`, `crates/signals/src/signals/weighted_ema.rs:55`, `crates/signals/src/signals/volume_clocked_ema.rs:67`, `crates/signals/src/signals/volume_clocked_ema.rs:109`, `crates/signals/src/signals/bollinger_band.rs:85`, `crates/signals/src/signals/trade_attr_impulse.rs:73`, `crates/signals/src/signals/aggregate.rs:161`

EMA, WeightedEMA, VolumeClockedEMA, and BollingerBand check only that the clock or weight is not zero, and they keep no clock state. A trade impulse stays nonzero until after-packet cleanup, so each subsequent book Update in the same Packet that changes the input causes one more sample. A market participant who puts a trade and many book changes in one Packet, for example in one block of an on-chain venue, makes the EMA follow a short book manipulation much faster than its length shows.

**Impact.** The fair value moves with a short book manipulation. For length 100, 51 samples move the EMA approximately 64 % of the distance to the new input, and one sample moves it 2 %. VolumeClockedEMA applies the same trade quantity again for each sample. On a venue that publishes multi-level book batches, the number of extra samples follows the number of Updates in the Packet.

**Evidence.**

- `crates/signals/src/signals/ema.rs:84`: `if !self.clock_active(ctx) {` `update_if_clocked` uses a level check with no stored clock state. `on_signal_update` (ema.rs:52-54) calls it each time a dependency value changes, and the Engine applies each Update of a Packet separately (crates/engine/src/market_data_engine.rs:684-686).
- `crates/signals/src/signals/trade_attr_impulse.rs:73`: `self.set_number_and_validity(Some(0.0))` The trade impulse goes back to zero only in `on_after_packet`, so the clock stays nonzero for the remaining Updates of the Packet.

**Recommendation.** In `update_if_clocked` of `EmaSignal` and `WeightedEmaSignal`, and in `on_signal_update` of `BollingerBandSignal`, keep the clock state and sample only on the change to nonzero, as `sample_on_edge` in aggregate.rs does. In `update_if_volume_clocked`, use each weight impulse one time. Write the rule in docs/reference/signal-types.md.

**Verification.** One verifier examined the weakness and confirmed each cited line, the arithmetic, and the severity low. The verifier added that batch venues give one Update for each batch, and that the presentation script shows the shape but with different instruments for input and clock, so the multi-sample effect is not confirmed for that script.

<a id="rsk-13"></a>
### RSK-13 · Low · Graceful shutdown returns a success status while orders are still open

- Severity: Low. Status: Verified. Category: other.
- Components: crates/runtime (algo_mm_bot live loop)
- Locations: `crates/runtime/src/bin/algo_mm_bot/live.rs:403`, `crates/runtime/src/bin/algo_mm_bot/live.rs:430`, `crates/runtime/src/bin/algo_mm_bot.rs:110`, `docs/architecture/prod-strategy-architecture.md:505`

`cancel_open_orders_for_shutdown` returns `Ok` when the grace time ends with orders still open, and `main` then prints the summary line and returns `ExitCode::SUCCESS`. This applies to a shutdown from a signal, from `--max-messages`, and from the cancel-reject policy, where open orders at the end of the grace time are probable. Monitoring that reads the exit status does not find the orders that stay on the book; only the text `open_orders=N` shows them.

**Impact.** The service manager records a clean stop while orders stay open. The effect is on detection only. The behavior is documented in docs/architecture/prod-strategy-architecture.md:505.

**Evidence.**

- `crates/runtime/src/bin/algo_mm_bot/live.rs:403`: `if open_orders == 0 || Instant::now() >= deadline {` The function returns `Ok` with the summary line at line 404 when the deadline passes with open orders.
- `crates/runtime/src/bin/algo_mm_bot.rs:110`: `ExitCode::SUCCESS` `main` gives a success status for each `Ok` result.

**Recommendation.** In `cancel_open_orders_for_shutdown`, return `Err(CliError::Live(...))` when `open_orders` is more than 0 at the deadline, so that `main` returns a failure status. Write an error entry to the strategy log in `graceful_shutdown`. Make the cancel-reject policy path in `maybe_handle_cancel_reject_policy` return a failure status too.

**Verification.** One verifier examined the weakness and confirmed it at severity low. The verifier added the cancel-reject policy path, which also gives a success status, and limited the fatal-error mitigation to `stop_after_error`.

<a id="rsk-14"></a>
### RSK-14 · Low · HelloTrade, Crystal, and KURU2 startup does not check that the configured market is the market that the instrument names

- Severity: Low. Status: Verified. Category: input-validation.
- Components: crates/config (venue validation); crates/venues/src/hellotrade; crates/venues/src/crystal; crates/venues/src/kuru/v2; crates/runtime (algo_mm_bot startup)
- Locations: `crates/runtime/src/lib.rs:345`, `crates/runtime/src/bin/algo_mm_bot/kuru_live.rs:56`, `crates/venues/src/hellotrade/live.rs:132`, `crates/venues/src/crystal/rpc.rs:88`, `crates/config/src/validation.rs:1136`, `crates/config/src/validation.rs:1481`, `crates/runtime/src/lib.rs:157`, `AGENTS.md:206`

Config validation checks only the venue prefix of `venue.instrument` and that `venue.native_id` (HelloTrade) or `venue.market_address` (Crystal, KURU2) is present, and startup reads the market parameters from that ID or address but keeps the configured instrument name. A wrong pair that passes the tick check makes the Strategy calculate prices from the Feeds of one instrument and send orders to a different market, with fills and position recorded under the wrong instrument. On KURU2, `kuru2_fill_order` matches a stream trade by instrument and venue order ID only, without `maker_account_id`, so with a wrong address it can record trades and removals of other participants as those of the Strategy.

**Impact.** Orders rest or execute in one market at prices from a different instrument, until the position limits and the order caps stop them. The LiveViewer and the post-trade records show the wrong instrument. On KURU2, fills and removals of other participants can be recorded as those of the Strategy.

**Evidence.**

- `crates/venues/src/hellotrade/live.rs:132`: `let instrument = fetch_instrument(&config.market_data_url, &config.native_id).await?;` Startup reads the market by `native_id` only. Line 144 then labels the orders with `config.instrument.clone(),`. No name comparison is between the two.
- `crates/runtime/src/lib.rs:157`: `&& order.venue_order_id.as_ref() == Some(venue_order_id)` The KURU2 stream fill match uses the instrument and the venue order ID. It does not compare `maker_account_id`.

**Recommendation.** At startup, resolve the market definition from the venue with the checked-in naming rule that the recorders use: `kuru2::definition::fetch_definition` in `kuru2_live_venue`, `crystal::definition::fetch_definition` in `build_crystal_live_venue`, and the rule in crates/venues/src/hellotrade/market.rs in the HelloTrade `start`. Refuse to start when the resolved instrument ID is not `venue.instrument`, as the Lighter and Hyperliquid adapters do. For the on-chain venues, also compare the base and quote token addresses with pinned addresses, because the name comes from the token symbol. In `kuru2_fill_order`, require `maker_account_id` to equal the account of the Strategy.

**Verification.** One verifier examined the KURU2 member and confirmed it at severity low with no correction; the verifier noted that the fill match weakness has an effect only together with the wrong address. The HelloTrade and Crystal members have no verdict; the writer of this entry confirmed their cited lines in the code. The claim that a third party can create a look-alike Crystal market is not confirmed and is not used.

<a id="rsk-15"></a>
### RSK-15 · Low · One level update at an extreme price removes the opposite side of a level venue's book, and the Feed stays valid

- Severity: Low. Status: Verified. Category: trust-in-external-data.
- Components: crates/feed (apply_book_update_uncrossed, apply_multi_level_book_update_uncrossed, remove_stale_orders, Feed::from_levels); crates/market_data live stream consumer
- Locations: `crates/feed/src/lib.rs:782`, `crates/feed/src/lib.rs:958`, `crates/feed/src/lib.rs:972`, `crates/feed/src/lib.rs:801`, `crates/feed/src/lib.rs:527`, `crates/feed/src/lib.rs:1559`, `crates/market_data/src/live_consume/canonical.rs:286`

For a level venue, the Feed applies a level update and then uses that level as evidence to remove each opposite level that it crosses. One sell level at price 0 thus removes each bid; the book is then not crossed, the Feed stays valid, and the only report is a WARN log line. The live stream consumer has no check that a price is positive, and `Feed::from_levels` keeps a snapshot level whose price or quantity is not positive.

**Impact.** The reference book of a Strategy is one-sided or has a wrong touch, and no validity hold starts. Signals that read the book go invalid or move, which stops or biases quotes until the venue changes those levels or sends a book image.

**Evidence.**

- `crates/feed/src/lib.rs:782`: `self.remove_stale_orders(update.timestamp, evidence)` `apply_book_update_uncrossed` uses the applied level as crossing evidence with no limit on the price distance.
- `crates/feed/src/lib.rs:972`: `count => self.buy_book.levels.levels_mut().drain(..count).collect(),` `remove_stale_orders` drains each bid that the evidence crosses (lib.rs:958). For a sell level at price 0, this is each bid.

**Recommendation.** Reject a price that is not positive in the flat update parser (crates/market_data/src/live_consume/canonical.rs:286) or in `Feed::apply_book_update`. In `remove_stale_orders` (crates/feed/src/lib.rs:945), limit the price distance or the number of levels that one update can remove; above the limit, leave the book crossed so that the crossed-book hold starts. In `Feed::from_levels`, drop snapshot levels whose price or quantity is not positive.

**Verification.** One verifier examined the weakness and confirmed each code fact at severity low with no correction. The verifier limited the realistic senders to the venue, the recorder, or a publisher on the live stream.

<a id="rsk-16"></a>
### RSK-16 · Low · SIGHUP, SIGQUIT, and a panic stop the strategy process and send no cancels

- Severity: Low. Status: Verified. Category: risk-control-bypass.
- Components: crates/runtime (algo_mm_bot); crates/venues (evm live worker, KURU2 client)
- Locations: `crates/runtime/src/bin/algo_mm_bot.rs:97`, `crates/runtime/src/bin/algo_mm_bot.rs:107`, `crates/runtime/src/bin/algo_mm_bot/live.rs:96`, `crates/venues/src/evm/live.rs:157`, `crates/venues/src/kuru/mod.rs:879`, `docs/operations/live-strategies.md:281`, `docs/operations/users-and-permissions.md:89`

`install_shutdown_signal_handlers` installs handlers for SIGINT and SIGTERM only, and `main` has no panic hook and no `catch_unwind`. A SIGHUP from the end of an operator terminal session, a SIGQUIT, or a panic on the main thread thus stops the strategy process without `graceful_shutdown`, and the on-chain venue workers send no cancel when their command queue closes. Open orders stay on the book with no process in control, and the documented unit has `Restart=no`, so the startup cancel of the next run is not automatic.

**Impact.** Open orders stay on the venue at their last prices. The Feed validity checks, the drawdown check, and the position limits no longer apply to them until an operator cancels them or starts the Strategy again. The code uses no venue dead man's switch.

**Evidence.**

- `crates/runtime/src/bin/algo_mm_bot.rs:97`: `signal(SIGINT, handle_shutdown_signal);` Line 98 installs the same handler for SIGTERM. No other signal has a handler.
- `crates/venues/src/evm/live.rs:157`: `Err(RecvTimeoutError::Disconnected) => return,` The shared on-chain worker returns with no cancel when the strategy drops the venue in a panic unwind.

**Recommendation.** In `install_shutdown_signal_handlers`, handle SIGHUP and SIGQUIT with `handle_shutdown_signal`. Catch a panic of the live loop in `main` or `run` and run `graceful_shutdown`. Make the on-chain worker in crates/venues/src/evm/live.rs and the KURU2 client `Drop` cancel open orders when the queue closes. Use a venue dead man's switch where the venue has one, and add an alert for a strategy unit that exits with a failure.

**Verification.** One verifier examined the signal member and confirmed it at severity low with no correction, including the panic path for the on-chain venues. The panic member has no verdict; the writer of this entry confirmed its cited lines.

<a id="rsk-17"></a>
### RSK-17 · Low · A single-level Quoter in cancel_and_submit mode examines one order for each side, so an order whose cancel the venue rejects stays without control

- Severity: Low. Status: Verified. Category: risk-control-bypass.
- Components: Quoter::sync_limit_side; preferred_resting_order; OrderManager::cancel_one; Live cancel-reject policy
- Locations: `crates/actors/src/quoter.rs:253`, `crates/actors/src/quoter.rs:326`, `crates/actors/src/lib.rs:36`, `crates/execution/src/manager.rs:442`, `crates/execution/src/transitions.rs:85`, `crates/strategy/src/cancel_recovery.rs:22`, `crates/runtime/src/bin/algo_mm_bot/live.rs:537`

In `cancel_and_submit` mode (the default) with one level, a reprice sends a cancel and a submit as independent requests. When the venue rejects the cancel and accepts the submit, the old order becomes `Resting` again and the side has two orders, but `sync_limit_side` examines only the one order that `preferred_resting_order` returns and `cancel_one` cancels only one order. Each more rejected cancel adds one order to the side, and the live cancel-reject policy counts rejects for each order, so rejects for different orders do not get to its limit of 3.

**Impact.** The side has more resting quantity than `quantity`, and one order can have an old price. One sweep can fill all of them. The extra exposure is limited to some extra orders of `quantity`, because the position limit cancels the full side when the position gets to its maximum.

**Evidence.**

- `crates/actors/src/quoter.rs:253`: `let resting = preferred_resting_order(&ctx.resting_orders, side);` `sync_limit_side` checks the price and the quantity of this one order only. The comment at quoter.rs:279 says that a side can hold more than one order even with a single level.
- `crates/execution/src/transitions.rs:85`: `OrderStatus::Resting` A rejected cancel sets the order to `Resting` again, and `CancelRecovery` acts only for `BatchRolledBack` (crates/strategy/src/cancel_recovery.rs:22).

**Recommendation.** In `Quoter::sync_limit_side` (crates/actors/src/quoter.rs:253), cancel each cancelable order of the side other than the order that the Quoter keeps, as `cancel_stale_orders` does for `submit_then_cancel`. Also evaluate the side again on a `CancelRejected` event in single-level `cancel_and_submit` mode.

**Verification.** One verifier examined the weakness and confirmed each cited location at severity low with no correction. The verifier added that production venue adapters emit `CancelRejected` for a single cancel request, so a malicious venue is not necessary.

<a id="rsk-18"></a>
### RSK-18 · Low · OrderManager ignores a late fill for a pruned order without a log line, and event timestamps from the venue control the pruning

- Severity: Low. Status: Verified. Category: trust-in-external-data.
- Components: crates/execution OrderManager (apply_order_event, prune_ended_unfilled, was_pruned); crates/strategy engine (order event cycle); crates/venues order entry adapters (event timestamps)
- Locations: `crates/execution/src/manager.rs:261`, `crates/execution/src/manager.rs:336`, `crates/execution/src/manager.rs:312`, `crates/execution/src/manager.rs:159`, `crates/strategy/src/engine.rs:709`, `crates/venues/src/hyperliquid/orders.rs:659`, `crates/venues/src/hyperliquid/orders.rs:832`, `crates/venues/src/lighter/orders/updates.rs:321`

The OrderManager prunes an ended order with the timestamp of the event that the venue supplies, and adapters use 0 when the venue omits the field. A timestamp of 0 causes an early prune, and a far-future timestamp on an ending event blocks the queue so the order map grows. A later Filled event for a pruned order returns Ok(None) with no log line and no position change, so the position of the Strategy can drift from the venue. The Hyperliquid, Lighter, and HelloTrade adapters stop with a fatal error when a fill names an order that the adapter no longer tracks, so the silent path occurs only when the adapter still tracks an order that the OrderManager pruned.

**Impact.** A late fill does not change the position of the Strategy, and no strategy log line records it. With a blocked queue, the order map grows without limit during a long run. The response record of the event is still written.

**Evidence.**

- `crates/execution/src/manager.rs:261`: `if !self.orders.contains_key(&internal_order_id) && self.was_pruned(&internal_order_id) {` The next line returns Ok(None). No log line and no error result for a Filled event.
- `crates/execution/src/manager.rs:336`: `if ended_at.saturating_add(PRUNED_ORDER_RETENTION_NS) > now {` Both ended_at and now are event timestamps from the venue. The loop stops at the first entry that is not old, so one far-future entry blocks the queue.

**Recommendation.** Pass the local receive time, not event.timestamp(), to prune_ended_unfilled and to the ended_unfilled entry in apply_order_event. Return an error or write an error line when a Filled event arrives for an order that was_pruned accepts. Limit the ended_unfilled queue by count.

**Verification.** One verifier examined the weakness and confirmed all quotes and the severity low. The verifier corrected the attack path: three adapters stop with a fatal error for a fill of an order that they do not track, so the silent drop is narrow. The verifier added manager.rs:159 and a second adapter that uses 0 for an absent timestamp.

<a id="rsk-19"></a>
### RSK-19 · Low · Signals report a number that is not finite as valid, and the drawdown limits do not operate while the PnL mark is NaN

- Severity: Low. Status: Verified. Category: risk-control-bypass.
- Components: crates/signals (MutableSignalState::set_value_and_validity, SignalContext::valid_number, Expression, LinearCombination, Cond, Hold, Accumulator, BookField, book price Signals, trade impulse Signals); crates/strategy (StrategyEngine::pnl_mark_values_from, StrategyRuntime::value_for_positions, StrategyState::mark_to_position_value_at); crates/actors (ActorContext::fair_value_number, Quoter maintained_inner_index)
- Locations: `crates/signals/src/lib.rs:1146`, `crates/strategy/src/state.rs:192`, `crates/strategy/src/state.rs:181`, `crates/strategy/src/engine.rs:1207`, `crates/strategy/src/runtime.rs:437`, `crates/signals/src/signals/expression.rs:188`, `crates/actors/src/quoter/levels.rs:234`, `crates/actors/src/lib.rs:137`

`set_value_and_validity` marks each `Some` value as valid, so a Signal type without its own finite check (for example an `Expression` that divides by zero) reports NaN or infinity as a valid value. `pnl_mark_values_from` reads only `is_valid`, and the comparisons `pnl > high_water_mark` and `drawdown >= threshold` in `mark_to_position_value_at` are false for NaN, so `drawdown_reduce` and `drawdown_shutdown` do not change the Strategy mode while the PnL mark is NaN. If the first valid mark is NaN, `starting_position_value` keeps NaN for the full run, and a Quoter with more than one level keeps resting orders at old prices while its fair value is NaN.

**Impact.** While the PnL mark is NaN, a loss does not move the Strategy to `ReducePosition` or `Stopped` mode, and the strategy process gives no error. A multi-level Quoter can be filled at old prices during that time; position limits and `ExecutionLimits::check` stay in effect. One infinite mark gives an infinite high-water mark and a false `ReducePosition` or `Stopped` mode, which an operator can clear with the `ResetHighWaterMark` and `SetMode` control commands; these commands do not repair a NaN start value.

**Evidence.**

- `crates/signals/src/lib.rs:1146`: `Some(value) => (value, true),` Each `Some` value becomes valid. No finite check exists in `set_number_and_validity` or `set_value_and_validity`.
- `crates/strategy/src/state.rs:192`: `&& drawdown >= self.drawdown_params.drawdown_shutdown` The comparison is false for a NaN drawdown, so the mode does not change. The `drawdown_reduce` comparison at line 200 has the same form.

**Recommendation.** In `MutableSignalState::set_number_and_validity` (crates/signals/src/lib.rs:1138), report invalid for a number that is not finite. In `StrategyEngine::pnl_mark_values_from` and `ActorContext::fair_value_number`, refuse a number that is not finite and positive, so that a bad mark goes to `mark_invalid_pnl_marks` and pauses the Strategy. In `mark_to_position_value_at`, refuse a `position_value` or `starting_position_value` that is not finite and set `Stopped` mode. Make the `min` and `max` Expression functions return NaN when an argument is NaN, and write this in the Expression documentation.

**Verification.** Two verifiers examined one member and confirmed each code step; the two other members have no verdict, and this entry uses only their statements that the code supports. One verifier gave medium and one gave low; this entry uses low, because the live stream path needs publish access that already gives a larger impact. The verifiers corrected these points: the primary risk is an operator Expression without a guard, the infinite high-water mark is not permanent because `ResetHighWaterMark` exists, a Starting positions entry of quantity zero is sufficient for the NaN first mark, and the multi-level Quoter keeps orders only when an inner order rests on the price grid.

<a id="rsk-20"></a>
### RSK-20 · Low · Some config sections accept unknown keys, and all sections accept duplicate keys without an error

- Severity: Low. Status: Verified. Category: input-validation.
- Components: crates/config deserialization; crates/signals parameter readers; algo_mm_bot config load
- Locations: `crates/config/src/lib.rs:780`, `crates/config/src/lib.rs:1048`, `crates/config/src/lib.rs:1084`, `crates/config/src/validation.rs:1549`, `crates/signals/src/lib.rs:1221`, `crates/runtime/src/bin/algo_mm_bot.rs:191`, `crates/config/src/lib.rs:228`, `crates/config/src/actor_config.rs:27`

`PostTradeConfig`, `SignalConfig`, `GlobalPositionProjectorConfig`, `SamplerConfig`, `LookaheadConfig`, and `FeedConfig` keep extra keys in a flattened map, and the signal builders use the default when an optional name is absent. A key with a spelling error is thus silent; for example, a wrong spelling of `max_depth_bps` on a PriceForNotional signal removes the depth limit (crates/signals/src/signals/price_for_notional.rs:71). The load path also parses the runtime file and the strategy file into `serde_json::Value`, which keeps the last value of a repeated key, so a later duplicate of a limit takes effect with no error.

**Impact.** A setting that the author thinks is active is not active. A reviewer can read one value of a limit while a later duplicate is in effect, which makes a change harder to see in a review.

**Evidence.**

- `crates/signals/src/lib.rs:1221`: `None => Ok(None),` `optional_f64_param` returns no value when the name is absent, and no check refuses unknown signal parameter names.
- `crates/runtime/src/bin/algo_mm_bot.rs:191`: `serde_json::from_str::<Value>(input).map_err(algo_mm_config::ConfigError::from)?;` `inject_runtime_strategy` converts the config to `Value` before the typed structures see it, so they cannot give a duplicate field error.

**Recommendation.** Refuse unknown keys in `validate_post_trade` and `validate_feeds`, and for projectors, samplers, and lookaheads. Give each signal type a list of permitted parameter names, as `KURU2_PARAMS` does for the venue, and check it when the signal is built. In `inject_runtime_strategy` (crates/runtime/src/bin/algo_mm_bot.rs:189), detect a repeated key in the two files before the conversion to `Value`.

**Verification.** One verifier examined the weakness and confirmed each cited location at severity low with no correction. The verifier gave the last-value behavior of a `serde_json::Value` map from the known behavior of the library, because the library source was not available for inspection.

<a id="rsk-21"></a>
### RSK-21 · Low · The Feed accepts a price or quantity that is not finite, and a NaN price corrupts the book while the Feed stays valid

- Severity: Low. Status: Verified. Category: input-validation.
- Components: crates/feed (level_order, level_search, sorted_levels, set_found_level_quantity, Feed::from_levels, Feed::is_crossed); crates/market_data live_consume (optional_f64, the field-by-field update parser); crates/engine (Feeds::is_valid_at, apply_book_snapshot)
- Locations: `crates/feed/src/lib.rs:1491`, `crates/feed/src/lib.rs:1503`, `crates/feed/src/lib.rs:1498`, `crates/feed/src/lib.rs:1556`, `crates/feed/src/lib.rs:615`, `crates/market_data/src/live_consume.rs:917`, `crates/engine/src/feeds.rs:104`, `crates/engine/src/market_data_engine.rs:978`

The field-by-field update parser reads a number that is sent as a string with `str::parse::<f64>`, which accepts `NaN` and `inf`, and the Feed has no finite check. `level_order` gives `Ordering::Equal` for each comparison with NaN, so a NaN price in a BookDelta changes, removes, or inserts the wrong level, and `is_crossed` is false for NaN, so the Feed stays valid. A NaN price in a book snapshot also gives `sort_by` a comparison that is not a total order, which the standard library says can cause a panic, and the strategy process has no panic hook to send the shutdown cancels.

**Impact.** The confirmed result is a book with wrong levels and a Feed that stays valid, so no Feed hold or cancel occurs. A possible second result is a panic of the strategy process, which leaves resting orders on the venue until an operator restarts the process. The same publisher can already replace a book with finite false prices, so this weakness adds only the process stop and a corruption that is harder to see.

**Evidence.**

- `crates/feed/src/lib.rs:1491`: `order.unwrap_or(Ordering::Equal)` `level_order` makes NaN equal to each price. The sort at line 1503 and the binary search at line 1498 use this comparison.
- `crates/market_data/src/live_consume.rs:917`: `.parse::<f64>()` `optional_f64` parses a string number with no finite check. Rust accepts `NaN` and `inf` here.

**Recommendation.** In `Feed::from_levels` and in each Feed apply function that calls `level_search` or `set_found_level_quantity`, refuse a price that is not finite or not positive and a quantity that is not finite: drop the update and mark the Feed invalid. Use `f64::total_cmp` in `level_order`. In `optional_f64` in crates/market_data/src/live_consume.rs, return an error for a parsed string that is not finite. Put the primary check in the Feed, because replay does not use the string parser.

**Verification.** Two verifiers examined the weakness and confirmed the missing finite check, the wrong-level change, and the Feed that stays valid. One verifier gave medium and one gave low; this entry uses low, because the necessary publish access already permits a forged book with finite prices. The verifiers corrected the panic to probable and not proven (no Rust run), did not trace the replay path from a crafted Segment, and reduced the infinite quantity sum to a note with no shown impact.

<a id="rsk-22"></a>
### RSK-22 · Low · The first PnL mark and stateful Signals take values from a Feed that is not valid, because source Signals do not read Feed validity

- Severity: Low. Status: Verified. Category: trust-in-external-data.
- Components: crates/signals (Midpoint, BookField, book price Signals, EMA); crates/strategy (StrategyEngine::collect_cycle_from, StrategyState::mark_to_position_value_at); crates/engine (Feeds::is_valid_at)
- Locations: `crates/strategy/src/engine.rs:858`, `crates/strategy/src/engine.rs:882`, `crates/strategy/src/state.rs:181`, `crates/signals/src/signals/midpoint.rs:71`, `crates/signals/src/signals/ema.rs:88`, `crates/engine/src/feeds.rs:104`, `crates/feed/src/lib.rs:480`, `docs/architecture/feed-validity.md:42`

No file in crates/signals reads Feed validity, so source Signals such as Midpoint report a valid value from a Feed that is not yet seeded, stale, gapped, or crossed in depth. `collect_cycle_from` marks PnL before it reads `feeds_valid`, and the first valid mark sets `starting_position_value` one time, so a mark from a partial book gives a constant PnL error for the full run. This is a documented design decision with a bounded effect: a negative error can cause a false `ReducePosition` or `Stopped` mode, and a stateful Signal such as EMA keeps samples from the invalid period for a time.

**Impact.** The reported PnL has a constant error of the Starting position times the difference between the true price and the partial-book price. When the error is negative and larger than a drawdown limit, the Strategy goes to `ReducePosition` or `Stopped` mode without a real loss; an operator can recover with the `ResetHighWaterMark` and `SetMode` control commands. The drawdown control fails closed: a positive error moves the PnL and the high-water mark together, so no risk control is disabled and no direct fund loss follows.

**Evidence.**

- `crates/strategy/src/engine.rs:858`: `let metrics = self.mark_to_pnl_mark_values(pnl_mark_values.as_ref(), timestamp);` The PnL mark occurs before the `if !feeds_valid {` check at line 882. The comment at lines 880-881 says that this order is intended.
- `crates/strategy/src/state.rs:181`: `self.starting_position_value = starting_position_value;` The first valid mark sets the PnL baseline one time (lines 179-184). No later mark writes it again.

**Recommendation.** In `StrategyEngine::collect_cycle_from`, take the first PnL mark (the write of `starting_position_value` in `mark_to_position_value_at`) only when the `feeds_valid` argument at crates/strategy/src/engine.rs:852 is true. Reset or hold stateful Signals such as EMA while their Feed is invalid, for example by passing the validity of each Feed to the signal graph. Tell Signal authors in docs/concepts/signal-callbacks.md that callbacks operate on Feeds that are not valid.

**Verification.** Two verifiers examined the weakness, confirmed each code step, and both changed the severity from medium to low. They removed the claim that a too-high high-water mark is a hazard, stated that the mark on invalid Feeds is a documented decision, and stated that the mode effect is recoverable with control commands and gives no realistic attacker a gain.

<a id="rsk-23"></a>
### RSK-23 · Low · Thirty level updates of any kind make a Feed valid, so a market participant can select the book that a new consumer starts with

- Severity: Low. Status: Verified. Category: trust-in-external-data.
- Components: crates/feed (Feed::record_level_update, LEVEL_UPDATES_TO_SEED); crates/engine (SourceExchange::feed_waits_for_a_snapshot)
- Locations: `crates/feed/src/lib.rs:689`, `crates/feed/src/lib.rs:42`, `crates/engine/src/market_data.rs:221`, `crates/engine/src/market_data_engine.rs:1488`, `docs/concepts/market-data.md:92`, `docs/architecture/feed-validity.md:94`

A Feed for Bybit, Coinbase, Lighter, or OKX becomes valid after 30 level updates of any kind. A removal, a repeat of one price, and one message with 30 changes all count, and no check compares the seeded book with a venue book image. A market participant who places and cancels small orders on a quiet book can thus set the best bid and ask that a Strategy sees for a short time after it starts.

**Impact.** For a short time after a start, the Strategy can price orders from a book that holds only the levels that changed after the consumer connected. A valid Feed can also be empty or one-sided. The same gap occurs with no attacker on a quiet book.

**Evidence.**

- `crates/feed/src/lib.rs:689`: `if self.level_updates_seed && self.level_updates >= LEVEL_UPDATES_TO_SEED {` The count at line 688 increases for each level update with no condition. The next line sets the Feed valid.
- `crates/engine/src/market_data.rs:221`: `Self::Bybit | Self::Coinbase | Self::Lighter | Self::Okx | Self::Other(_) => false,` These venues do not wait for a book image. Their Feeds seed from the count of level updates.

**Recommendation.** Make the Coinbase, OKX, and Lighter recorders publish a book image each minute, then return true for these venues in SourceExchange::feed_waits_for_a_snapshot. If the count stays, change Feed::record_level_update to count distinct prices with a quantity above zero on each side, and require a minimum time before the Feed becomes valid.

**Verification.** One verifier examined the weakness and confirmed all quotes and the severity low. The verifier added that a removal for a price that the book does not hold also counts, and that the documentation records the gap as a known limit.

<a id="rsk-24"></a>
### RSK-24 · Low · An order event cycle uses the venue timestamp as the current time for reject cooldowns, rate-limit waits, and the PnL mark resume delay

- Severity: Low (as reported). Status: Not verified. Category: trust-in-external-data.
- Components: Strategy engine (crates/strategy) and the venue adapters for Hyperliquid, Lighter, HelloTrade, Perpl, and Crystal (crates/venues)
- Locations: `crates/strategy/src/engine.rs:709`, `crates/strategy/src/engine.rs:733`, `crates/strategy/src/engine.rs:755`, `crates/strategy/src/engine.rs:757`, `crates/strategy/src/engine.rs:792`, `crates/strategy/src/engine.rs:806`, `crates/strategy/src/state.rs:332`, `crates/strategy/src/submit_reject_policy.rs:211`

**Impact.** A venue or an RPC node can end the reject cooldowns, the rate-limit waits of all venues of the Strategy, and the PnL mark resume delay before their time, or can hold one side of the Strategy without quotes. In a Strategy with two venues, one venue removes the rate-limit wait for the other venue, and the Strategy sends requests that the second venue then refuses again. The direct effect has a limit: the throttles are not the drawdown limits, cancels are not blocked (each RateLimited event uses the host clock), and the reject count limits and the rate-limit step limit still put the Strategy in `Stopped` mode.

**Evidence.**

- `crates/strategy/src/engine.rs:709`: `` `let timestamp = event.timestamp();` crates/strategy/src/engine.rs:733 `let action = policy.record_rejected_order(&order, reason, timestamp);` crates/strategy/src/engine.rs:755 `.release_after_order_event(timestamp, &self.order_manager);` crates/strategy/src/engine.rs:792 `order_requests = self.apply_order_intents(order_intents.clone(), timestamp)?;` crates/strategy/src/engine.rs:806 `let metrics = self.mark_to_fair_value_from(fair_values, timestamp);` crates/strategy/src/state.rs:332-333 `let valid_since = self.pnl_marks_valid_since.get_or_insert(timestamp); timestamp.saturating_sub(*valid_since) >= self.drawdown_params.pnl_mark_resume_delay_ns` crates/strategy/src/rate_limit_backoff.rs:230-231 `if backoff.until.is_some_and(|until| until <= now) { backoff.until = None;` crates/strategy/src/submit_reject_policy.rs:211 `timestamp.saturating_add(self.config.same_intent_cooldown_ns),` crates/venues/src/hyperliquid/orders.rs:659-661 `let timestamp = update["statusTimestamp"].as_u64().map_or(0, |ms| ms * 1_000_000);` crates/venues/src/hyperliquid/orders.rs:832 `timestamp: fill["time"].as_u64().map_or(0, |ms| ms * 1_000_000),` crates/venues/src/lighter/orders/updates.rs:321 `let timestamp = trade["timestamp"].as_u64().map_or(0, |ms| ms * 1_000_000);` crates/venues/src/hellotrade/orders.rs:521 `let timestamp = report["eventTimestamp"].as_u64().unwrap_or_default();` crates/venues/src/evm/transport.rs:632-633 `let timestamp = parse_hex_u64(string(&header, "timestamp")?)? .checked_mul(1_000_000_000)` Related finding: execution-feed-12 (it covers only the pruning of ended orders, engine.rs:792 into manager.rs:334). ``

**Recommendation.** Use the host clock (monotonic where possible) as the current time for each cycle, also for order event cycles. Keep the venue timestamp only as data in the order event and the post-trade records. In the adapters, use the host receive time when the venue field is absent, and refuse or clamp a venue time that differs from the host clock by more than a small limit.

**Verification.** No verifier examined this report.

<a id="rsk-25"></a>
### RSK-25 · Low · Feed age, feed silence, hold timers, and trading hours use the wall clock, so a clock step hides stale and silent Feeds

- Severity: Low (as reported). Status: Not verified. Category: risk-control-bypass.
- Components: strategy process live loop (crates/runtime/src/bin/algo_mm_bot)
- Locations: `crates/runtime/src/bin/algo_mm_bot.rs:832`, `crates/runtime/src/bin/algo_mm_bot/live.rs:105`, `crates/runtime/src/bin/algo_mm_bot/feed_silence.rs:105`, `crates/runtime/src/bin/algo_mm_bot/feed_silence.rs:121`, `crates/runtime/src/bin/algo_mm_bot.rs:1607`, `crates/runtime/src/bin/algo_mm_bot.rs:1789`, `crates/engine/src/market_data_engine.rs:1251`, `crates/strategy/src/state.rs:223`

**Impact.** For the size of the step, the silent-feed control and the on-chain stale-feed control do not operate, clocked Signals do not change, and the trading hours window is wrong. The Strategy can quote against old prices during this time. A forward step only causes holds and cancels, which is safe, but it releases a gap hold early.

**Evidence.**

- `crates/runtime/src/bin/algo_mm_bot.rs:832-833`: `` `fn now_timestamp_ns() -> u64 { SystemTime::now()` ``
- `crates/runtime/src/bin/algo_mm_bot/live.rs:105-106`: `` `let now = now_timestamp_ns(); let event_runs = live_event_due(runtime.next_timed_event_ns(), now)` ``

**Recommendation.** Measure feed silence, gap holds, and timed-event due times with a monotonic clock (Instant or CLOCK_MONOTONIC). Use the wall clock only for trading hours and for the comparison with venue or block time. Detect a difference between the wall clock change and the monotonic clock change above a small limit, then hold all Feeds and write an error. State in the deployment docs that the prod host must use an authenticated time source.

**Verification.** No verifier examined this report.

<a id="rsk-26"></a>
### RSK-26 · Info · Live trading starts with optional order caps and an optional short limit, and an explicit drawdown limit of 0 turns the drawdown stop off, with no warning

- Severity: Info. Status: Verified. Category: configuration-default.
- Components: crates/config venue and strategy validation; crates/execution ExecutionLimits; crates/strategy StrategyRuntime short limit and drawdown limits; docs/operations/live-strategies.md example config
- Locations: `crates/config/src/validation.rs:1112`, `crates/execution/src/limits.rs:10`, `crates/runtime/src/worker_venue.rs:52`, `crates/strategy/src/runtime.rs:742`, `crates/config/src/lib.rs:803`, `crates/config/src/validation.rs:1751`, `crates/strategy/src/state.rs:383`, `docs/operations/live-strategies.md:206`

The venue order caps `max_order_quantity` and `max_order_quote_notional` and the strategy field `max_short_position` are optional, and an absent value applies no limit. Config validation refuses a missing `drawdown_reduce` or `drawdown_shutdown`, but it accepts an explicit 0, which turns that limit off. Live start prints no warning for a limit that is off, and the multi-venue example in the operations guide shows no order caps, thus an external developer who copies it trades with no per-order size limit.

**Impact.** A Strategy can trade with no size limit for one order, no short limit, and no drawdown stop. The limits also do not compare the order price with the market, because `ExecutionLimits::check` examines only the quantity and the quote notional (crates/execution/src/limits.rs:39, crates/execution/src/limits.rs:58). No attack path comes from this gap alone.

**Evidence.**

- `crates/config/src/validation.rs:1112`: `/// The per-order caps every live venue enforces; unset leaves one unchecked.` `validate_order_caps` examines a cap only when it is set (crates/config/src/validation.rs:1122). `guard` passes the optional values to `ExecutionLimits` (crates/runtime/src/worker_venue.rs:62).
- `crates/strategy/src/runtime.rs:742`: `let Some(max_short_position) = self.state.max_short_position else {` The next line returns the order intent with no check when the short limit is absent. `threshold_enabled` is false for 0 (crates/strategy/src/state.rs:384).

**Recommendation.** In `validate_order_caps` (crates/config/src/validation.rs:1113), make `max_order_quantity` and `max_order_quote_notional` mandatory for the live execution mode, or require an explicit value that means no limit. At live start, write one warning line to the strategy log for each limit that is 0 or absent: the two drawdown limits, `max_short_position`, and the two order caps. Add the two order caps to the example at docs/operations/live-strategies.md:206. As an added control, add a price limit to `ExecutionLimits::check` that refuses an order whose price is more than a configured distance from the best bid and ask.

**Verification.** One verifier examined the drawdown and short-limit member and confirmed it with changes; four members with the same root cause have no verdict. The verifier corrected the claim that an omitted drawdown limit starts live trading: validation refuses it, and only an explicit 0 turns the limit off. The verifier decreased the severity to info. The writer of this entry confirmed the optional order caps in the code.

<a id="rsk-27"></a>
### RSK-27 · Info · The Aggressor does not decrease an IOC to the remaining position limit, but the documentation says that it does

- Severity: Info. Status: Verified. Category: other.
- Components: crates/actors Aggressor order quantity (helpers.rs); docs/concepts/actors/aggressor.md
- Locations: `crates/actors/src/helpers.rs:214`, `crates/actors/src/helpers.rs:176`, `crates/actors/src/aggressor.rs:68`, `docs/concepts/actors/aggressor.md:70`, `docs/concepts/actors/aggressor.md:86`, `docs/concepts/actors/aggressor.md:13`

The Aggressor sends the full `quantity` in each mode other than `ReducePosition`, and it stops the entry side only when the iterations are at the threshold. A position immediately below `iterations_max` thus goes past the limit by almost one `quantity` when one more IOC fills. The Aggressor documentation says that the IOC quantity has a position-limit trim and that a burst of IOCs cannot move the position past the limit.

**Impact.** With the default limits, the position can go past `iterations_max` by almost one `quantity`. The overshoot is larger when `iterations_max_with_inflights` is larger than `iterations_max`. The defect is a difference between the documentation and the code.

**Evidence.**

- `crates/actors/src/helpers.rs:214`: `if mode != StrategyMode::ReducePosition {` `clipped_quantity` returns the full `quantity` on the next line. The code has a reduce-only trim only.
- `docs/concepts/actors/aggressor.md:70`: `` - IOC quantity is `quantity`, less any position-limit or reduce-only trim. `` The code has no position-limit trim. Lines 13 and 86 to 88 say that a burst of IOCs cannot carry the position past the limit.

**Recommendation.** In `clipped_quantity` (crates/actors/src/helpers.rs:213), decrease the IOC quantity to the remaining capacity to `iterations_max`. As an alternative, correct the statements at docs/concepts/actors/aggressor.md:13, docs/concepts/actors/aggressor.md:70, and docs/concepts/actors/aggressor.md:86 to say that the position can go past the limit by less than one `quantity`.

**Verification.** One verifier examined the weakness and confirmed each quote, each line number, and the severity info. The verifier added docs/concepts/actors/aggressor.md:13 as a location, because it has the same incorrect statement.
