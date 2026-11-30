# Risk limits, order logic, and config

This file has the findings with the prefix `RSK` of the security review of commit `471d225f`. [README.md](README.md) has the summary, the method, and the meaning of each field.

| ID | Severity | Status | Finding |
| --- | --- | --- | --- |
| [RSK-01](#rsk-01) | High | Not verified | Actors use fair value with no price bound against the book of the traded instrument |
| [RSK-02](#rsk-02) | Medium | Verified | A Feed that loses its seed after it was valid holds the Actors but cancels no open order |
| [RSK-03](#rsk-03) | Medium | Verified | One far order or one very small order moves PriceForSize and PriceForNotional, because the default book walk has no depth limit and the depth limit starts at the best level |
| [RSK-04](#rsk-04) | Medium | Verified | The order manager does not compare the price or the fee of a fill with the order |
| [RSK-05](#rsk-05) | Medium | Verified | A batch that fails before the send leaves cancels marked as sent, and the shutdown that follows does not cancel those orders |
| [RSK-06](#rsk-06) | Low | Verified | A change to a cancel-only mode cancels open orders only through Actor callbacks, and some cycles do not run the callbacks |
| [RSK-07](#rsk-07) | Low | Verified | A very large shutdown_grace_secs passes validation and makes graceful shutdown panic before it sends a cancel |
| [RSK-08](#rsk-08) | Low | Verified | A zero drawdown threshold passes validation and disables the PnL monitor, and the reference pages do not say so |
| [RSK-09](#rsk-09) | Low | Verified | Config validation gives no upper limit for the exit skews, `num_levels`, and other numeric fields |
| [RSK-10](#rsk-10) | Low | Verified | Graceful shutdown returns a success status while orders are still open |
| [RSK-11](#rsk-11) | Low | Verified | HelloTrade, Crystal, and KURU2 startup does not check that the configured market is the market that the instrument names |
| [RSK-12](#rsk-12) | Low | Verified | One level update at an extreme price removes the opposite side of a level venue's book, and the Feed stays valid |
| [RSK-13](#rsk-13) | Low | Verified | SIGHUP, SIGQUIT, and a panic stop the strategy process and send no cancels |
| [RSK-14](#rsk-14) | Low | Verified | The PnL monitor accepts a PnL mark that is not finite, and the drawdown limits then do not operate |
| [RSK-15](#rsk-15) | Low | Verified | A single-level Quoter in cancel_and_submit mode examines one order for each side, so an order whose cancel the venue rejects stays without control |
| [RSK-16](#rsk-16) | Low | Verified | OrderManager ignores a late fill for a pruned order without a log line, and event timestamps from the venue control the pruning |
| [RSK-17](#rsk-17) | Low | Verified | Some config sections accept unknown keys, and all sections accept duplicate keys without an error |
| [RSK-18](#rsk-18) | Low | Verified | Source Signals do not read Feed validity, so the first PnL mark and stateful Signals keep values from a Feed that is not valid |
| [RSK-19](#rsk-19) | Low | Verified | The Feed accepts prices and quantities that are not finite; a NaN price can panic the sort of a book snapshot or corrupt the book while the Feed stays valid |
| [RSK-20](#rsk-20) | Low | Verified | Thirty level updates of any kind make a Feed valid, so a market participant can select the book that a new consumer starts with |
| [RSK-21](#rsk-21) | Low | Not verified | A config can stop the process: the Expression parser and the dependency sort have no recursion limit, and TimeClock accepts an interval of 1 ns |
| [RSK-22](#rsk-22) | Low | Not verified | Clocked and held Signals stay valid when an input is invalid, have no age limit, and start again from one sample after a reset |
| [RSK-23](#rsk-23) | Low | Not verified | EMA Signals sample again on each dependency change while the clock or weight is not zero, so a market participant controls the number of samples |
| [RSK-24](#rsk-24) | Info | Verified | Live trading starts with optional order caps and an optional short limit, and an explicit drawdown limit of 0 turns the drawdown stop off, with no warning |
| [RSK-25](#rsk-25) | Info | Verified | The Aggressor does not decrease an IOC to the remaining position limit, but the documentation says that it does |

<a id="rsk-01"></a>
### RSK-01 · High · Actors use fair value with no price bound against the book of the traded instrument

- Severity: High (as reported). Status: Not verified. Category: input-validation.
- Components: Actors (ActorContext::fair_value_number, Aggressor, Quoter), Engine level update handling, strategy risk gates
- Locations: `crates/actors/src/lib.rs:137`, `crates/actors/src/aggressor.rs:41`, `crates/actors/src/aggressor.rs:42`, `crates/actors/src/helpers.rs:248`, `crates/actors/src/quoter.rs:193`, `crates/actors/src/quoter/levels.rs:240`, `crates/engine/src/market_data_engine.rs:1111`, `crates/signals/src/signals/midpoint.rs:69`

**Attacker.** A party that controls or changes an input of the valuation: a malicious or compromised reference venue stream, data vendor, relay, or RPC node; a publisher on the live stream (each local process when NATS has no authentication); or a market participant that moves a thin reference book or pool with real trades. To get the money, the attacker also trades on the venue of the strategy.

**Preconditions.** The strategy is in `Normal` or `ReducePosition` mode. It has an Aggressor, or a Quoter without `post_only`, or the attacker also controls the Feed of the traded instrument. `max_order_quote_notional` is not set, or the false price stays below it.

**Attack path.**

1. The attacker changes an input of the valuation. Examples: a forged level update for the reference instrument, a venue stream that sends false prices, real trades that move a thin reference pool.
2. The Feed stores each price without a check. For a level venue, `apply_book_update` uses `apply_book_update_uncrossed` (crates/engine/src/market_data_engine.rs:1103-1111). A new bid above the asks removes these asks (crates/feed/src/lib.rs:776-783). The book is then not crossed, so `Feeds::is_valid_at` stays true (crates/engine/src/feeds.rs:102-105) and the crossed-book cancel does not start.
3. `Midpoint` is valid for each positive pair that is not crossed, also for an infinite ask price (crates/signals/src/signals/midpoint.rs:67-74). `Expression` divides without a check (crates/signals/src/signals/expression.rs:188). `set_value_and_validity` marks each value valid (crates/signals/src/lib.rs:1145-1151).
4. `ActorContext::fair_value_number` returns the number when `is_valid` is true (crates/actors/src/lib.rs:133-138). It does not check that the number is finite, positive, or near the book.
5. The Aggressor computes `buy_limit` and `sell_limit` from the fair value only (crates/actors/src/aggressor.rs:41-42). `executable_sell` returns the limit when the best bid is at or above it (crates/actors/src/helpers.rs:245-249). The Aggressor sends an IOC for the full `quantity` at this limit (aggressor.rs:94-110). A Quoter prices its quotes from the fair value in the same way (crates/actors/src/quoter.rs:192-203).
6. `gate_intent` checks the strategy mode and the side only (crates/strategy/src/runtime.rs:692-734). `submit_order` checks only that the price is positive and finite (crates/execution/src/manager.rs:372-373). The per-order caps are optional (crates/execution/src/limits.rs:13-14).
7. The orders go to the venue. The attacker has resting orders at the false price on the venue and gets the fills. The Actor continues until the position is at `iterations_max`, which counts base units and not quote value. The attacker then moves the valuation in the opposite direction.
8. Without `pnl_mark_signal`, the PnL mark signal is the valuation of the Actor (crates/strategy/src/engine.rs:1454-1459). The drawdown monitor then marks the position at the false value.

**Impact.** The strategy buys above or sells below the market price, up to `iterations_max` times `quantity` for each Actor and direction, and again after each reversal. A standard-library model of the Aggressor arithmetic gives these results for a best bid of 0.0300 and a tick of 0.000001: a valuation of 0.015 gives an IOC sell limit of 0.015003, and a valuation of 1e-12 gives a sell limit of one tick. A valuation of +infinity makes an order with an infinite price. The order manager returns an error and the strategy process stops (see engine-risk-6). A valuation of NaN makes a single-level Quoter cancel, but a Quoter with `num_levels` larger than 1 keeps its ladder, because each comparison with NaN is false (crates/actors/src/quoter/levels.rs:231-241).

**Evidence.**

- `crates/actors/src/lib.rs:133-137`: `` `pub fn fair_value_number(&self) -> Option<f64> { if !self.fair_value.is_valid { return None; } self.fair_value.value.as_f64()` crates/actors/src/aggressor.rs:41-42 `let buy_limit = fair_value * (1.0 - edges.buy_edge_bps / 10_000.0);` `let sell_limit = fair_value * (1.0 + edges.sell_edge_bps / 10_000.0);` crates/actors/src/helpers.rs:247-248 `let limit_price = limit_on_tick(limit_price, tick_size, f64::ceil);` `(bid.price >= limit_price).then_some(limit_price)` crates/signals/src/signals/midpoint.rs:69-71 `if bid.price > 0.0 && ask.price > 0.0 && bid.price <= ask.price => { Some((bid.price + ask.price) / 2.0)` crates/signals/src/signals/expression.rs:188 `BinaryOp::Div => left / right,` crates/signals/src/lib.rs:1146 `Some(value) => (value, true),` crates/engine/src/market_data_engine.rs:1111 `true => feed.apply_book_update_uncrossed(&update),` crates/strategy/src/engine.rs:1458 `.or_insert_with(|| actor.valuation().clone());` crates/execution/src/manager.rs:372 `validate_positive_finite("price", draft.price)?;` crates/execution/src/limits.rs:13-14 `pub max_base_quantity: Option<f64>,` `pub max_quote_notional: Option<f64>,` crates/actors/src/quoter/levels.rs:234-240 `if resting_edge_bps < cancel_outward_edge_bps || (resting_edge_bps > cancel_inward_edge_bps && improves_quote(...)) { None } else { Some(index) }` ``

**Existing mitigations.** `Midpoint` rejects prices that are not positive and a crossed book. The Feed checks find a Feed that is not seeded, stale, gapped, or crossed. A post-only Quoter does not send a quote that crosses the book of its instrument (crates/actors/src/quoter.rs:405-407). The optional caps `max_order_quantity` and `max_order_quote_notional` stop an order above the cap (crates/execution/src/limits.rs:20-72); the quote cap does not stop a sale at a low price. `iterations_max` and the optional `max_short_position` limit the position in base units. The drawdown thresholds exist, but they use the same valuation by default. A live strategy starts in `Stopped` mode.

**Recommendation.** Make `fair_value_number` and `side_fair_value_number` return `None` for a value that is not finite or not positive. Add a price band to the risk gates: refuse an order whose price is more than a configured distance through the opposite best price of the instrument, and refuse a fair value that changes more than a configured ratio in one cycle. Use a different signal than the valuation as the default PnL mark, or compare the two. Require `max_order_quote_notional` for live trading.

**Verification.** 2 of 2 verifier checks confirm the weakness. Verification is not complete. 2 reviewers reported it independently.

<a id="rsk-02"></a>
### RSK-02 · Medium · A Feed that loses its seed after it was valid holds the Actors but cancels no open order

- Severity: Medium. Status: Verified. Category: risk-control-bypass.
- Components: StrategyEngine cycle (collect_cycle_from), Engine book snapshot handling, Actor evaluation
- Locations: `crates/strategy/src/engine.rs:891`, `crates/strategy/src/engine.rs:875`, `crates/strategy/src/engine.rs:353`, `crates/strategy/src/runtime.rs:628`, `crates/engine/src/market_data_engine.rs:987`, `crates/feed/src/lib.rs:527`, `crates/runtime/src/bin/algo_mm_bot.rs:2014`, `crates/runtime/src/bin/algo_mm_bot/feed_silence.rs:80`

**Attacker.** A publisher on the live stream subject of one Feed of the strategy. No attacker is necessary for the base case: the documentation says that the Binance diff-depth recorder publishes an empty venue snapshot when it loses the book.

**Preconditions.** The strategy has resting orders. One Feed in its config is a level venue Feed, for which the strategy process applies venue snapshots after seeding. For an order-by-order Feed, the attacker first changes the publisher session and then sends an empty recorder book snapshot.

**Attack path.**

1. An envelope with a venue snapshot without bid and ask levels comes for a Feed, for example `{"type":"BookSnapshot","bids":[],"asks":[]}`.
2. `without_seeded_recorder_snapshots` lets a venue snapshot of a level venue through (crates/runtime/src/bin/algo_mm_bot.rs:2009-2016).
3. `apply_book_snapshot` replaces the Feed (crates/engine/src/market_data_engine.rs:978-987). `Feed::from_levels` sets `valid` to false when the two sides are empty (crates/feed/src/lib.rs:527).
4. In `collect_cycle_from`, `feeds_valid` is false. Only `cancel_all_on_newly_crossed_feed` can cancel (crates/strategy/src/engine.rs:874-875). The function returns before it evaluates an Actor (engine.rs:891-937). No cancel goes out.
5. Each later cycle returns in the same way. The resting orders keep their last prices while the market moves.
6. An operator sets `Stopped` mode. `on_manual_control` calls `collect_cycle` with forced evaluation (engine.rs:349-359), but the same return applies. A drawdown stop in `mark_to_pnl_mark_values` has the same result. The Quoter cancels only in `on_signal_update`, which does not run.
7. The orders stay until an order event comes (`cancel_all_intents`, engine.rs:779-780), the Feed has no envelope for 30 s or 90 s, the Feed is valid again, or the process shuts down. An attacker sends the empty snapshot again after each new seeding. Each envelope resets the silence timer (crates/runtime/src/bin/algo_mm_bot/feed_silence.rs:80-83).
8. Related: `collect_actor_intents_phase` skips an Actor when the book or the valuation snapshot of its instrument is absent (crates/strategy/src/runtime.rs:628-633), so that Actor cannot cancel its orders either.

**Impact.** The strategy has quotes on the book while it evaluates no price. Other parties can fill these quotes at old prices. One sweep can fill all resting orders before the first order event causes the cancels. An operator who sets `Stopped` mode gets a strategy that still has open orders. The loss is limited to the resting quantity times the price move.

**Evidence.**

- `crates/strategy/src/engine.rs:891`: `` `if !feeds_valid` (start of the early return, lines 891-937) crates/strategy/src/engine.rs:874-875 `let mut crossed_cancels = self.cancel_all_on_newly_crossed_feed(timestamp, fair_values, &books)?;` crates/feed/src/lib.rs:527 `let valid = !buy_levels.is_empty() || !sell_levels.is_empty();` crates/engine/src/market_data_engine.rs:987 `*self.feeds.at_mut(index) = feed;` crates/runtime/src/bin/algo_mm_bot.rs:2014-2015 `if !packet.updates().iter().any(needs_a_look) { return Some(packet);` crates/strategy/src/runtime.rs:628 `let Some(book) = books.get(&slot.instrument) else {` :629 `continue;` docs/architecture/feed-validity.md:11-12 `Stale, crossed, and gapped feeds cancel every open order; an unseeded feed leaves resting orders alone.` docs/architecture/feed-validity.md:46 `Resting orders: left alone for an unseeded feed (a strategy has none before its feeds first seed)` docs/architecture/feed-validity.md:99 `Seeding is not a latch:` ``

**Existing mitigations.** A Feed without an envelope for 30 s (off-chain) or 90 s (on-chain) becomes stale, and the strategy process then cancels all orders. After a Feed was valid and is invalid, each order event causes a cancel of all orders (crates/strategy/src/engine.rs:779-780). A process shutdown cancels directly, without the Actors (crates/strategy/src/engine.rs:546-554). The documentation states the behavior for an unseeded Feed, but its reason is true only before the first seeding.

**Recommendation.** Cancel all open orders on each change of a Feed from valid to invalid, also for the unseeded case. When the strategy mode changes to a cancel-only mode, call `cancel_all_open_orders_with` directly. Do not make this cancel depend on Feed validity, on a book, or on Actor evaluation.

**Verification.** 2 of 2 verifier checks confirm the weakness. 2 reviewers reported it independently. Correction from a verifier: The severity and the attack path stay. Two small corrections. (1) The attacker variant adds little: a publisher on the live stream subject can already replace a book through a new publisher session, which docs/architecture/feed-validity.md records as an accepted risk. The important cases are the base case without an attacker (a level venue recorder that loses the book) and the `Stopped` mode change that cancels nothing. (2) The title is too wide for `Stopped` mode. For a stale, crossed, or gapped Feed the strategy process already cancels all open orders, so the `Stopped` gap has an effect only when the Feed is unseeded after it was valid.

<a id="rsk-03"></a>
### RSK-03 · Medium · One far order or one very small order moves PriceForSize and PriceForNotional, because the default book walk has no depth limit and the depth limit starts at the best level

- Severity: Medium. Status: Verified. Category: configuration-default.
- Components: crates/signals: book walk (book_pricing.rs), PriceForSize, PriceForNotional. Documentation: docs/concepts/signals.md.
- Locations: `crates/signals/src/signals/price_for_size.rs:69`, `crates/signals/src/signals/price_for_notional.rs:71`, `crates/signals/src/book_pricing.rs:176`, `crates/signals/src/book_pricing.rs:195`, `crates/signals/src/book_pricing.rs:407`, `crates/signals/src/signals/book_price.rs:65`, `crates/signals/src/signals/price_for_size.rs:368`, `docs/concepts/signals.md:49`

**Attacker.** A market participant who can put resting orders on the venue of a walked instrument.

**Preconditions.** Case A: the Signal has no `max_depth_bps`, which is the default of the Rust Signal and of the Python class. The displayed quantity near the best price on one side is less than the target. The Feed keeps the far level: a Feed of a venue without a depth cap keeps all levels (order-by-order venues are in this group), and a capped Feed keeps a minimum of 20 levels on a side. Case B: the Signal has `max_depth_bps`, and the spread is larger than the limit. In the two cases, the valuation or the PnL mark signal uses the Signal.

**Attack path.** Case A (stray order, default parameters): 1. The Strategy uses PriceForSize or PriceForNotional without `max_depth_bps` (price_for_size.rs:69; src/algo_trading/signals/book.py:109). The example in docs/concepts/signals.md:49-59 has this shape. 2. The near depth on one side is less than the target. The Signal is invalid (book_pricing.rs:192-193). 3. The attacker puts a resting order far from the market on that side. The test uses 0.5 units at 100 and then a 5-unit bid at 0.02. 4. `extend_until` walks all levels until the cumulative quantity gets to the target (book_pricing.rs:176-190). `depth_limit_price` returns no limit (book_pricing.rs:406). 5. The Signal becomes valid with the price 50.01 (price_for_size.rs:367-369). The `mean` metric gives (50.01 + 101) / 2 = 75.5 (book_price.rs:64-65). 6. The Quoter computes its prices from this fair value (crates/actors/src/quoter.rs:192-195). `post_only` is false by default (crates/config/src/actor_config.rs:210-211). An Aggressor sends an IOC order when the book is inside the wrong limit (crates/actors/src/aggressor.rs:41-52). 7. The same number is a PnL mark. One mark increases the high-water mark (crates/strategy/src/state.rs:186-188). When the attacker cancels the order, the drawdown can be larger than the threshold (state.rs:190-203). Case B (dust order, with a limit): 1. The Signal uses `max_depth_bps=25` and `invalid_if_out_of_size=false`, the defaults of the Python fit signals (src/algo_trading/fit_signals/book.py:83-84). 2. The real bids are at 100 and the best ask is at 101. The attacker puts a bid of 0.001 units at 100.9. 3. `depth_limit_price` measures the limit from the best level, without a check of its quantity (book_pricing.rs:407-410). The limit is 100.648. The real bids are now outside the limit. 4. The remaining quantity uses the limit price (book_pricing.rs:195-199). The bid price moves from 100 to 100.65, and `mean` moves 32 bps. 5. With `invalid_if_out_of_size=true`, the Signal becomes invalid (book_pricing.rs:192-193) and the Quoter cancels its orders (crates/actors/src/quoter.rs:122-123).

**Impact.** The attacker moves the fair value and the PnL mark with an order that has almost no cost. Case A changes an invalid Signal into a valid Signal with a wrong price. A Quoter sends quotes around the wrong fair value, and an order can cross the book. An Aggressor can buy or sell at the wrong limit. The Position limits and the per-order limits put a limit on the loss. One wrong PnL mark increases the high-water mark; when the order goes away, the drawdown control can put the Strategy in `ReducePosition` or `Stopped` mode. In case B with `invalid_if_out_of_size=true`, one dust order stops the quotes. I confirmed the numbers with a standalone model that also reproduces the repository test values.

**Evidence.**

- `crates/signals/src/signals/price_for_size.rs:69`: `` `let max_depth_bps = optional_f64_param(config, "max_depth_bps")?;` crates/signals/src/book_pricing.rs:406-407: `let depth_multiplier = max_depth_bps? / 10_000.0; let best_price = feed_levels.front()?.price;` crates/signals/src/book_pricing.rs:198-199: `let remaining_price = shortfall_price.unwrap_or(level.price); (level.cumulative_notional + remaining * remaining_price) / target_qty` crates/signals/src/signals/price_for_size.rs:367-368: `// The stray bid counts as depth, so the unbounded walk stays valid.` `assert_signal_number_close(&runtime, "PriceForSize:unbounded", 50.0 + 0.5 * 0.02);` crates/signals/src/signals/book_price.rs:65: `(Some(bid), Some(ask)) => Some((bid + ask) / 2.0),` docs/reference/signal-types.md:96: "The default is no depth limit." docs/core-workflow/signal-library.md:179-183: "Without it, a stray far-away order can dominate the walk; for example, a 2-cent bid behind about $1,000 of real XAUt0 depth priced a $1,000 sale near zero. `invalid_if_out_of_size=True` alone does not protect against this" src/algo_trading/signals/book.py:109: `max_depth_bps: int | float | None = None,` crates/feed/src/lib.rs:1476-1477: `if levels.len() <= MIN_RETAINED_LEVELS { return levels.len();` ``

**Existing mitigations.** The `max_depth_bps` parameter is available. The Python fit signals and signal families use 25 bps by default (src/algo_trading/fit_signals/book.py:21, 84). docs/core-workflow/signal-library.md:14-17 and 177-183 give a warning. PriceForRestingQuantity makes `max_depth_bps` mandatory (crates/signals/src/signals/price_for_resting_quantity.rs:69). A capped Feed drops levels more than 200 bps from the midpoint when a side has more than 20 levels (crates/feed/src/lib.rs:34-38). `iterations_max` and `ExecutionLimits` put a limit on the loss. The spread filter recipe makes a midpoint invalid when the spread is wide (docs/core-workflow/signal-library.md:68-78).

**Recommendation.** Make `max_depth_bps` mandatory for PriceForSize and PriceForNotional, or give it a finite default. Do not let a level with a very small quantity set the limit: measure the limit from the price at which a minimum quantity is available. Before the `mean` metric, make sure that the bid price is not more than the ask price. Put `max_depth_bps` in the examples of docs/concepts/signals.md. Add a price band between the fair value and the book in the Actors.

**Verification.** 2 of 2 verifier checks confirm the weakness. Correction from a verifier: No change to the severity. Two calibrations: (1) Case A has its full effect only on venues without a Feed depth cap (order-by-order venues and Hyperliquid). On a capped venue with more than 20 levels on a side, the wrong price stays within approximately 200 bps of the midpoint. (2) Case B with `invalid_if_out_of_size=false` has a small effect. The dust order is a real best bid, and the walked price stays within `max_depth_bps` of it; a Midpoint moves by a larger quantity for the same order. The important effect of Case B is with `invalid_if_out_of_size=true`: one dust order inside a spread that is wider than the limit makes the Signal invalid, and the Quoter cancels its orders.

<a id="rsk-04"></a>
### RSK-04 · Medium · The order manager does not compare the price or the fee of a fill with the order

- Severity: Medium. Status: Verified. Category: risk-control-bypass.
- Components: Order manager fill validation, PnL monitor (StrategyState), KURU2 passive fills from market data
- Locations: `crates/execution/src/transitions.rs:129`, `crates/execution/src/transitions.rs:132`, `crates/strategy/src/state.rs:186`, `crates/strategy/src/state.rs:190`, `crates/strategy/src/state.rs:272`, `crates/strategy/src/engine.rs:766`, `crates/strategy/src/engine.rs:1207`, `crates/runtime/src/lib.rs:187`

**Attacker.** A party that can cause a fill event with false values: a publisher on the KURU2 live stream subject (the strategy process makes KURU2 passive fills from market data), or a malicious venue API, relay, or RPC node that an order entry adapter reads.

**Preconditions.** The strategy has an open order, or an order that it canceled less than two minutes ago. For the KURU2 path the attacker knows the venue order ID, which is public on the chain.

**Attack path.**

1. The attacker publishes a KURU2 `TradeOrder` update. `order_id` is the venue order ID of a resting sell order of the strategy. `maker_side` is sell. `filled_size` is not more than the remaining quantity. `price` is 1e30, or `maker_fee_quote` is -1e30.
2. `Kuru2PassiveFill::new` copies the price, the quantity, and the fee from the update (crates/runtime/src/lib.rs:182-192). `process_kuru_market_data_order_fills` gives the fill to `on_order_event` (crates/runtime/src/lib.rs:59-79).
3. `apply_fill` checks that the price and the quantity are positive and finite, that the fee is finite, the side, and the remaining quantity (crates/execution/src/transitions.rs:129-168). It does not compare the price with the limit price of the order. It has no limit for the fee.
4. `StrategyState::apply_fill` adds `price * quantity - fee` to `quote_pnl` (crates/strategy/src/state.rs:266-275).
5. `mark_to_position_value_at` sets the high-water mark to the new PnL of 1e30 (state.rs:185-188). A later loss is smaller than the f64 step at 1e30, so `drawdown` stays 0 (state.rs:190). The thresholds do not trigger again.
6. Variant: a false buy fill at a large price gives a large drawdown and `Stopped` mode.
7. Variant: `pnl_mark_values_from` accepts each valid PnL mark value (crates/strategy/src/engine.rs:1203-1207). A NaN mark gives a NaN drawdown, and the two threshold comparisons are false. An infinite mark with a long position sets the high-water mark to infinity, and the next finite mark sets `Stopped` mode.

**Impact.** One false fill disables the drawdown limits for the remaining time of the run, or stops the strategy when the attacker wants. The PnL records and the status are false. A standard-library model of the arithmetic confirms the results: after a sell fill at 1e30, a loss of 1e6 gives a drawdown of 0.0.

**Evidence.**

- `crates/execution/src/transitions.rs:129-132`: `` `validate_positive_finite("price", price)?;` `validate_positive_finite("quantity", quantity)?;` `if !fee_quote.is_finite() {` crates/strategy/src/state.rs:272 `self.quote_pnl += fill.price * fill.quantity - fill.fee_quote;` crates/strategy/src/state.rs:186-190 `if pnl > self.high_water_mark { self.high_water_mark = pnl; }` `let drawdown = self.high_water_mark - pnl;` crates/runtime/src/lib.rs:187-189 `price: trade.price,` `quantity: trade.filled_size,` `fee_quote: trade.maker_fee_quote,` crates/strategy/src/engine.rs:1204-1207 `if !snapshot.is_valid { return None; } valuations.insert(instrument.clone(), snapshot.value.as_f64()?);` ``

**Existing mitigations.** A fill cannot be larger than the remaining quantity of the order (crates/execution/src/transitions.rs:163). The side must agree (transitions.rs:157). A repeated fill ID has no effect (transitions.rs:139). A fill for an unknown order is an error (crates/execution/src/manager.rs:268). The position change from false fills is thus limited to the order quantities.

**Recommendation.** Reject a fill whose price is worse than the limit price of the order by more than one tick. For a passive fill, require the price of the order. Limit the absolute fee to a ratio of the fill value. Treat a PnL mark or a PnL that is not finite as an invalid mark, and pause or stop.

**Verification.** 2 of 2 verifier checks confirm the weakness. 2 reviewers reported it independently. Correction from a verifier: Variant 7 is not traced to a source. `pnl_mark_values_from` returns `None` for a snapshot that is not valid (crates/strategy/src/engine.rs:1204-1206), and the finding does not show a Signal that is valid with a NaN or infinite value. Record variant 7 as a defense-in-depth note, not as a proven path. The malicious venue API or RPC node variant adds little, because such a party already controls the real fills on that venue. The primary path is a publisher on the KURU2 live stream subject. Add crates/runtime/src/lib.rs:155 to the locations: the matched-order path does not check `maker_account_id`. The cited locations crates/strategy/src/state.rs:186, :190, :272, crates/execution/src/transitions.rs:129, :132, crates/strategy/src/engine.rs:766, :1207, and crates/runtime/src/lib.rs:187, :189 agree with the files. Correction from a verifier: 1. Attack path, step 5: a moderately wrong price does not disable the drawdown check. A false sell fill adds the same offset to the PnL and to the high-water mark, so the drawdown does not change. Only a magnitude that is larger than the f64 precision of the real losses (approximately 1e19 or more for losses of thousands of quote units) disables the check. Such a PnL is plain in the status. 2. Attack path, step 7 (NaN or infinite PnL mark): I did not confirm this variant. crates/strategy/src/engine.rs:1203-1207 does accept each snapshot with `is_valid` true, but the result depends on the Signal that the config uses as the PnL mark, and some Signals go invalid for a value that is not finite. Record step 7 as conditional. 3. Attacker: with the default deployment (NATS on 127.0.0.1, no authentication) the live stream publisher is a local account on the host, not a remote network party. For the malicious RPC node variant, I did not check the limits that the KURU2 recorder puts on a decoded trade price or fee. 4. The forced `Stopped` mode variant gives the NATS publisher nothing new: the same position can hold or stop quoting by forged sequence gaps or a forged PnL mark book.

<a id="rsk-05"></a>
### RSK-05 · Medium · A batch that fails before the send leaves cancels marked as sent, and the shutdown that follows does not cancel those orders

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

<a id="rsk-06"></a>
### RSK-06 · Low · A change to a cancel-only mode cancels open orders only through Actor callbacks, and some cycles do not run the callbacks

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

<a id="rsk-07"></a>
### RSK-07 · Low · A very large shutdown_grace_secs passes validation and makes graceful shutdown panic before it sends a cancel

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

<a id="rsk-08"></a>
### RSK-08 · Low · A zero drawdown threshold passes validation and disables the PnL monitor, and the reference pages do not say so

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

<a id="rsk-09"></a>
### RSK-09 · Low · Config validation gives no upper limit for the exit skews, `num_levels`, and other numeric fields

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

<a id="rsk-10"></a>
### RSK-10 · Low · Graceful shutdown returns a success status while orders are still open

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

<a id="rsk-11"></a>
### RSK-11 · Low · HelloTrade, Crystal, and KURU2 startup does not check that the configured market is the market that the instrument names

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

<a id="rsk-12"></a>
### RSK-12 · Low · One level update at an extreme price removes the opposite side of a level venue's book, and the Feed stays valid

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

<a id="rsk-13"></a>
### RSK-13 · Low · SIGHUP, SIGQUIT, and a panic stop the strategy process and send no cancels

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

<a id="rsk-14"></a>
### RSK-14 · Low · The PnL monitor accepts a PnL mark that is not finite, and the drawdown limits then do not operate

- Severity: Low. Status: Verified. Category: memory-numeric-safety.
- Components: crates/signals: value and validity contract of all Signal types. Consumers: crates/strategy (PnL marks) and crates/actors (fair value).
- Locations: `crates/signals/src/lib.rs:1145`, `crates/signals/src/context.rs:167`, `crates/signals/src/signals/expression.rs:154`, `crates/signals/src/signals/expression.rs:188`, `crates/signals/src/signals/expression.rs:208`, `crates/signals/src/signals/linear_combination.rs:85`, `crates/signals/src/signals/cond.rs:77`, `crates/signals/src/signals/hold.rs:80`

**Impact.** While the PnL mark is NaN, `drawdown_reduce` and `drawdown_shutdown` do not operate. A loss does not move the Strategy to `ReducePosition` or `Stopped` mode. A NaN first mark disables the two controls for the full run when the Strategy has Starting positions. A Quoter with more than one level keeps orders at old prices while its fair value is NaN, and other participants can trade against them. One infinite mark gives a permanent `ReducePosition` or `Stopped` mode until a restart. An infinite, zero, or negative fair value makes an Actor request an order with that price; `ExecutionLimits::check` refuses the order with an error, and the comment at crates/execution/src/limits.rs:75-77 says that the runner then stops. A NaN stays in `Accumulator` until a reset and in `Hold` until the subsequent trigger. I confirmed the comparisons with a standalone model of the drawdown logic.

**Evidence.**

- `crates/signals/src/lib.rs:1145-1147`: `` `let (new_value, new_validity) = match next { Some(value) => (value, true), None => (old_value.clone(), false),` crates/signals/src/signals/expression.rs:154: `Some(value) => self.set_number_and_validity(Some(value)),` crates/signals/src/signals/expression.rs:188: `BinaryOp::Div => left / right,` crates/signals/src/signals/expression.rs:208: `.try_fold(f64::INFINITY, |best, value| Some(best.min(value?))),` crates/signals/src/signals/linear_combination.rs:85: `total += weight * value;` crates/signals/src/signals/trade_attr_impulse.rs:65: `TradeAttrImpulseKind::Price => event.update.price,` crates/signals/src/signals/accumulator.rs:140: `ctx.valid_number(dependency).map(|value| value != 0.0)` crates/actors/src/lib.rs:134-137: `if !self.fair_value.is_valid { return None; } self.fair_value.value.as_f64()` crates/strategy/src/engine.rs:1204-1207: `if !snapshot.is_valid { return None; } valuations.insert(instrument.clone(), snapshot.value.as_f64()?);` crates/strategy/src/state.rs:186: `if pnl > self.high_water_mark {` crates/strategy/src/state.rs:190-192: `let drawdown = self.high_water_mark - pnl; if threshold_enabled(self.drawdown_params.drawdown_shutdown) && drawdown >= self.drawdown_params.drawdown_shutdown` crates/actors/src/quoter/levels.rs:234-240: `if resting_edge_bps < cancel_outward_edge_bps || (resting_edge_bps > cancel_inward_edge_bps && improves_quote(...)) { None } else { Some(index) }` crates/market_data/src/live_consume.rs:916-917: `JsonValue::String(value) => value .parse::<f64>()` docs/concepts/signals.md:11: "Check `is_valid`, never the number." docs/reference/signal-types.md:166-167: "If `lo > hi` or any argument is `NaN`, the result is `NaN`." The documentation thus accepts NaN as a valid Expression result. ``

**Recommendation.** In `MutableSignalState::set_number_and_validity`, make a non-finite number invalid. Add a positive check to the price Signals. In `ActorContext::fair_value_number` and `pnl_mark_values_from`, refuse a number that is not finite and positive. Make a NaN PnL an invalid mark, so that the Strategy pauses. Make `min` and `max` return NaN when an argument is NaN, and write this in the Expression documentation. Refuse non-finite prices and quantities where updates go into a Feed. Change docs/concepts/signals.md so that it does not tell consumers to ignore the number.

**Verification.** 2 of 2 verifier checks confirm the weakness. 3 reviewers reported it independently. Correction from a verifier: Severity: low, not medium. Attack path: state that the live stream path needs publish access to NATS, and that this access already lets the attacker forge finite prices, fair values, and PnL marks. The NaN path adds nothing for that attacker. State that NATS binds to 127.0.0.1 in the deployment documentation, thus the publisher is a local process. Impact: the realistic case is an operator Expression without a guard (for example a division by a Signal that can be zero). The shipped fit signals guard their divisions. Detail: `Hold` does a finite check on its trigger (crates/signals/src/signals/hold.rs:84-85: `value.is_finite() && value != 0.0`), thus a NaN trigger does not sample; only the input is copied without a check. Detail: the sentence at docs/concepts/signals.md:11 tells consumers not to use the number as a validity test; it does not tell them to accept NaN. The recommendation is correct: make a non-finite number invalid in `set_number_and_validity`, and make a non-finite PnL an invalid mark. Correction from a verifier: 1. Attacker value. A party that can publish on the live stream can already publish finite false prices for the same instrument. That party already controls the PnL mark and the fair value. The NaN path gives this attacker little more. A first-party Recorder cannot send NaN: it writes `null`, and the consumer refuses `null` (live_consume.rs:918 `_ => bail!`). Thus the primary live risk is the path with no attacker: an Expression or other derived Signal computes NaN, infinity, zero, or a negative number (expression.rs:188, 220-221). An Expression that divides by an impulse Signal does this after each Packet, because the impulse resets to 0.0 (trade_attr_impulse.rs:73). 2. The infinite high-water mark is not permanent until a restart. The control command `ResetHighWaterMark` sets `high_water_mark = metrics.pnl` (crates/runtime/src/bin/algo_mm_bot/strategy_control.rs:217-221). An operator can then set the mode again. This command does not repair a NaN PnL. 3. For the NaN first mark, a Starting position entry of quantity zero is sufficient, because `0.0 * NaN` is NaN (runtime.rs:437, runtime.rs:358-359). 4. The multi-level Quoter keeps orders only when a resting inner order is on the price grid. Without resting orders, a NaN price gives no levels (levels.rs:205-206, `price > 0.0` is false).

<a id="rsk-15"></a>
### RSK-15 · Low · A single-level Quoter in cancel_and_submit mode examines one order for each side, so an order whose cancel the venue rejects stays without control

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

<a id="rsk-16"></a>
### RSK-16 · Low · OrderManager ignores a late fill for a pruned order without a log line, and event timestamps from the venue control the pruning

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

<a id="rsk-17"></a>
### RSK-17 · Low · Some config sections accept unknown keys, and all sections accept duplicate keys without an error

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

<a id="rsk-18"></a>
### RSK-18 · Low · Source Signals do not read Feed validity, so the first PnL mark and stateful Signals keep values from a Feed that is not valid

- Severity: Low. Status: Verified. Category: trust-in-external-data.
- Components: crates/signals: source Signals (Midpoint, BookField, PriceForSize, PriceForNotional, PriceForRestingQuantity, trade Signals) and stateful Signals. Consumers: crates/strategy (PnL marks).
- Locations: `crates/signals/src/signals/midpoint.rs:66`, `crates/signals/src/signals/book_field.rs:93`, `crates/signals/src/signals/book_price.rs:58`, `crates/signals/src/signals/ema.rs:88`, `crates/engine/src/market_data_engine.rs:766`, `crates/engine/src/feeds.rs:104`, `crates/engine/src/event_loop.rs:258`, `crates/strategy/src/engine.rs:857`

**Impact.** The PnL baseline is wrong for the full run. The drawdown control can put the Strategy in `ReducePosition` or `Stopped` mode without a real loss, or the high-water mark can be too high. After a hold, an EMA-based fair value contains samples from the invalid period, and the Quoter sends quotes in the first cycle. The effect has a limit: it depends on how wrong the partial book is. A standalone model shows `Stopped` mode after a first mark that is 3 % too high.

**Evidence.**

- `crates/signals/src/signals/midpoint.rs:67-71`: `` `let next = match (feed.best_bid(), feed.best_ask()) { (Some(bid), Some(ask)) if bid.price > 0.0 && ask.price > 0.0 && bid.price <= ask.price => { Some((bid.price + ask.price) / 2.0)` (no read of Feed validity) crates/engine/src/feeds.rs:104: `!slot.stale && !slot.gapped && slot.feed.is_valid() && !slot.feed.is_crossed()` (only the Strategy reads this) crates/strategy/src/engine.rs:857-858: `let pnl_mark_values = self.pnl_mark_values_from(fair_values); let metrics = self.mark_to_pnl_mark_values(pnl_mark_values.as_ref(), timestamp);` crates/strategy/src/engine.rs:880-882: `// PnL is still marked above so an operator sees a position carried in // from a previous run, but an unseeded book must not price an order. if !feeds_valid {` crates/strategy/src/state.rs:179-182: `if !self.launch_fair_value_initialized { self.starting_position_fair_value = representative_fair_value; self.starting_position_value = starting_position_value; self.launch_fair_value_initialized = true;` crates/strategy/src/tests.rs:4679 and 4689: `assert!(!engine.feeds_valid());` `assert_eq!(unseeded.metrics.unwrap().pnl, 0.0);` (a mark occurs on unseeded Feeds) docs/architecture/feed-validity.md:42: "PnL is still marked, so an operator sees a position carried in." docs/architecture/feed-validity.md:63-65: "updates keep being applied to the book while the feed is invalid" ``

**Recommendation.** Give the signal graph the validity of each Feed. Make source Signals invalid while their Feed is unseeded, crossed, stale, or gapped. Reset or hold stateful Signals during a hold. Take the first PnL mark, and move the high-water mark, only when `feeds_valid` is true. Tell Signal authors in docs/concepts/signal-callbacks.md that callbacks operate on invalid Feeds.

**Verification.** 2 of 2 verifier checks confirm the weakness. Correction from a verifier: Severity: low, not medium. Impact: remove the statement that a too-high high-water mark is a hazard. A positive baseline error only increases the reported PnL; the drawdown stays correct after the book becomes correct. The real impacts are (a) a false `ReducePosition` or `Stopped` mode after a start when the baseline error is negative, (b) a wrong PnL report for the full run, and (c) a transient wrong fair value from a stateful Signal (for example EMA) that took samples from a partial book. Attacker: state that the condition occurs without an attacker and that a market participant has only weak control of the partial book at an unknown start time. State that the mark on invalid Feeds is a documented decision (docs/architecture/feed-validity.md:42, crates/strategy/src/engine.rs:880-881). The recommendation stays valid: take the first PnL mark only when `feeds_valid` is true, and reset or hold stateful Signals while their Feed is invalid. Correction from a verifier: 1. Severity: low. The weakness is a correctness and availability defect with no realistic attacker gain. The impact text "The PnL baseline is wrong for the full run" is correct for the PnL display, but the mode effect is recoverable with the `ResetHighWaterMark` and `SetMode` control commands (crates/runtime/src/bin/algo_mm_bot/strategy_control.rs:201-221). 2. Impact: remove "or the high-water mark can be too high" as a separate risk. After the Feeds get their seed, a positive offset moves the high-water mark and the PnL by the same quantity, and the drawdown stays correct. Only a negative offset causes a false mode change. 3. Location: the quoted validity line is at crates/engine/src/feeds.rs:104; the function `is_valid_at` starts at feeds.rs:102. 4. Recommendation: the smallest change is to take the first PnL mark only when `feeds_valid` is true. The engine already has this value at crates/strategy/src/engine.rs:852.

<a id="rsk-19"></a>
### RSK-19 · Low · The Feed accepts prices and quantities that are not finite; a NaN price can panic the sort of a book snapshot or corrupt the book while the Feed stays valid

- Severity: Low. Status: Verified. Category: input-validation.
- Components: crates/feed (Feed::from_levels, level_order, sorted_levels, set_found_level_quantity), with the field-by-field update parser in crates/market_data live_consume
- Locations: `crates/feed/src/lib.rs:1486`, `crates/feed/src/lib.rs:1503`, `crates/feed/src/lib.rs:1556`, `crates/feed/src/lib.rs:520`, `crates/feed/src/lib.rs:612`, `crates/market_data/src/live_consume.rs:916`, `crates/market_data/src/live_consume.rs:861`, `crates/market_data/src/live_consume.rs:844`

**Impact.** Case 1: the Strategy process, LiveViewer, signal sampling, or strategy simulation panics. For the Strategy process the result on resting orders is the same as in execution-feed-4. Case 2: the book is wrong, later updates go to the wrong level, and no feed check fails.

**Evidence.**

- `crates/market_data/src/live_consume.rs:916-917`: `` `JsonValue::String(value) => value .parse::<f64>()` crates/feed/src/lib.rs:1486-1491: `fn level_order(side: Side, left: f64, right: f64) -> Ordering { let order = match side { Side::Buy => right.partial_cmp(&left), Side::Sell => left.partial_cmp(&right), }; order.unwrap_or(Ordering::Equal)` crates/feed/src/lib.rs:1503: `levels.sort_by(|left, right| level_order(side, left.price, right.price));` crates/feed/src/lib.rs:1498: `levels.binary_search_by(|level| level_order(side, level.price, price))` crates/feed/src/lib.rs:1566-1567: `Err(index) => { levels.insert(index, FeedBookLevel::aggregate(price, quantity));` crates/feed/src/lib.rs:615: `(Some(bid), Some(ask)) if bid.price > ask.price` crates/engine/src/feeds.rs:104: `!slot.stale && !slot.gapped && slot.feed.is_valid() && !slot.feed.is_crossed()` ``

**Recommendation.** In Feed::from_levels and in each Feed apply function, reject a price that is not finite or not positive and a quantity that is not finite: drop the level or mark the Feed invalid. Use f64::total_cmp in the sorts. In the field-by-field parser, reject a parsed string that is not finite.

**Verification.** 2 of 2 verifier checks confirm the weakness. Correction from a verifier: Three corrections. (1) State the panic as probable, not proven: the proof in the finding is a Python model, and the repository has no test for it. The certain result is the corrupt book with a Feed that stays valid. (2) Narrow the reach. I traced only the Strategy process path on the live stream. Honest recorders and the live publisher cannot send NaN, so the path needs a forged envelope. The same publisher can already replace a book with finite false prices, so the additional impact of this finding is the process panic and the silent book corruption. I did not trace the replay path from a crafted recorded segment, and the reference to finding execution-feed-4 for the result on resting orders is outside the files I checked. (3) Step 7 (an infinite quantity from the sum at crates/feed/src/lib.rs:161) is correct arithmetic but has no shown impact; record it as a note. All cited locations agree with the files; crates/feed/src/lib.rs:1556 is the `match found {` line in `set_found_level_quantity`. Correction from a verifier: 1. Severity: change medium to low. The only source of a NaN or infinite price is a direct publisher on the NATS live stream (a local account in the default deployment) or a crafted segment for replay tools. A direct publisher can already forge a full book with finite prices, which is a larger impact. 2. Impact, case 1: state that the panic is not confirmed by a run of Rust code. The evidence is a Python port and the standard library documentation. State also that the strategy process has no panic hook and no `catch_unwind`, so a panic sends no shutdown cancels and resting orders stay on the venue until an operator restarts the process. 3. Attack path, step 7: an infinite level quantity from the sum of finite order quantities is correct for crates/feed/src/lib.rs:161, but it changes only a quantity and not the level order. Keep it as a note. 4. Recommendation: no change. Add that the fix belongs in the Feed, because replay reads typed values from segments and does not use the string parser.

<a id="rsk-20"></a>
### RSK-20 · Low · Thirty level updates of any kind make a Feed valid, so a market participant can select the book that a new consumer starts with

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

<a id="rsk-21"></a>
### RSK-21 · Low · A config can stop the process: the Expression parser and the dependency sort have no recursion limit, and TimeClock accepts an interval of 1 ns

- Severity: Low (as reported). Status: Not verified. Category: denial-of-service.
- Components: crates/signals: Expression parser, SignalGraph build, TimeClock, PriceForRestingQuantity parameter checks
- Locations: `crates/signals/src/signals/expression.rs:542`, `crates/signals/src/signals/expression.rs:568`, `crates/signals/src/signals/expression.rs:597`, `crates/signals/src/signals/expression.rs:175`, `crates/signals/src/lib.rs:1410`, `crates/signals/src/signals/time_clock.rs:92`, `crates/engine/src/event_loop.rs:333`, `crates/signals/src/signals/price_for_resting_quantity.rs:70`

**Impact.** The process aborts or uses all CPU time. There is no code execution and no memory corruption: Rust stops on a stack overflow. In live trading the operator supplies the config, so the risk is a research file from a different person.

**Evidence.**

- `crates/signals/src/signals/expression.rs:542`: `` `Ok(Expr::Neg(Box::new(self.parse_unary()?)))` crates/signals/src/signals/expression.rs:568: `let expr = self.parse_comparison()?;` crates/signals/src/lib.rs:1410: `visit(dependency, dependencies, states, stack, order)?;` crates/signals/src/signals/time_clock.rs:92: `if !interval_ns.is_finite() || interval_ns < 1.0 || interval_ns > u64::MAX as f64 {` crates/engine/src/event_loop.rs:333-335: `let tick = self.advance_clocks_at(clock_ns); if !tick.is_empty() { handler.on_clock_tick(tick)?;` crates/signals/src/signals/price_for_resting_quantity.rs:70: `if max_depth_bps < 0.0 {` ``

**Recommendation.** Add a nesting limit and a length limit to the Expression parser. Use an iterative topological sort. Set a minimum TimeClock interval, for example 1 ms. Set an upper limit for `max_depth_bps`.

**Verification.** No verifier examined this report.

<a id="rsk-22"></a>
### RSK-22 · Low · Clocked and held Signals stay valid when an input is invalid, have no age limit, and start again from one sample after a reset

- Severity: Low (as reported). Status: Not verified. Category: trust-in-external-data.
- Components: crates/signals: EMA, WeightedEMA, VolumeClockedEMA, BollingerBand, Hold
- Locations: `crates/signals/src/signals/ema.rs:57`, `crates/signals/src/signals/ema.rs:103`, `crates/signals/src/signals/weighted_ema.rs:59`, `crates/signals/src/signals/weighted_ema.rs:112`, `crates/signals/src/signals/volume_clocked_ema.rs:89`, `crates/signals/src/signals/volume_clocked_ema.rs:95`, `crates/signals/src/signals/volume_clocked_ema.rs:124`, `crates/signals/src/signals/bollinger_band.rs:102`

**Impact.** A fair value can stay valid while its source is invalid or old. The smoothing of an EMA does not protect after a reset: one sample sets the value, and the error stays for many samples. docs/concepts/signals.md:86 says that a composed Signal is invalid when a necessary dependency is invalid; these types do not obey this between clock pulses. The effect is small on a book with normal depth.

**Evidence.**

- `crates/signals/src/signals/ema.rs:57-58`: `` `if !self.clock_active(ctx) { return SignalUpdate::none();` crates/signals/src/signals/ema.rs:102-104: `} else { input };` crates/signals/src/signals/volume_clocked_ema.rs:89-90: `let Some(weight) = ctx.valid_finite_number(&self.weight) else { return SignalUpdate::none();` crates/signals/src/signals/bollinger_band.rs:124: `self.state = None;` crates/signals/src/signals/hold.rs:72-73: `if !self.update_active(ctx) { return SignalUpdate::none();` crates/signals/src/signals/ema.rs:14: "Keeps the previous EMA value on packets where `clock` is zero or invalid." ``

**Recommendation.** Make a clocked Signal invalid when its input becomes invalid, or add a parameter for this. After a reset, keep the Signal invalid for a configured number of samples. Add a maximum age to Hold and to trade-clocked Signals. Make VolumeClockedEMA invalid when its weight is invalid.

**Verification.** No verifier examined this report.

<a id="rsk-23"></a>
### RSK-23 · Low · EMA Signals sample again on each dependency change while the clock or weight is not zero, so a market participant controls the number of samples

- Severity: Low (as reported). Status: Not verified. Category: trust-in-external-data.
- Components: crates/signals: EMA, WeightedEMA, VolumeClockedEMA, BollingerBand with an impulse clock or weight
- Locations: `crates/signals/src/signals/ema.rs:53`, `crates/signals/src/signals/ema.rs:84`, `crates/signals/src/signals/weighted_ema.rs:55`, `crates/signals/src/signals/volume_clocked_ema.rs:67`, `crates/signals/src/signals/volume_clocked_ema.rs:109`, `crates/signals/src/signals/bollinger_band.rs:85`, `crates/signals/src/signals/trade_attr_impulse.rs:73`, `crates/signals/src/signals/aggregate.rs:161`

**Impact.** The EMA follows a short book manipulation much faster than its length shows, and the fair value moves with it. With a constant clock, the number of book updates sets the decay speed.

**Evidence.**

- `crates/signals/src/signals/ema.rs:52-54`: `` `fn on_signal_update(&mut self, ctx: &SignalContext) -> SignalUpdate { self.update_if_clocked(ctx) }` crates/signals/src/signals/ema.rs:84-85: `if !self.clock_active(ctx) { return SignalUpdate::none();` (level check, not an edge check) crates/signals/src/signals/bollinger_band.rs:85-86: `if self.clock_active(ctx) { return self.sample(ctx);` crates/signals/src/signals/trade_attr_impulse.rs:72-73: `fn on_after_packet(&mut self, _ctx: &SignalContext) -> SignalUpdate { self.set_number_and_validity(Some(0.0))` crates/signals/src/signals/aggregate.rs:161: `let rising = active && !self.sample_active;` (Aggregate has the edge check that the EMA types do not have) ``

**Recommendation.** Sample one time for each clock pulse: keep the clock state and sample only on the change to nonzero, as Aggregate does. For VolumeClockedEMA, use each weight impulse one time. Write the rule in docs/reference/signal-types.md.

**Verification.** No verifier examined this report.

<a id="rsk-24"></a>
### RSK-24 · Info · Live trading starts with optional order caps and an optional short limit, and an explicit drawdown limit of 0 turns the drawdown stop off, with no warning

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

<a id="rsk-25"></a>
### RSK-25 · Info · The Aggressor does not decrease an IOC to the remaining position limit, but the documentation says that it does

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
