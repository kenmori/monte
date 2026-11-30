# Off-chain venue order entry

This file has the findings with the prefix `VEN` of the security review of commit `471d225f`. [README.md](README.md) has the summary, the method, and the meaning of each field.

| ID | Severity | Status | Finding |
| --- | --- | --- | --- |
| [VEN-01](#ven-01) | Medium | Verified | HelloTrade fills settled from the order history get a fee 10,000 times too large |
| [VEN-02](#ven-02) | Medium | Verified | Resting orders stay on Lighter and HelloTrade after a fatal stop when the closing cancel-all fails, for a maximum of 28 or 30 days |
| [VEN-03](#ven-03) | Medium | Verified | The Lighter connection renewal drops messages, and a fill in the renewal window is not counted |
| [VEN-04](#ven-04) | Medium | Verified | A Lighter fill against the liquidation order of another account stops the venue |
| [VEN-05](#ven-05) | Low | Verified | After a lost Hyperliquid connection, resting orders stay on the book for more than 1 minute before a cancel attempt, and without limit when REST also fails |
| [VEN-06](#ven-06) | Low | Verified | Hyperliquid fills that the adapter counted are not reported when a later entry of the same message is fatal |
| [VEN-07](#ven-07) | Low | Verified | Hyperliquid order entry has no deadline for post replies and no check for a lost fill or order update |
| [VEN-08](#ven-08) | Low | Verified | MultiLiveVenue does not pass cancel_all on, so a live graceful shutdown never sends the cancel-all request of the venue |
| [VEN-09](#ven-09) | Low | Verified | The Lighter position readers take a missing or unusual sign value as a long position |
| [VEN-10](#ven-10) | Low | Verified | `WorkerVenue::check_health` reports a venue worker thread that panicked as healthy |
| [VEN-11](#ven-11) | Low | Verified | HelloTrade adapter ignores an Executed report for an order that it no longer tracks |
| [VEN-12](#ven-12) | Low | Verified | Hyperliquid signed actions carry no expiry, and an order that recovery writes off can land later and rest without management |
| [VEN-13](#ven-13) | Low | Verified | Hyperliquid startup does not confirm that the signing key trades the configured account |
| [VEN-14](#ven-14) | Low | Verified | Lighter counts each reply without code 200 as a refusal, although the venue can accept the batch |
| [VEN-15](#ven-15) | Low | Verified | Lighter recovery applies trade history from before the process start and stops on it |
| [VEN-16](#ven-16) | Low | Verified | The venue event queue has no limit and drain_venue loops until the queue is empty |
| [VEN-17](#ven-17) | Info | Verified | HelloTrade and Lighter orders sign deadlines that are longer than the strategy needs |
| [VEN-18](#ven-18) | Info | Verified | The HelloTrade order entry page says that a lost connection is fatal with no reconnect, but the adapter reconnects and continues to trade |
| [VEN-19](#ven-19) | Info | Verified | The Hyperliquid adapter makes few cross-checks on venue data: asset index, fill price, fill size, and batch status |

<a id="ven-01"></a>
### VEN-01 · Medium · HelloTrade fills settled from the order history get a fee 10,000 times too large

- Severity: Medium. Status: Verified. Category: other.
- Components: HelloTrade recovery settlement (crates/venues/src/hellotrade/orders/settle.rs); Strategy PnL and drawdown limits (crates/strategy/src/state.rs)
- Locations: `crates/venues/src/hellotrade/orders/settle.rs:107`, `crates/venues/src/hellotrade/orders/settle.rs:92`, `crates/venues/src/hellotrade/orders/settle.rs:94`, `crates/venues/src/hellotrade/orders.rs:675`, `crates/execution/src/fees.rs:25`, `crates/strategy/src/state.rs:269`, `crates/strategy/src/state.rs:190`, `crates/venues/src/fees.rs:63`

HelloTradeOrders::settle builds a missed fill in recovery and computes its fee as price times quantity times the fee value in basis points, with no division by 10,000. The normal fill path uses FeeBps::fee_quote, which divides by 10,000. With the default taker fee of 2 bps, the fee of a settled fill is 2 times its notional value, and the strategy subtracts this fee from its quote PnL. The false loss can trip the drawdown limits.

**Attacker.** No attacker is necessary: a normal loss of the trading connection has the effect. An attacker on the network path who resets the connection can also cause it, but that attacker can already stop the venue, thus the defect adds no new capability.

**Preconditions.** The trading connection ends while an order is open, and the order fills before the reports return. The fee value for that order is not zero. A default Quoter rests orders that are not post-only (post_only defaults to false, crates/config/src/actor_config.rs:210-211), and the HelloTrade capability entry does not require post-only, thus the default taker fee of 2 bps applies to its resting quotes. A post-only order is affected only when maker_fee_bps is not zero.

**Attack path.**

1. The trading connection ends. Session::recover starts (crates/venues/src/hellotrade/live/recovery.rs:164).
2. Session::settle reads the order record and calls HelloTradeOrders::settle (recovery.rs:242-253).
3. settle selects self.fees.maker or self.fees.taker, which are in basis points (crates/venues/src/hellotrade/orders/settle.rs:91-95).
4. settle emits the missed fill with fee_quote = price \* quantity \* rate, with no division (settle.rs:107). The normal path divides by 10,000 (crates/venues/src/hellotrade/orders.rs:675, crates/execution/src/fees.rs:25).
5. The strategy engine gives the Filled event to apply_fill, which subtracts fee_quote from the quote PnL (crates/strategy/src/state.rs:269-272).
6. The drawdown check reads that PnL and can set the mode to Stopped or ReducePosition (state.rs:190-202).

**Impact.** With the default taker fee, the fee of the settled fill is 2 times its notional value. The correct fee is 0.0002 times its notional value. The quote PnL shows a false loss, and the drawdown limits can reduce or stop the strategy. With a negative maker_fee_bps (a rebate) on a post-only order, the PnL shows a false gain that raises the high-water mark and removes a drawdown that exists at that time. Later losses still count from the new high-water mark. Post-trade records keep the wrong fee. The position stays correct, because settle adds the missed quantity.

**Evidence.**

- `crates/venues/src/hellotrade/orders/settle.rs:107`: `fee_quote: price * quantity * rate,` The settled fee uses the bps value as a fraction. No division by 10,000 occurs.
- `crates/venues/src/hellotrade/orders/settle.rs:94`: `(FillLiquidity::Unknown, self.fees.taker)` The rate is the raw taker value in basis points for an order that is not post-only.
- `crates/venues/src/hellotrade/orders.rs:675`: `fee_quote: fees.fee_quote(liquidity, price * quantity),` The normal fill path uses the FeeBps helper.
- `crates/execution/src/fees.rs:25`: `notional * bps / 10_000.0` The helper divides by 10,000.
- `crates/strategy/src/state.rs:269`: `self.quote_pnl -= fill.price * fill.quantity + fill.fee_quote;` The strategy subtracts the fee from the quote PnL that the drawdown limits read.
- `crates/venues/src/hellotrade/tests.rs:620`: `&& *fee_quote == 0.0` The settlement test uses a post-only order with a zero maker fee, thus it does not show the error.

**Existing mitigations.** The default maker fee is 0 bps (crates/venues/src/fees.rs:63), thus a post-only Quoter with default fees gets the correct value of zero. Config validation limits the fee magnitude to below 100 bps (crates/config/src/validation.rs:1146-1155), but it does not correct the unit. The position accounting is not affected.

**Recommendation.** In HelloTradeOrders::settle in crates/venues/src/hellotrade/orders/settle.rs, compute the fee with self.fees.fee_quote(liquidity, price \* quantity) and remove the rate variable. In crates/venues/src/hellotrade/tests.rs, add a settlement test with a maker fee that is not zero and a settlement test with an order that is not post-only.

**Verification.** Two verifiers examined the weakness and confirmed the unit error, the path to the strategy PnL, and the medium severity. One verifier corrected the precondition (resting quotes of a default Quoter are affected, not only IOC orders), the attacker (the main case is a normal connection loss), the category (accounting integrity, not numeric safety), and the rebate case (the false gain raises the high-water mark).

<a id="ven-02"></a>
### VEN-02 · Medium · Resting orders stay on Lighter and HelloTrade after a fatal stop when the closing cancel-all fails, for a maximum of 28 or 30 days

- Severity: Medium. Status: Verified. Category: risk-control-bypass.
- Components: Lighter order entry (crates/venues/src/lighter); HelloTrade order entry (crates/venues/src/hellotrade); Shared recovery limits (crates/venues/src/live_session.rs); Strategy systemd unit (Restart=no)
- Locations: `crates/venues/src/lighter/live.rs:501`, `crates/venues/src/lighter/live.rs:296`, `crates/venues/src/hellotrade/live.rs:218`, `crates/venues/src/hellotrade/live.rs:205`, `crates/venues/src/lighter/orders.rs:56`, `crates/venues/src/hellotrade/orders.rs:38`, `crates/venues/src/live_session.rs:121`, `crates/venues/src/lighter/tx.rs:110`

The Lighter and HelloTrade adapters give each resting order a fixed lifetime of 28 days and 30 days, and no config field changes these values. When recovery cannot reconnect in 60 seconds, the session ends with a fatal, makes one closing cancel-all attempt, and then only prints a message to stderr. Strategy units use Restart=no, so no process cancels the orders until an operator acts. The orders stay on the book, and a market participant can fill them at prices that are no longer correct.

**Attacker.** An attacker on the network path between the prod host and the venue, or an attacker who floods the host, who then trades as a market participant. A process kill, a power loss, or a venue outage gives the same condition without an attacker.

**Preconditions.** The strategy has resting orders on Lighter or HelloTrade. The connection loss continues through the detection time (silence limit of 60 seconds on Lighter, 30 seconds on HelloTrade), the 60-second reconnect window, and the one closing attempt. Or the venue refuses the closing cancel-all. No operator cancels the orders by hand or starts the strategy again.

**Attack path.**

1. The attacker stops the traffic between the prod host and the venue.
2. The adapter detects the loss by a failed send or ping, or by the silence limit (crates/venues/src/lighter/live.rs:73, crates/venues/src/hellotrade/live.rs:57).
3. Recovery tries to open a session and send a cancel-all, with backoff, for the 60 seconds of RecoveryLimits::reconnect (crates/venues/src/live_session.rs:121). Each attempt fails.
4. The reconnect error becomes a fatal: 'Lighter could not reconnect' (crates/venues/src/lighter/live/recovery.rs:93) or 'HelloTrade could not reconnect' (crates/venues/src/hellotrade/live/recovery.rs:222).
5. The fatal branch makes one more cancel-all attempt. Lighter calls cancel_everything one time (crates/venues/src/lighter/live.rs:296). HelloTrade tries the socket if it is connected, then one new session (crates/venues/src/hellotrade/live.rs:212-218).
6. The attempt fails. The code prints 'check the account by hand' to stderr and makes no more attempts (crates/venues/src/lighter/live.rs:516, crates/venues/src/hellotrade/live.rs:221).
7. The strategy unit has Restart=no (docs/operations/users-and-permissions.md:89), so the startup cancel of a new run does not occur until an operator starts the strategy.
8. The orders stay on the venue until an operator acts or until they expire: 28 days on Lighter (crates/venues/src/lighter/orders.rs:588), 30 days on HelloTrade (crates/venues/src/hellotrade/orders.rs:242).
9. The attacker, or any market participant, fills the stale orders when the market price moves through them.

**Impact.** The account has open orders, and then a perp position, that no process manages. A market participant fills the stale quotes at prices that are no longer correct. The size of the resting orders bounds the direct loss, but the market risk of the position that results continues. The exposure continues until an operator cancels the orders or starts a new run, with an upper limit of 28 days (Lighter) or 30 days (HelloTrade). The repository documents no alert for a stopped strategy with orders on the book. Two related cases exist. On Lighter, a refused closing cancel-all (for example an HTTP 429, crates/venues/src/lighter/live/rest.rs:99) gets no retry (crates/venues/src/lighter/live.rs:508). On HelloTrade, a shutdown during recovery makes one attempt on the current socket and discards the result without a message (crates/venues/src/hellotrade/live.rs:205), so the operator gets no indication that orders remain. A rate limit does not cause the fatal. It only defeats the one closing attempt when a fatal occurs for a different reason.

**Evidence.**

- `crates/venues/src/lighter/orders.rs:56`: `const ORDER_LIFETIME_MS: i64 = 28 * 24 * 60 * 60 * 1_000;` Each Lighter order that is not IOC gets this expiry at line 588. No config field changes it.
- `crates/venues/src/hellotrade/orders.rs:38`: `const RESTING_DEADLINE_SECS: u64 = 30 * 86_400;` Each HelloTrade GTC limit order gets this deadline at line 242. The comment at lines 35-37 gives a venue minimum of 7 days.
- `crates/venues/src/live_session.rs:121`: `reconnect: Duration::from_secs(60),` The reconnect window. After it, the adapters change the last error into a fatal.
- `crates/venues/src/lighter/live.rs:516`: `"Lighter could not cancel resting orders ({error}); check the account by hand"` The only action after a failed closing cancel-all on Lighter. No retry and no telemetry follow.
- `crates/venues/src/hellotrade/live.rs:205`: `let _ = self.cancel_all_on_socket().await;` The HelloTrade shutdown branch discards the result of its last cancel-all attempt without a message.
- `docs/operations/users-and-permissions.md:89`: `Restart=no` The documented strategy unit does not restart, so the startup cancel runs only after an operator starts the strategy.

**Existing mitigations.** Recovery sends a cancel-all on each reconnect attempt in the 60-second window (crates/venues/src/lighter/live/recovery.rs:99-113, crates/venues/src/hellotrade/live/recovery.rs:228-233). The next startup cancels resting orders and refuses to start when orders remain (crates/venues/src/resting_at_startup.rs:67-100). The fatal error goes to the strategy and to stderr. docs/operations/live-strategies.md:294-295 tells operators that a run can leave orders on the book. The size of the resting orders bounds the direct loss.

**Recommendation.** In cancel_everything (crates/venues/src/lighter/live.rs:501) and in the HelloTrade fatal and shutdown branches (crates/venues/src/hellotrade/live.rs:204-224), retry the closing cancel-all with backoff for a limited time, for example with retry_until from crates/venues/src/live_session.rs. Make the HelloTrade shutdown branch try cancel_all_on_new_session and print the failure. Publish a failed closing cancel as a telemetry state that the Live Viewer shows, not only as a stderr line. Use a venue dead man's switch or scheduled cancel where the venue has one: the Lighter CancelAllOrders transaction has TimeInForce and Time fields that crates/venues/src/lighter/tx.rs:110 always sets to 0, but the repository does not show that Lighter accepts a scheduled value, so confirm this with the venue documentation first. Decrease ORDER_LIFETIME_MS and RESTING_DEADLINE_SECS to the shortest values that the venue and the strategy permit; the HelloTrade minimum is 7 days, so this change alone gives a small benefit there. The one-attempt closing cancel is a pattern in the venue adapters, so apply the retry in the shared design. In docs/venues/order-entry/lighter.md and docs/venues/order-entry/hellotrade.md, state the order lifetime, the fact that the closing cancel can fail, and the manual cancel procedure. Correct the 'No reconnect' statement at docs/venues/order-entry/hellotrade.md:135, because the code recovers a lost connection.

**Verification.** Two verifiers examined the weakness and both confirmed it with changes at severity medium. They corrected these points: the closing cancel-all is one more attempt after the retries in the 60-second reconnect window, 28 and 30 days are upper limits and the exposure ends when an operator acts, a rate limit defeats the closing attempt but does not cause the fatal, and a shorter HelloTrade lifetime cannot go below 7 days. The writer of this entry read each cited line again and found the quotes exact.

<a id="ven-03"></a>
### VEN-03 · Medium · The Lighter connection renewal drops messages, and a fill in the renewal window is not counted

- Severity: Medium. Status: Verified. Category: other.
- Components: Lighter order entry session (crates/venues/src/lighter/live.rs); Lighter order state (crates/venues/src/lighter/orders/updates.rs)
- Locations: `crates/venues/src/lighter/live.rs:485`, `crates/venues/src/lighter/live.rs:487`, `crates/venues/src/lighter/live.rs:553`, `crates/venues/src/lighter/live.rs:342`, `crates/venues/src/lighter/orders/updates.rs:35`, `crates/venues/src/lighter/orders/updates.rs:234`, `crates/venues/src/lighter/orders/updates.rs:87`, `docs/venues/order-entry/lighter.md:150`

The Lighter session replaces its websocket connection every 6 hours. During the replacement, the session does not read the old connection, discards the frames of the subscription handshake on the new connection, and then drops the old connection with its unread frames. A fill, an order update, or a transaction outcome in this window is lost, and no recovery runs after a successful renewal. The position of the adapter then differs from the position on the venue, and no event shows the difference.

**Attacker.** No attacker position is necessary. The effect occurs by chance when an order of the strategy fills or ends in the renewal window. A market participant cannot see or select the renewal time. An attacker on the network path can delay the new connection and make the window longer, up to the two 15-second limits.

**Preconditions.** The connection is 6 hours old (CONNECTION_LIFETIME), counted from the last open or recovery. An order of the strategy fills or ends while renew_connection opens the second connection. The usual window is one TLS connect and one subscription exchange. The maximum window is approximately 30 seconds: 15 seconds for the connect (crates/venues/src/live_session.rs:25) and 15 seconds for the subscription handshake (crates/venues/src/lighter/live.rs:65).

**Attack path.**

1. The heartbeat branch of Session::trade calls renew_connection when the connection is 6 hours old (crates/venues/src/lighter/live.rs:342-343).
2. renew_connection awaits open_session (live.rs:485). The select loop does not run during this await, thus no code reads the old socket.
3. open_session reads frames from the new socket until the account_orders and account_all_trades channels answer. It uses only the type of each frame and discards the content, also for an update frame (live.rs:553-562).
4. renew_connection puts the new socket in place and drops the old socket with its unread frames (live.rs:487-488).
5. A fill in the window is in a dropped frame, in a discarded handshake frame, or only in the subscription snapshot. on_message applies trades only from update frames (crates/venues/src/lighter/orders/updates.rs:35), thus the snapshot does not count the fill.
6. apply_trade is the only code that changes the position and emits Filled. It does not run for the lost trade. If the order update arrives later, try_finish waits for trades that do not come (updates.rs:234-236). No error occurs and no time limit ends the wait.

**Impact.** The position of the adapter and the position on the venue become different, and no event shows the difference. The strategy applies its position limits and its skew to a wrong position. A fully filled order stays open in the adapter. A later cancel of that order gets no answer, because the code ignores the order-gone error for a cancel (crates/venues/src/lighter/orders/updates.rs:87). A lost account_tx outcome leaves a placement without an answer. The difference stays until the next recovery or restart, because only recovery compares the position with the account (crates/venues/src/lighter/live/recovery.rs:166-180). No funds move to an attacker.

**Evidence.**

- `crates/venues/src/lighter/live.rs:27`: `//! messages on both meanwhile are applied once (trades by ID, updates` The module text states an overlap of the two connections. The code does not read the two connections together.
- `crates/venues/src/lighter/live.rs:485`: `match open_session(&self.websocket_url, &self.rest, market, &token).await {` The renewal awaits the new session. The old socket is not read during this time.
- `crates/venues/src/lighter/live.rs:487`: `let old = std::mem::replace(&mut self.socket, socket);` The new socket replaces the old socket. The next line drops the old socket with its unread frames.
- `crates/venues/src/lighter/live.rs:562`: `pending.retain(|pending| *pending != channel);` The handshake uses only the channel name of each frame. It applies no frame to the order state.
- `crates/venues/src/lighter/orders/updates.rs:35`: `if kind.starts_with("update/") {` Trades from the subscription snapshot are not applied.
- `crates/venues/src/lighter/orders/updates.rs:234`: `if order.filled < ending.venue_filled {` An order that ends with fewer counted trades than the venue amount waits with no event and no time limit.

**Existing mitigations.** A failed renewal starts recovery, which settles the open orders through REST and checks the position against the account. A later recovery reads the trade history and can count the fill late. No control detects the loss during normal operation. The venue page lists the 6-hourly connection renewal as not checked live (docs/venues/order-entry/lighter.md:276-277).

**Recommendation.** In renew_connection in crates/venues/src/lighter/live.rs, keep the old socket open and read it together with the new socket for a short overlap. Apply the frames from the two connections through on_message: seen_trades removes duplicate trades, and the order updates are idempotent. In open_session, return the update frames of the handshake to the caller and do not discard them. As a simpler alternative, run Session::settle after each renewal, to read the trade history and compare the position with the account. Add a time limit for an order that waits in try_finish for its trades, and start recovery when the limit passes. Correct the module text at live.rs:25-28 and docs/venues/order-entry/lighter.md:150-152 if the design stays without an overlap.

**Verification.** Two verifiers examined the weakness and confirmed the code path and the medium severity. They corrected the window limit from 15 seconds to approximately 30 seconds, stated that a market participant cannot select the renewal time, and added the cancel that gets no answer and the documentation that states an overlap.

<a id="ven-04"></a>
### VEN-04 · Medium · A Lighter fill against the liquidation order of another account stops the venue

- Severity: Medium. Status: Verified. Category: denial-of-service.
- Components: Lighter fill attribution (crates/venues/src/lighter/orders/updates.rs); Lighter order entry session (crates/venues/src/lighter/live.rs)
- Locations: `crates/venues/src/lighter/orders/updates.rs:300`, `crates/venues/src/lighter/orders/updates.rs:42`, `crates/venues/src/lighter/live.rs:414`, `crates/venues/src/lighter/live.rs:292`, `crates/venues/src/lighter/orders/settle.rs:91`, `crates/venues/src/lighter/orders.rs:30`, `crates/venues/src/lighter/order_entry_tests.rs:869`, `docs/venues/order-entry/lighter.md:272`

apply_trade returns a fatal error for each trade record that names the account and has a type that is not trade. The check runs before the read of the client order index and does not look at the maker or taker role. If Lighter reports a maker fill of a resting order against the liquidation order of another account with the type liquidation, the venue stops and the strategy stays stopped until an operator starts it again. The repository does not confirm this venue payload live.

**Attacker.** A market participant who controls a second Lighter account and lets it reach liquidation. The liquidation of any account by normal market movement has the same effect with no attacker.

**Preconditions.** The strategy has a resting order at or near the best price, because a liquidation order fills the best-priced resting orders and the attacker cannot select the maker. Lighter sends the maker a record on account_all_trades with a type that is not trade. This payload is not proven in the repository: the venue page lists the account_all_trades payloads as not checked live (docs/venues/order-entry/lighter.md:272-273). The market data code supports it, because the recorder reads liquidation trades from the same trade message as normal trades (crates/market_data/src/lighter.rs:379).

**Attack path.**

1. The Quoter rests an order at or near the best price.
2. The attacker opens a small position with high leverage on a second account and lets it reach liquidation. A liquidation of another account by market movement has the same effect.
3. Lighter matches the liquidation order with the resting order. The trade record names the strategy account as bid or ask and has the type liquidation.
4. on_message passes the record to apply_trade (crates/venues/src/lighter/orders/updates.rs:37-43).
5. apply_trade returns a fatal error for each type that is not trade, before it reads the client order index (updates.rs:299-302).
6. on_frame makes the error a SessionEnd::Fatal (crates/venues/src/lighter/live.rs:411-417). Session::run stops the venue, sends one cancel-all, and refuses each later request (live.rs:292-301).
7. Recovery does not avoid the stop, because apply_trades applies the trade history through the same apply_trade (crates/venues/src/lighter/orders/settle.rs:91).

**Impact.** The strategy stops and its position has no management until an operator starts it again, because the documented strategy unit uses Restart=no (docs/operations/users-and-permissions.md:89). A competitor can repeat the action at the cost of one small liquidation. Liquidation cascades stop the strategy in the periods of highest volatility. The Filled events of earlier trades in the same message are lost for the post-trade records of that run, while the adapter keeps their position changes. The next start reads the position from the account, thus the position error does not continue.

**Evidence.**

- `crates/venues/src/lighter/orders/updates.rs:300`: `if kind != "trade" {` The check runs for each record that names the account, before the read of the client order index and with no maker or taker test.
- `crates/venues/src/lighter/orders/updates.rs:301`: `return Err(fatal(format!("Lighter {kind} of the account: {trade}")));` The record causes a fatal error.
- `crates/venues/src/lighter/orders/updates.rs:42`: `self.apply_trade(trade, &mut events)?;` on_message returns the error, thus the events of earlier trades in the same message are lost.
- `crates/venues/src/lighter/orders.rs:30`: `//! this run did not issue is fatal, and so is one liquidating or` The module text shows the assumption that each such record liquidates or deleverages this account.
- `crates/venues/src/lighter/order_entry_tests.rs:869`: `liquidation["type"] = json!("liquidation");` The test builds a maker record for an open order of this run, sets the type liquidation, and expects the error.
- `crates/market_data/src/lighter.rs:379`: `for trade in message.trades.into_iter().chain(message.liquidation_trades) {` The recorder reads liquidation trades together with normal trades, which supports that a liquidation order takes resting liquidity.

**Existing mitigations.** The stop is fail-safe: the session sends one cancel-all for the market, and a restart reads the position from the account. The attacker cannot select the maker of the liquidation trade.

**Recommendation.** In apply_trade in crates/venues/src/lighter/orders/updates.rs, move the type check after the read of the client order index and the is_maker_ask field. Treat a record with a type that is not trade as fatal only when the account is the taker of the record, or when the record names no open client order index of this run. Count a maker fill of a tracked order as a normal fill. Change the test at crates/venues/src/lighter/order_entry_tests.rs:868-873 to cover the two cases. Confirm the account_all_trades payload for a maker fill against a liquidation order on the venue before the release, and record the result in docs/venues/order-entry/lighter.md.

**Verification.** Two verifiers examined the weakness and confirmed the code path and the medium severity. They corrected the entry on three points: the venue payload is a precondition that the repository does not prove, the same fatal error occurs in recovery, and the lost Filled events affect only the post-trade records of that run. The confidence is medium because the payload is not checked live.

<a id="ven-05"></a>
### VEN-05 · Low · After a lost Hyperliquid connection, resting orders stay on the book for more than 1 minute before a cancel attempt, and without limit when REST also fails

- Severity: Low. Status: Verified. Category: network-transport.
- Components: Hyperliquid session heartbeat (crates/venues/src/hyperliquid/live.rs); Hyperliquid recovery (crates/venues/src/hyperliquid/live/recovery.rs); Session limits (crates/venues/src/live_session.rs)
- Locations: `crates/venues/src/hyperliquid/live.rs:242`, `crates/venues/src/hyperliquid/live.rs:62`, `crates/venues/src/hyperliquid/live.rs:59`, `crates/venues/src/live_session.rs:121`, `crates/venues/src/hyperliquid/live/recovery.rs:55`, `crates/venues/src/hyperliquid/live.rs:352`, `crates/venues/src/hyperliquid/live.rs:613`, `docs/venues/order-entry/hyperliquid.md:142`

The session finds a silent connection only on a 20 s heartbeat tick against a 50 s limit, and recovery then tries to reconnect for 60 s without a REST cancel. Resting orders thus stay at old prices for approximately 2 minutes or more before the first cancel attempt. When REST also fails, the one REST sweep fails, the log tells the operator to check the account by hand, and no dead man's switch on the venue cancels the orders.

**Impact.** The resting orders stay on the book while the price moves, and other participants can trade against them. The per-order caps bound the loss to the total resting size times the price move.

**Evidence.**

- `crates/venues/src/hyperliquid/live.rs:242`: `if self.last_frame.elapsed() > SILENCE_LIMIT {` The check runs only on the 20 s heartbeat tick (line 59) against the 50 s limit (line 62). Detection takes 50 s to 70 s after the last frame.
- `crates/venues/src/hyperliquid/live.rs:352`: `if let Err(error) = self.rest.cancel_resting(&mut self.orders).await {` The fatal path calls the REST sweep one time. On failure, it only prints a message. `cancel_resting` reads the open orders one time and sends one cancel action (lines 604 to 616).

**Recommendation.** Arm the venue dead man's switch (`scheduleCancel`) at startup and move it forward while the session is healthy. Decrease `SILENCE_LIMIT` and treat a missing pong after a few seconds as a lost connection. At the start of `Session::recover`, call `Rest::cancel_resting` in parallel with `reconnect`. In `cancel_everything`, read `openOrders` again after the sweep and repeat, as the startup cancel does.

**Verification.** One verifier examined the weakness and confirmed it with changes at severity low. The verifier corrected the times: detection takes 50 s to 70 s, and a reconnect attempt in progress at the 60 s limit can continue for its connect and handshake timeouts, so the time before the REST sweep can be more than 2 minutes. The verifier also corrected the documentation quote to docs/venues/order-entry/hyperliquid.md:142.

<a id="ven-06"></a>
### VEN-06 · Low · Hyperliquid fills that the adapter counted are not reported when a later entry of the same message is fatal

- Severity: Low. Status: Verified. Category: other.
- Components: Hyperliquid message handling (crates/venues/src/hyperliquid/live.rs `on_frame`, orders.rs `on_message` and `apply_fill`, live/recovery.rs `settle`); Strategy runner (crates/strategy/src/runner.rs `poll_venue`)
- Locations: `crates/venues/src/hyperliquid/orders.rs:537`, `crates/venues/src/hyperliquid/live.rs:310`, `crates/venues/src/hyperliquid/orders.rs:545`, `crates/venues/src/hyperliquid/orders.rs:826`, `crates/strategy/src/runner.rs:353`, `crates/venues/src/hyperliquid/live/recovery.rs:135`

`on_message` collects `Filled` events in a local vector and returns through `?` on the first error, so the events of the valid fills before the error drop although `apply_fill` already changed the position and `seen_fills`. The runner also calls `check_health` before it polls, so events that the worker emitted before the fatal report are lost when the main thread did not read them. The fill records and the last position of the run then miss fills that the venue made.

**Impact.** The fill records and the PnL of a run that already stops are wrong. The next startup reads the position from the account, so the position becomes correct again.

**Evidence.**

- `crates/venues/src/hyperliquid/orders.rs:537`: `self.apply_fill(fill, &mut events)?;` An error on a later fill drops the events of the earlier fills. `apply_fill` changes `seen_fills` and `position` (orders.rs:826-827) before it parses the price and fee.
- `crates/strategy/src/runner.rs:353`: `self.venue.check_health()?;` The health check runs before `poll_with_timing`, so the runner does not read events that are already in the channel after a fatal report.

**Recommendation.** Make `HyperliquidOrders::on_message`, `check_parked_fills`, and `apply_fills` return the events that they collected together with the error, and emit them in `Session::on_frame` and `settle` before `output.stop`. In `StrategyRunner::poll_venue`, drain the event channel before the runner acts on the fatal error from `check_health`. In `apply_fill`, parse the price, size, and fee before the state changes. In `expect_post_reply`, continue to apply fills and order updates during the last cancel-all.

**Verification.** One verifier examined the weakness and confirmed it at severity low. The verifier added the loss path through `check_health` in the runner and corrected the recommendation: to emit the events before `output.stop` is not sufficient without a drain of the event channel.

<a id="ven-07"></a>
### VEN-07 · Low · Hyperliquid order entry has no deadline for post replies and no check for a lost fill or order update

- Severity: Low. Status: Verified. Category: trust-in-external-data.
- Components: Hyperliquid order state (crates/venues/src/hyperliquid/orders.rs, orders/replies.rs, orders/modify.rs); Hyperliquid trade loop (crates/venues/src/hyperliquid/live.rs)
- Locations: `crates/venues/src/hyperliquid/orders.rs:432`, `crates/venues/src/hyperliquid/orders.rs:68`, `crates/venues/src/hyperliquid/orders/replies.rs:174`, `crates/venues/src/hyperliquid/live.rs:242`, `crates/venues/src/hyperliquid/orders/modify.rs:60`, `crates/venues/src/hyperliquid/live/recovery.rs:161`

A sent post stays in `in_flight` until a reply arrives or the connection is lost, and no timer removes it. When 64 posts have no reply, the adapter sends no placement, cancel, or modify, and pongs keep the silence limit from starting a recovery. A cancel reply that says the order is gone also emits no event, so a fill message that does not arrive leaves the order in an unknown state until the next reconnect or a manual stop.

**Impact.** The strategy cannot cancel or move its resting orders, and nothing reports this condition. A fill that the venue made can be absent from the position of the strategy. Both conditions end at the next reconnect or stop.

**Evidence.**

- `crates/venues/src/hyperliquid/orders.rs:432`: `if self.in_flight.len() >= MAX_POSTS_IN_FLIGHT {` At the limit of 64 posts (orders.rs:68), the cancels go to a queue and the function sends nothing.
- `crates/venues/src/hyperliquid/live.rs:242`: `if self.last_frame.elapsed() > SILENCE_LIMIT {` The silence check is the only timer in the trade loop. Each frame, including a pong, resets it.

**Recommendation.** Give each entry of `in_flight` in `HyperliquidOrders::post` a reply deadline. When the deadline expires, treat the connection as lost and run recovery. After a cancel reply that says the order is gone in `on_cancel_status`, read `orderStatus` after a short time, or report `RejectReason::OrderAlreadyFilled` so that the pending fill shutdown of the live loop applies. Compare the position with `clearinghouseState` at a fixed interval in the trade loop.

**Verification.** One verifier examined the weakness and confirmed both paths and each cited line at severity low, with no corrections. The verifier added that only the venue endpoint can drop selected messages.

<a id="ven-08"></a>
### VEN-08 · Low · MultiLiveVenue does not pass cancel_all on, so a live graceful shutdown never sends the cancel-all request of the venue

- Severity: Low. Status: Verified. Category: risk-control-bypass.
- Components: MultiLiveVenue (crates/runtime/src/bin/algo_mm_bot/multi_venue.rs); ExecutionVenue trait defaults (crates/execution/src/venue.rs); Graceful shutdown in the strategy runner
- Locations: `crates/runtime/src/bin/algo_mm_bot/multi_venue.rs:200`, `crates/execution/src/venue.rs:87`, `crates/execution/src/venue.rs:117`, `crates/runtime/src/bin/algo_mm_bot/multi_venue.rs:286`, `crates/strategy/src/runner.rs:491`, `crates/venues/src/worker.rs:359`, `crates/core/src/venue_capabilities.rs:89`, `docs/venues/order-entry/README.md:40`

Each live run wraps its venues in MultiLiveVenue, and its ExecutionVenue implementation has no cancel_all. The trait default thus changes the shutdown cancel-all to one cancel for each order that the Strategy knows, and WorkerVenue::cancel_all is never called in a live run. On HelloTrade and Lighter, an order on the account that the Strategy does not know stays on the book after a graceful shutdown, although the documentation says that one cancel-all request removes it.

**Impact.** A graceful shutdown cancels only the known orders. An unknown order stays on the book until the next start, which cancels resting orders, or until an operator cancels it.

**Evidence.**

- `crates/execution/src/venue.rs:89`: `self.send_batch(&requests)` The default cancel_all (line 87) sends one cancel for each order. MultiLiveVenue (multi_venue.rs:200) does not override it.
- `crates/core/src/venue_capabilities.rs:89`: `` /// - Make every `ExecutionVenue` wrapper pass `cancel_all` on, as `` The capability comment states the rule that MultiLiveVenue does not follow.

**Recommendation.** Add `cancel_all` to `impl ExecutionVenue for MultiLiveVenue` in crates/runtime/src/bin/algo_mm_bot/multi_venue.rs. Route the cancels to the `cancel_all` of the venue slot of the instrument. Add a test that a live shutdown on a cancel_all venue queues `WorkerCommand::CancelAll`. Correct docs/operations/live-strategies.md:320, which names only HelloTrade.

**Verification.** One verifier examined the weakness and confirmed it at severity low with no corrections. A second reviewer reported the same weakness without a verdict. The writer of this entry confirmed the quoted lines.

<a id="ven-09"></a>
### VEN-09 · Low · The Lighter position readers take a missing or unusual sign value as a long position

- Severity: Low. Status: Verified. Category: trust-in-external-data.
- Components: Lighter account position read (crates/venues/src/lighter/orders/settle.rs); lighter_balances in crates/venues/src/wallet_balances.rs; Starting position read (crates/runtime/src/venue_position.rs)
- Locations: `crates/venues/src/lighter/orders/settle.rs:157`, `crates/venues/src/wallet_balances.rs:456`, `crates/venues/src/wallet_balances.rs:455`, `crates/runtime/src/venue_position.rs:47`

The two Lighter position parsers do not refuse an unknown `sign` value. The settle parser uses 1 when the field is absent, a string, or a float, and the balance parser takes each value other than the integer -1 as long and removes a minus sign from the size text. A short position in a reply with an unusual format thus reads as a long position of the same size at startup and in recovery.

**Impact.** The Strategy starts from the wrong position and trades in the direction that makes the real short position larger. The recovery check uses the same parser, so it finds the error only after a counted fill.

**Evidence.**

- `crates/venues/src/lighter/orders/settle.rs:157`: `let sign = position["sign"].as_i64().unwrap_or(1);` A missing or non-integer sign becomes 1. Lines 158 to 162 then use the absolute size as positive.
- `crates/venues/src/wallet_balances.rs:456`: `size += if position["sign"].as_i64() == Some(-1) {` Only the integer -1 gives a short position. Line 455 removes a minus sign from the size text.

**Recommendation.** In `account_position` (crates/venues/src/lighter/orders/settle.rs) and `lighter_balances` (crates/venues/src/wallet_balances.rs), accept only the integers 1 and -1 for a position that is not zero. Refuse a size text that has a minus sign. Return an error for each other shape, so that startup stops. Use one shared function for the two parsers.

**Verification.** One verifier examined the weakness and confirmed it at severity low. The verifier added that the two parsers are different: the settle parser takes each negative integer as short, and the balance parser takes only -1 as short. A second reviewer reported the same weakness without a verdict.

<a id="ven-10"></a>
### VEN-10 · Low · `WorkerVenue::check_health` reports a venue worker thread that panicked as healthy

- Severity: Low. Status: Verified. Category: other.
- Components: Shared venue worker `WorkerVenue` (crates/venues/src/worker.rs); Venues that use `WorkerVenue`: Hyperliquid, Lighter, HelloTrade, and the EVM venues
- Locations: `crates/venues/src/worker.rs:385`, `crates/venues/src/worker.rs:298`, `crates/venues/src/worker.rs:335`, `crates/strategy/src/runner.rs:353`, `crates/venues/src/hyperliquid/orders.rs:832`

`check_health` reads the fatal channel with `try_recv().ok()`, so a disconnected channel gives the same result as no error. The worker thread starts without `catch_unwind`, so a panic ends the thread with no fatal report and no cancel sweep. The strategy continues with resting orders that nothing manages until its next request fails with `venue thread has stopped`; the shutdown cancels then fail too, because they use the same queue.

**Impact.** Orders rest on the venue with no management and no cancel sweep until the next startup or a manual cancel. Fills in that time do not reach the strategy.

**Evidence.**

- `crates/venues/src/worker.rs:385`: `self.health = self.fatal.try_recv().ok();` A disconnected fatal channel gives `None`, and `check_health` returns `Ok(())`.
- `crates/venues/src/worker.rs:298`: `.spawn(move || run(output))` The worker body runs with no `catch_unwind`. A panic sends no fatal error.

**Recommendation.** In `WorkerVenue::check_health`, match on `TryRecvError::Disconnected` (or on `JoinHandle::is_finished`) and return a fatal `ExecutionError`. Wrap `run(output)` in `std::panic::catch_unwind` in `WorkerVenue::spawn`, report the panic through the fatal channel, and run the cancel sweep of the venue. Use `saturating_mul` for the venue timestamps in crates/venues/src/hyperliquid/orders.rs.

**Verification.** One verifier examined one of the two reports and confirmed it at severity low, with no corrections. The second report describes the same weakness and has no verdict; its examples of panics that venue data can reach in other venues are not confirmed and are not in this entry.

<a id="ven-11"></a>
### VEN-11 · Low · HelloTrade adapter ignores an Executed report for an order that it no longer tracks

- Severity: Low. Status: Verified. Category: trust-in-external-data.
- Components: HelloTrade execution report handling (crates/venues/src/hellotrade/orders.rs); HelloTrade recovery (crates/venues/src/hellotrade/live/recovery.rs)
- Locations: `crates/venues/src/hellotrade/orders.rs:514`, `crates/venues/src/hellotrade/orders.rs:519`, `crates/venues/src/hellotrade/orders.rs:574`, `crates/venues/src/hellotrade/orders/settle.rs:138`, `crates/venues/src/hellotrade/live/recovery.rs:270`, `crates/venues/src/hellotrade/live/recovery.rs:279`

The function on_report drops, with no event, an Executed report for a trader order ID that is in the range this process issued but is not open. A fill of an order that recovery ended with lose, or of an order from a second process on the same wallet on a different host, thus changes the venue position and the strategy does not see it. The adapter reads the position only at startup and in recovery, so the drift can stay for the full session. The adapter also has no order quantity limit and no matchId check, but the order manager refuses an overfill and ignores a repeated fill ID.

**Impact.** Position accounting drifts from the venue position until the next recovery or restart. The strategy then quotes with a wrong position. AGENTS.md:226 requires a fatal for a fill that the strategy did not place.

**Evidence.**

- `crates/venues/src/hellotrade/orders.rs:514`: `if kind == "Executed" && !issued_here {` Only an ID outside the issued range is fatal. For an ID in the range, line 519 returns Ok(()) with no event.
- `crates/venues/src/hellotrade/orders.rs:574`: `self.position += signed(*side, lots);` The adapter adds each fill to its counters with no order quantity limit and no matchId check.

**Recommendation.** In crates/venues/src/hellotrade/orders.rs, keep the trader order IDs of ended orders with the reason for the end. In on_report, make an Executed report fatal when lose or a rejection ended the order. Add a periodic comparison of the adapter position with the account summary during the session, not only at startup and in recovery. After the recovery cancel-all, read the open orders and continue only when the list is empty.

**Verification.** One verifier examined the weakness and confirmed it with changes at severity low. The verifier corrected the impact: a repeated matchId and an overfill affect only the adapter counters, because the order manager stops both. The verifier also added that the recovery cancel-all makes the lost-order path narrow, and that no periodic position check exists.

<a id="ven-12"></a>
### VEN-12 · Low · Hyperliquid signed actions carry no expiry, and an order that recovery writes off can land later and rest without management

- Severity: Low. Status: Verified. Category: cryptography-signing.
- Components: Hyperliquid signing (crates/venues/src/hyperliquid/signing.rs); Hyperliquid recovery after a reconnect (crates/venues/src/hyperliquid/live/recovery.rs, crates/venues/src/hyperliquid/orders/settle.rs); Hyperliquid order state (crates/venues/src/hyperliquid/orders.rs)
- Locations: `crates/venues/src/hyperliquid/signing.rs:120`, `crates/venues/src/hyperliquid/signing.rs:78`, `crates/venues/src/hyperliquid/orders.rs:484`, `crates/venues/src/hyperliquid/orders.rs:511`, `crates/venues/src/hyperliquid/live/recovery.rs:147`, `crates/venues/src/hyperliquid/orders/settle.rs:127`, `crates/venues/src/hyperliquid/orders.rs:654`, `crates/venues/src/hyperliquid/orders.rs:795`

`HyperliquidSigner::sign` signs each websocket post and each REST action with no `expiresAfter` value, so only the nonce window of the venue limits how late an action can land. After a lost connection, recovery polls `orderStatus` for 30 s, and `HyperliquidOrders::lose` then removes an unacknowledged placement and reports `Rejected(NotSent)`. If the venue gets that placement later, the order rests at an old price, `on_order_update` ignores its cloid, and no cancel goes out until a fill of the unknown order causes a fatal error.

**Impact.** One or more orders that the strategy signed rest at old prices without management, and a participant can fill them when the price moves against the account. An IOC order that lands late trades immediately at its limit. The loss is limited to the size of the held orders, and the venue adapter stops after the first fill.

**Evidence.**

- `crates/venues/src/hyperliquid/signing.rs:120`: `let signature = self.sign_with_nonce(&action, nonce, None)?;` `sign` is the only production caller of `sign_with_nonce`, and it passes no expiry. The payload at signing.rs:78 sends `expiresAfter` as nil.
- `crates/venues/src/hyperliquid/orders/settle.rs:127`: `reason: RejectReason::NotSent("Hyperliquid never received the order".to_owned()),` `lose` removes the order at the settle deadline and reports it as not sent. No list of these cloids stays in the order state.

**Recommendation.** In `HyperliquidSigner::sign` (crates/venues/src/hyperliquid/signing.rs:118), pass an expiry of a few seconds after the signing time to `sign_with_nonce` for order and modify actions, and send the same value in `SignedAction::payload` as `expiresAfter`. `action_hash` already supports the field. In `HyperliquidOrders::lose`, keep the cloids that recovery writes off. When `on_order_update` or a later `orderStatus` reply shows one of them as open, cancel it and stop the venue. Poll `orderStatus` for these cloids again some time after recovery.

**Verification.** Two verifiers examined the weakness and confirmed each quote and location, one at severity low and one at severity info for the general statement. One verifier added three corrections: the attacker must also drop the packets from the venue to the strategy on the old connection, the fatal error after the fill can come one message later when `apply_fill` parks the fill (crates/venues/src/hyperliquid/orders.rs:791), and REST actions at orders.rs:511 also have no expiry. The venue behaviors (late acceptance, 60 s close, nonce window) are not provable from the code.

<a id="ven-13"></a>
### VEN-13 · Low · Hyperliquid startup does not confirm that the signing key trades the configured account

- Severity: Low. Status: Verified. Category: input-validation.
- Components: Hyperliquid startup and session (crates/venues/src/hyperliquid/live.rs); Account selection (crates/runtime/src/hyperliquid.rs); Signed payload (crates/venues/src/hyperliquid/signing.rs)
- Locations: `crates/venues/src/hyperliquid/live.rs:127`, `crates/venues/src/hyperliquid/live.rs:380`, `crates/venues/src/hyperliquid/live.rs:519`, `crates/runtime/src/hyperliquid.rs:51`, `crates/venues/src/hyperliquid/signing.rs:73`, `crates/config/src/validation.rs:1196`, `docs/venues/order-entry/hyperliquid.md:192`

Startup reads open orders, the position, and the fill and order streams from the configured `account_address`, or from the signer address when none is set. The signed actions name no account, so the venue applies them to the account that approved the key. When the two accounts are different, the Strategy places orders on one account and receives no fills or cancel confirmations for them, and no startup check finds this condition.

**Impact.** The Strategy trades the real account with a wrong start position and no fills, so the position limits and the PnL monitor do not see the real position. The order caps bound each order. Recovery after the first reconnect stops the Strategy, because it cannot settle an acknowledged order. The claim that the venue applies an API wallet action to the approving account is venue behavior that the repository states but cannot prove.

**Evidence.**

- `crates/venues/src/hyperliquid/live.rs:127`: `.unwrap_or_else(|| signer.address_hex())` The account is the configured address or the signer address. No request asks the venue for which account the signer acts.
- `crates/venues/src/hyperliquid/live.rs:380`: `json!({"method": "subscribe", "subscription": {"type": kind, "user": account}});` Fills and order updates come only from the configured account. The signed payload (signing.rs:73 to 78) has no account field.

**Recommendation.** In `start` (crates/venues/src/hyperliquid/live.rs), ask the venue for the role of the signer address, or for the API wallet list of the configured account, and refuse to start when the signer does not act for that account. As a second check, after the first acknowledged order, read `openOrders` of the account and make a missing order a fatal error.

**Verification.** One verifier examined the weakness and confirmed it at severity low with no corrections. The verifier added one later control: recovery after a lost connection reads the order status for the configured account and stops the Strategy on an order that it cannot settle. The venue behavior for API wallet actions is not proven from the repository.

<a id="ven-14"></a>
### VEN-14 · Low · Lighter counts each reply without code 200 as a refusal, although the venue can accept the batch

- Severity: Low. Status: Verified. Category: trust-in-external-data.
- Components: Lighter REST send (crates/venues/src/lighter/live/rest.rs); Lighter batch state (crates/venues/src/lighter/orders.rs, orders/updates.rs)
- Locations: `crates/venues/src/lighter/live/rest.rs:108`, `crates/venues/src/lighter/live/rest.rs:95`, `crates/venues/src/lighter/orders.rs:639`, `crates/venues/src/lighter/orders.rs:662`, `crates/venues/src/lighter/orders/updates.rs:106`, `crates/venues/src/lighter/orders.rs:617`

`Rest::send` returns `SendReply::Refused` for each reply that is not an HTTP success with code 200, which includes a gateway error and a body that is not JSON. `on_send_reply` then sets the nonce back, removes each order, and emits `Rejected`. If the sequencer accepted the batch, the orders rest on the venue with no tracking, and the exposure is larger than the strategy assumes until the first fill of such an order stops the venue.

**Impact.** The venue holds resting orders that the adapter and the strategy do not track. The first fill of such an order is fatal, the adapter sends a cancel-all, and the strategy does not count that fill.

**Evidence.**

- `crates/venues/src/lighter/live/rest.rs:108`: `(_, code, body) => SendReply::Refused {` Each reply other than HTTP success with code 200 (rest.rs:95) is a sure refusal. Only a transport error or a timeout goes to recovery as an unknown outcome.
- `crates/venues/src/lighter/orders.rs:639`: `_ => Some(batch.first_nonce),` The refusal branch assumes that nothing in the batch consumed a nonce, then calls `refuse` for each entry.

**Recommendation.** In `Rest::send`, return `SendReply::Refused` only for a JSON body with an explicit refusal code, and return `Err` for each other reply so that `Session::send_tracked` starts recovery as an unknown outcome. In `on_send_reply`, start recovery when a nonce refusal follows a reply that was not an explicit refusal. Make an accepted reply fatal when its hash count is different from the batch size (orders.rs:617-618).

**Verification.** One verifier examined the weakness and confirmed the code facts and the path at severity low, with no corrections. The verifier noted that the precondition (an error status for an accepted batch) is not confirmed from the repository.

<a id="ven-15"></a>
### VEN-15 · Low · Lighter recovery applies trade history from before the process start and stops on it

- Severity: Low. Status: Verified. Category: denial-of-service.
- Components: Lighter recovery (crates/venues/src/lighter/live/rest.rs `trades_since`, live/recovery.rs); Lighter order state (crates/venues/src/lighter/orders/settle.rs `apply_trades`, orders/updates.rs `apply_trade`)
- Locations: `crates/venues/src/lighter/live/rest.rs:239`, `crates/venues/src/lighter/live/rest.rs:225`, `crates/venues/src/lighter/orders/updates.rs:318`, `crates/venues/src/lighter/orders/updates.rs:306`, `crates/venues/src/lighter/orders/settle.rs:91`, `crates/venues/src/lighter/live/recovery.rs:144`

`trades_since` sends no time filter and appends each full page to its result, so the result includes trades older than `since_ms`. `apply_trade` treats a trade that is not in `seen_trades` and has no open client order index as a fill of an order that the strategy did not place, which is fatal. A normal connection loss thus stops the strategy when the last page that recovery reads holds a trade from an earlier run or a manual trade.

**Impact.** A connection loss that the design calls recoverable stops the strategy. The `Filled` events of the trades that the same call applied before the error are lost, because `apply_trades` returns the error and drops its events. The attacker gets no new power, because a block of the reconnect also stops the venue.

**Evidence.**

- `crates/venues/src/lighter/live/rest.rs:239`: `trades.extend(page.iter().cloned());` The full page goes into the result. `since_ms` is used only for the stop condition (rest.rs:235-238, 244), and the query (rest.rs:222-227) has no time filter.
- `crates/venues/src/lighter/orders/updates.rs:318`: `"Lighter filled an order this strategy did not place: {trade}"` A trade that is not in `seen_trades` (updates.rs:306) and has no open client order index is fatal. `seen_trades` starts empty in each process.

**Recommendation.** In `Rest::trades_since`, keep only the records with a timestamp at or after `since_ms` before the function returns, or apply the same filter in `apply_trades` before the call to `apply_trade`. Keep the fatal error only for an unknown client order index in a trade that is newer than the process start. Add a recovery test in crates/venues/src/lighter/order_entry_tests.rs in which the history holds trades of an earlier run.

**Verification.** One verifier examined the weakness and confirmed it at severity low, with no corrections. The verifier made the precondition exact: the last page that recovery reads must contain a trade that this process did not count.

<a id="ven-16"></a>
### VEN-16 · Low · The venue event queue has no limit and drain_venue loops until the queue is empty

- Severity: Low. Status: Verified. Category: denial-of-service.
- Components: drain_venue in the live loop (crates/runtime/src/bin/algo_mm_bot/live.rs); WorkerVenue event channel (crates/venues/src/worker.rs)
- Locations: `crates/runtime/src/bin/algo_mm_bot/live.rs:446`, `crates/venues/src/worker.rs:287`, `crates/runtime/src/bin/algo_mm_bot/live.rs:249`, `crates/runtime/src/bin/algo_mm_bot/live.rs:273`, `crates/runtime/src/bin/algo_mm_bot/live.rs:397`, `crates/venues/src/hellotrade/orders.rs:557`

The worker sends order events to the main thread on a channel with no limit, and `drain_venue` polls the venue again and again until one poll returns no cycle. The function does not read the shutdown flag and has no maximum number of events for each pass. While a venue adapter makes events faster than the main thread applies them, the main loop does not go back to market data, the controls, or the shutdown check, and the memory of the process increases.

**Impact.** While the flood continues, the strategy process does not update or cancel its quotes on other venues, and SIGTERM has no effect until the service manager sends SIGKILL, which leaves orders on the book. The impact is conditional on the event rate.

**Evidence.**

- `crates/runtime/src/bin/algo_mm_bot/live.rs:450`: `if cycles.is_empty() {` The only exit of the loop that starts at line 446. A repeated event still returns a cycle.
- `crates/venues/src/worker.rs:287`: `let (event_tx, events) = mpsc::channel();` The event channel has no limit.

**Recommendation.** In `drain_venue`, apply a maximum number of polls for each call and then return to the main loop. Read the shutdown flag in the loop. In `WorkerVenue`, use `mpsc::sync_channel` with a limit for the events and make an overflow a fatal error. In the HelloTrade adapter, drop a report with a `matchId` that the order already has.

**Verification.** One verifier examined the weakness and confirmed it with changes at severity low. The verifier corrected the example: a repeated fill makes events only on HelloTrade, not on Hyperliquid or Lighter, and the on-chain adapters were not examined in full. The claim that events can arrive faster than the main thread applies them is plausible but not shown.

<a id="ven-17"></a>
### VEN-17 · Info · HelloTrade and Lighter orders sign deadlines that are longer than the strategy needs

- Severity: Info. Status: Verified. Category: cryptography-signing.
- Components: HelloTrade order signing (crates/venues/src/hellotrade/orders.rs); Lighter transaction signing (crates/venues/src/lighter/orders.rs)
- Locations: `crates/venues/src/hellotrade/orders.rs:38`, `crates/venues/src/hellotrade/orders.rs:272`, `crates/venues/src/hellotrade/orders.rs:39`, `crates/venues/src/lighter/orders.rs:54`, `crates/venues/src/lighter/orders.rs:542`, `crates/venues/src/lighter/orders.rs:514`

A HelloTrade resting order signs a deadline of 30 days, although the code comment gives 7 days as the venue minimum, and IOC orders and cancels sign 2 hours against a minimum of 1 hour. A Lighter transaction signs an expiry of 10 minutes less one second, which is the default of the official SDK. A party that holds or delays a signed order can cause its execution at a stale price while the signature is valid and the nonce is not used, but no direct attack follows from the code.

**Impact.** A stale order can execute against the strategy. The limit is the order size and the price move. The result depends on venue rules for cancelled and refused orders.

**Evidence.**

- `crates/venues/src/hellotrade/orders.rs:38`: `const RESTING_DEADLINE_SECS: u64 = 30 * 86_400;` The comment at lines 35 to 37 gives venue minimums of 7 days for resting orders and 1 hour for immediate orders, cancels, and leverage updates. Line 272 signs `now / 1_000_000_000 + deadline_secs`.
- `crates/venues/src/lighter/orders.rs:54`: `const TX_LIFETIME_MS: i64 = 10 * 60 * 1_000 - 1_000;` Lines 514 and 542 sign `now_ms + TX_LIFETIME_MS` as the transaction expiry.

**Recommendation.** In crates/venues/src/hellotrade/orders.rs, set `RESTING_DEADLINE_SECS` to the venue minimum of 7 days, and set `IMMEDIATE_DEADLINE_SECS` and `CANCEL_DEADLINE_SECS` to the venue minimum of 1 hour. In crates/venues/src/lighter/orders.rs, decrease `TX_LIFETIME_MS` to the shortest value that the sequencer accepts for order transactions.

**Verification.** One verifier examined these deadlines and confirmed each constant and each signing line at severity info. The verifier found no direct attack and noted that the HelloTrade 30-day value is the life of the resting order, so the transit window that matters here is the Lighter 10 minutes.

<a id="ven-18"></a>
### VEN-18 · Info · The HelloTrade order entry page says that a lost connection is fatal with no reconnect, but the adapter reconnects and continues to trade

- Severity: Info. Status: Verified. Category: other.
- Components: docs/venues/order-entry/hellotrade.md; HelloTrade order entry adapter (crates/venues/src/hellotrade)
- Locations: `docs/venues/order-entry/hellotrade.md:23`, `docs/venues/order-entry/hellotrade.md:135`, `docs/venues/order-entry/hellotrade.md:137`, `crates/venues/src/hellotrade/live.rs:194`, `crates/venues/src/hellotrade/live.rs:15`, `crates/venues/src/hellotrade/orders.rs:56`, `crates/venues/src/hellotrade/orders.rs:445`

The HelloTrade page says that a lost or silent connection is fatal and that there is no reconnect. The adapter does the opposite: it reconnects, cancels every order, settles the orders from the order history and the account of the venue, and then trades again. The page also says that code 4035 gives a `rate_limited` rejection, but the code maps only code 4029 to `RejectReason::RateLimited` and maps each other code to `RejectReason::VenueError`.

**Impact.** The documented control is stricter than the control that exists. An operator plans for a stop after a lost connection, but the adapter returns to trading after a settlement from venue REST data. The effect of the code 4035 difference on the strategy is not confirmed.

**Evidence.**

- `docs/venues/order-entry/hellotrade.md:135`: `- **No reconnect**: execution reports missed while disconnected would leave` The page states that there is no reconnect. Lines 21-23 and 130-132 also list a lost connection as fatal.
- `crates/venues/src/hellotrade/live.rs:194`: `end = match self.recover(reason).await {` `Session::run` calls `recover` after each disconnect, and the next line calls `self.trade()` again when recovery succeeds.

**Recommendation.** Update docs/venues/order-entry/hellotrade.md (the summary bullet at lines 21-24 and the Failures and Recovery section) to describe the reconnect, the cancel of every order, and the settlement as the code does them. For code 4035, add the code to the `RATE_LIMITED` comparison in crates/venues/src/hellotrade/orders.rs (line 445) so that it gives `RejectReason::RateLimited`, or remove 4035 from the page.

**Verification.** One verifier examined the weakness and confirmed the two differences between the page and the code at severity info. The verifier did not confirm that code 4035 stops the strategy sooner than code 4029, so this entry does not make that claim.

<a id="ven-19"></a>
### VEN-19 · Info · The Hyperliquid adapter makes few cross-checks on venue data: asset index, fill price, fill size, and batch status

- Severity: Info. Status: Verified. Category: trust-in-external-data.
- Components: Hyperliquid order entry: startup metadata (Rest::listing); Hyperliquid order entry: fill handling (apply_fill); Hyperliquid order entry: reply handling (on_post)
- Locations: `crates/venues/src/hyperliquid/live.rs:495`, `crates/venues/src/hyperliquid/orders.rs:841`, `crates/venues/src/hyperliquid/orders.rs:910`, `crates/venues/src/hyperliquid/units.rs:66`, `crates/venues/src/hyperliquid/orders/replies.rs:47`, `crates/venues/src/hyperliquid/orders.rs:781`

The adapter takes the asset index from the position of the coin in the venue metadata reply, and the config does not pin the index or the size decimals. The fill handler accepts each finite fill price (also zero or negative) without a comparison with the limit price of the order, and it accepts a fill size of zero. The reply handler copies one batch status to all requests of the batch and does not check that the status is an error. Only the venue endpoint can use these gaps, and that endpoint is the source of truth for the account and its fills, so this is a hardening observation.

**Impact.** False metadata can send orders to a different market. False fill prices go into the position accounting and the PnL. A single success status for a batch gives the same venue order ID to each order of the batch. There is no direct attack, because the necessary position already gives control of the account data.

**Evidence.**

- `crates/venues/src/hyperliquid/orders.rs:910`: `.filter(|value| value.is_finite())` The function `decimal` accepts each finite value for `px`. No code compares the price with the limit price of the order.
- `crates/venues/src/hyperliquid/orders/replies.rs:47`: `if statuses.len() == 1 && requests > 1 {` The next line copies the one status to all requests. No check makes sure that the status is an error.

**Recommendation.** In `apply_fill` (crates/venues/src/hyperliquid/orders.rs), refuse a buy fill above the limit price of the order and a sell fill below it, and refuse a fill with a size of zero. In `on_post` (crates/venues/src/hyperliquid/orders/replies.rs), copy one status to all requests only when the status is an error. In `Rest::listing` (crates/venues/src/hyperliquid/live.rs), compare the asset index and the size decimals with the recorded market definition of the instrument, or pin them in the venue config.

**Verification.** One verifier examined the weakness and confirmed each cited location and each of the three gaps at severity info. The verifier corrected the punctuation of one quote only and made no correction to the claims.
