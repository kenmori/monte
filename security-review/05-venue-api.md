# Off-chain venue order entry

This file has the findings with the prefix `VEN` of the security review of commit `471d225f`. [README.md](README.md) has the summary, the method, and the meaning of each field.

| ID | Severity | Status | Finding |
| --- | --- | --- | --- |
| [VEN-01](#ven-01) | Medium | Verified | HelloTrade fills settled from the order history get a fee 10,000 times too large |
| [VEN-02](#ven-02) | Medium | Verified | Lighter connection renewal drops messages, and a fill in the renewal window is not counted |
| [VEN-03](#ven-03) | Medium | Verified | Resting orders outlive a stopped or disconnected Strategy process for up to 28 or 30 days |
| [VEN-04](#ven-04) | Medium | Verified | A Lighter fill against the liquidation order of another account stops the venue |
| [VEN-05](#ven-05) | Low | Verified | After a lost Hyperliquid connection, resting orders stay on the book for more than 1 minute before a cancel attempt, and without limit when REST also fails |
| [VEN-06](#ven-06) | Low | Verified | Hyperliquid fills that the adapter counted are not reported when a later entry of the same message is fatal |
| [VEN-07](#ven-07) | Low | Verified | Hyperliquid order entry has no deadline for post replies and no check for a lost fill or order update |
| [VEN-08](#ven-08) | Low | Verified | MultiLiveVenue does not pass cancel_all on, so a live graceful shutdown never sends the cancel-all request of the venue |
| [VEN-09](#ven-09) | Low | Verified | The Lighter position readers take a missing or unusual sign value as a long position |
| [VEN-10](#ven-10) | Low | Verified | `WorkerVenue::check_health` reports a venue worker thread that panicked as healthy |
| [VEN-11](#ven-11) | Low | Verified | HelloTrade adapter ignores an Executed report for an order that it no longer tracks |
| [VEN-12](#ven-12) | Low | Verified | Hyperliquid signed actions have no expiry, and signed orders on other venues stay valid longer than necessary |
| [VEN-13](#ven-13) | Low | Verified | Hyperliquid startup does not confirm that the signing key trades the configured account |
| [VEN-14](#ven-14) | Low | Verified | Lighter counts each reply without code 200 as a refusal, although the venue can accept the batch |
| [VEN-15](#ven-15) | Low | Verified | Lighter recovery applies trade history from before the process start and stops on it |
| [VEN-16](#ven-16) | Low | Verified | The venue event queue has no limit and drain_venue loops until the queue is empty |
| [VEN-17](#ven-17) | Info | Verified | The HelloTrade order entry page says that a lost connection is fatal with no reconnect, but the adapter reconnects and continues to trade |
| [VEN-18](#ven-18) | Info | Verified | The Hyperliquid adapter makes few cross-checks on venue data: asset index, fill price, fill size, and batch status |

<a id="ven-01"></a>
### VEN-01 · Medium · HelloTrade fills settled from the order history get a fee 10,000 times too large

- Severity: Medium. Status: Verified. Category: memory-numeric-safety.
- Components: HelloTrade recovery settlement (crates/venues/src/hellotrade/orders/settle.rs)
- Locations: `crates/venues/src/hellotrade/orders/settle.rs:107`, `crates/venues/src/hellotrade/orders/settle.rs:92`, `crates/venues/src/hellotrade/orders/settle.rs:94`, `crates/venues/src/hellotrade/orders.rs:675`, `crates/execution/src/fees.rs:25`, `crates/strategy/src/state.rs:269`

**Attacker.** An attacker on the network path who resets the trading websocket connection. A normal connection loss has the same effect.

**Preconditions.** The connection ends while an order is open, and the order fills before the reports return. The fee rate for that order is not zero. The default taker fee is 2 bps, so each order that is not post-only qualifies. A post-only order qualifies only when maker_fee_bps is not zero.

**Attack path.**

1. The trading connection ends. Session::recover starts (crates/venues/src/hellotrade/live/recovery.rs:164).
2. Session::settle reads the order record and calls HelloTradeOrders::settle (recovery.rs:241-257).
3. settle builds the missed fill with fee_quote = price \* quantity \* rate (crates/venues/src/hellotrade/orders/settle.rs:107). The rate is self.fees.maker or self.fees.taker, which are in bps (settle.rs:91-95).
4. The normal path divides by 10,000: fees.fee_quote(liquidity, price \* quantity) (crates/venues/src/hellotrade/orders.rs:675; crates/execution/src/fees.rs:25).
5. The strategy subtracts fee_quote from its quote PnL (crates/strategy/src/state.rs:269-272).

**Impact.** With the default taker fee, the fee of the settled fill is 2 times its notional value. The correct fee is 0.0002 times its notional value. The quote PnL shows a false loss, and the drawdown limits can reduce or stop the strategy. With a negative maker_fee_bps (a rebate), the PnL shows a false gain. That gain can hide a real loss from the drawdown limits. Post-trade records keep the wrong fee.

**Evidence.**

- `crates/venues/src/hellotrade/orders/settle.rs:91-95`: `` `let (liquidity, rate) = if order.post_only {` `(FillLiquidity::Passive, self.fees.maker)` `} else {` `(FillLiquidity::Unknown, self.fees.taker)` crates/venues/src/hellotrade/orders/settle.rs:107: `fee_quote: price * quantity * rate,` crates/venues/src/hellotrade/orders.rs:675 (normal path): `fee_quote: fees.fee_quote(liquidity, price * quantity),` crates/execution/src/fees.rs:25: `notional * bps / 10_000.0` crates/strategy/src/state.rs:269: `self.quote_pnl -= fill.price * fill.quantity + fill.fee_quote;` crates/venues/src/hellotrade/tests.rs:620 (the settlement test uses a post-only order and a zero maker fee, so it does not show the error): `&& *fee_quote == 0.0` ``

**Existing mitigations.** The default maker fee is 0 bps (crates/venues/src/fees.rs:63). A post-only Quoter with default fees thus gets the correct value of zero. Config validation limits the fee magnitude.

**Recommendation.** Compute the fee in settle with self.fees.fee_quote(liquidity, price \* quantity). Add a settlement test with a non-zero maker fee and a settlement test with an order that is not post-only.

**Verification.** 2 of 2 verifier checks confirm the weakness. Correction from a verifier: 1. Precondition: a default Quoter on HelloTrade rests orders that are not post-only (crates/config/src/validation.rs:451; crates/core/src/venue_capabilities.rs:180-185). The error thus applies to resting quotes with the default config, not only to IOC orders. A post-only Quoter with the default 0 bps maker fee gets the correct value. 2. Attacker: an attacker on the network path can already stop the venue, because a blocked reconnect is fatal. The bug adds no new capability for that attacker. The main case is a normal connection loss. The category is accounting integrity, not memory or numeric safety. 3. Rebate case: a negative maker_fee_bps gives a false gain that raises the high-water mark (crates/strategy/src/state.rs:185-188). It removes a drawdown that exists at that time. Later losses still count from the new high-water mark. 4. Add the location crates/strategy/src/state.rs:190 for the drawdown check that reads the wrong PnL.

<a id="ven-02"></a>
### VEN-02 · Medium · Lighter connection renewal drops messages, and a fill in the renewal window is not counted

- Severity: Medium. Status: Verified. Category: other.
- Components: Lighter order entry session (crates/venues/src/lighter/live.rs)
- Locations: `crates/venues/src/lighter/live.rs:342`, `crates/venues/src/lighter/live.rs:485`, `crates/venues/src/lighter/live.rs:487`, `crates/venues/src/lighter/live.rs:550`, `crates/venues/src/lighter/orders/updates.rs:35`, `crates/venues/src/lighter/orders/updates.rs:234`, `crates/venues/src/lighter/live/recovery.rs:166`

**Attacker.** No special position is necessary. A market participant who trades against a resting order of the strategy during the renewal window causes the effect. The effect also occurs by chance.

**Preconditions.** The websocket connection is 6 hours old (CONNECTION_LIFETIME). An order of the strategy fills or ends while renew_connection opens the second connection. The window is the time of one TLS connect and one subscription handshake. The limit of the window is 15 seconds.

**Attack path.**

1. Session::trade calls renew_connection in the heartbeat branch when the connection is 6 hours old (crates/venues/src/lighter/live.rs:342-343).
2. renew_connection awaits open_session (live.rs:485). The task does not read the old socket during this time.
3. open_session reads frames from the new socket until the venue acknowledges account_orders and account_all_trades. It discards each frame, including update frames (live.rs:550-565).
4. renew_connection puts the new socket in place and drops the old socket with its unread frames (live.rs:487-488).
5. A fill in this window is in a dropped frame, in a discarded handshake frame, or only in the subscription snapshot. on_message applies only update trade messages (crates/venues/src/lighter/orders/updates.rs:35). Thus the snapshot does not help.
6. The adapter does not change its position and does not emit Filled. If the order update arrives later, try_finish waits for trades that do not come (updates.rs:234-236). No error occurs.

**Impact.** The position of the strategy and the position on the venue become different. No event shows the difference. The strategy applies its position limits and its skew to a wrong position. The order stays open in the adapter state. Only recovery compares the position with the account (crates/venues/src/lighter/live/recovery.rs:166-180). Thus the difference stays until the next recovery or restart. Transaction outcomes and order updates in the window are lost in the same way.

**Evidence.**

- `crates/venues/src/lighter/live.rs:27`: `` (the stated design): `//! messages on both meanwhile are applied once (trades by ID, updates` crates/venues/src/lighter/live.rs:485: `match open_session(&self.websocket_url, &self.rest, market, &token).await {` crates/venues/src/lighter/live.rs:487-488: `let old = std::mem::replace(&mut self.socket, socket);` then `drop(old);` crates/venues/src/lighter/live.rs:553 and 562 (the handshake reads a frame and uses only its type): `let message = next_json(&mut socket, VENUE).await?;` ... `pending.retain(|pending| *pending != channel);` crates/venues/src/lighter/orders/updates.rs:35: `if kind.starts_with("update/") {` crates/venues/src/lighter/orders/updates.rs:234-236: `if order.filled < ending.venue_filled {` `return Ok(());` ``

**Existing mitigations.** A failed renewal starts recovery, which settles through REST and checks the position. A later recovery reads the trade history back to the oldest open order and can count the fill late. No control detects the loss during normal operation. The venue page lists the renewal as not checked live (docs/venues/order-entry/lighter.md:276-277).

**Recommendation.** Keep the old connection open and read it together with the new connection for a short overlap. Apply the frames from the two connections. The trade IDs in seen_trades and the idempotent order updates remove the duplicates. Do not discard update frames in the handshake. Add a time limit for an order that waits for its trades, and start recovery when the limit passes.

**Verification.** 2 of 2 verifier checks confirm the weakness. Correction from a verifier: 1. The time limit of the window is not 15 seconds. connect has its own limit of 15 seconds (crates/venues/src/live_session.rs:25 and 205), and the subscription handshake has a second limit of 15 seconds (crates/venues/src/lighter/live.rs:65 and 551). The maximum is thus approximately 30 seconds. The usual window is one TLS connect and one subscription exchange. 2. A market participant cannot see the renewal time accurately. The renewal starts at the first 20-second heartbeat after 6 hours from the last open or recovery (live.rs:70, 77, 342). An attacker must trade against the quotes during the full interval, and the attacker gets no direct profit. The event occurs mostly by chance. 3. Add these effects: a fully filled order stays open in the adapter, a later cancel gets no answer (crates/venues/src/lighter/orders/updates.rs:87), and the strategy can stop its quotes on that side. A lost account_tx outcome leaves a placement without an answer. 4. Add the locations crates/venues/src/lighter/live.rs:27 and docs/venues/order-entry/lighter.md:150, because the documentation states an overlap that the code does not do. Correction from a verifier: 1. The limit of the window is 30 seconds, not 15 seconds. `connect` has CONNECT_TIMEOUT of 15 seconds (crates/venues/src/live_session.rs:25, 205) and the subscription handshake has HANDSHAKE_TIMEOUT of 15 seconds (crates/venues/src/lighter/live.rs:65, 551). 2. A market participant cannot see or select the renewal time (6 hours after the last open or recovery, live.rs:489 and recovery.rs:75). The effect thus occurs by chance for that attacker. An attacker on the network path can delay the new connection and make the window longer, up to the 30 second limit. 3. Add to the impact: after a full fill in the window, a later cancel of that order gets no answer (updates.rs:87), so the order stays open in the adapter and the cancel stays in state Sent. 4. Location crates/venues/src/lighter/live.rs:550 is the start of the handshake loop; the discarded read is at live.rs:553.

<a id="ven-03"></a>
### VEN-03 · Medium · Resting orders outlive a stopped or disconnected Strategy process for up to 28 or 30 days

- Severity: Medium. Status: Verified. Category: risk-control-bypass.
- Components: Lighter and HelloTrade fatal and shutdown paths
- Locations: `crates/venues/src/lighter/orders.rs:56`, `crates/venues/src/lighter/orders.rs:588`, `crates/venues/src/lighter/live.rs:503`, `crates/venues/src/lighter/live.rs:516`, `crates/venues/src/lighter/tx.rs:110`, `crates/venues/src/hellotrade/orders.rs:38`, `crates/venues/src/hellotrade/live.rs:205`, `crates/venues/src/hellotrade/live.rs:218`

**Attacker.** An attacker who stops the network traffic between the prod host and the venue, on the network path or with a flood against the host. The attacker then trades as a market participant. A process kill, a power loss, or a venue rate limit gives the same condition without an attacker.

**Preconditions.** The strategy has resting orders. The closing cancel-all does not reach the venue, or the venue refuses it. No operator cancels the orders by hand.

**Attack path.**

1. The attacker stops the traffic for more than 60 seconds.
2. Recovery cannot reconnect in RecoveryLimits::reconnect (60 s), and the session ends with a fatal (crates/venues/src/live_session.rs:121).
3. The fatal path makes one cancel-all attempt. On Lighter, cancel_everything reads the nonce and sends one transaction (crates/venues/src/lighter/live.rs:501-512). On HelloTrade, the code tries the socket and then one new session (crates/venues/src/hellotrade/live.rs:212-224).
4. The attempt fails. The code prints 'check the account by hand' and does not try again (lighter/live.rs:515-517; hellotrade/live.rs:219-222). On a HelloTrade shutdown, the code discards the result without a message (hellotrade/live.rs:205).
5. Strategy units use Restart=no (docs/operations/users-and-permissions.md:89), so no new process runs the startup cancel.
6. The orders stay on the venue until they expire: 28 days on Lighter, 30 days on HelloTrade.
7. The attacker trades against the stale orders when the market price moves through them.

**Impact.** The strategy has open risk that no process manages. A market participant can fill the stale orders at prices that are no longer correct. The size of the resting orders limits the loss, but the exposure can continue for weeks. A venue rate limit can cause the same failure, because the code does not retry a refused cancel-all.

**Evidence.**

- `crates/venues/src/lighter/orders.rs:55-56`: `` `/// How long a resting order lives: the official SDK's default, 28 days.` `const ORDER_LIFETIME_MS: i64 = 28 * 24 * 60 * 60 * 1_000;` crates/venues/src/lighter/live.rs:515-517: `eprintln!(` `"Lighter could not cancel resting orders ({error}); check the account by hand"` crates/venues/src/lighter/tx.rs:109-110 (the cancel-all is always immediate): `// TimeInForce: immediate; Time: none.` `Self::CancelAllOrders { .. } => vec![0, 0],` crates/venues/src/hellotrade/orders.rs:35-38: `The venue's minimums are 7 days for resting orders` ... `const RESTING_DEADLINE_SECS: u64 = 30 * 86_400;` crates/venues/src/hellotrade/live.rs:205: `let _ = self.cancel_all_on_socket().await;` crates/venues/src/hellotrade/live.rs:218-222: `if let Err(error) = self.cancel_all_on_new_session().await {` ... `check the account by hand"` crates/venues/src/live_session.rs:121: `reconnect: Duration::from_secs(60),` ``

**Existing mitigations.** Recovery sends a cancel-all on each successful reconnect. The next startup cancels the resting orders and refuses to start when orders remain (crates/venues/src/resting_at_startup.rs:67-100). The fatal error goes to the strategy and to stderr.

**Recommendation.** Retry the closing cancel-all with backoff for a limited time, and report a failed cancel in telemetry. Set the order lifetime to the shortest value that the venue and the strategy permit. Use a venue dead man's switch where one is available. The Lighter CancelAllOrders transaction has TimeInForce and Time fields, which the adapter always sets to 0. Describe the exposure and the manual cancel procedure in the two venue pages.

**Verification.** 2 of 2 verifier checks confirm the weakness. Correction from a verifier: 1. Impact duration: 28 or 30 days is the upper limit. The real exposure lasts until an operator sees the stopped strategy and cancels by hand or starts a new run. The repository documents no alert for this state, so the time is not bounded by a control, but weeks needs an operator who does not look. 2. Rate limit statement: a venue rate limit does not cause the fatal. It is a second fault. On Lighter, a refused closing cancel-all (`SendReply::Refused`, crates/venues/src/lighter/live.rs:508) gets no retry. On HelloTrade, an error reply makes the socket attempt fail, and then the code makes one attempt on a new session. 3. HelloTrade shutdown (crates/venues/src/hellotrade/live.rs:205): this call is a second attempt. The graceful shutdown already sends one `cancelAll`. The silent discard applies only when orders are still open after the shutdown grace. 4. Recommendation limit: the comment at crates/venues/src/hellotrade/orders.rs:35-37 says the venue minimum deadline for resting orders is 7 days. A shorter lifetime thus reduces the HelloTrade exposure from 30 days to 7 days at best. A retry of the closing cancel and a dead man's switch give more value. The repository does not show the Lighter minimum order expiry, and it does not show that Lighter accepts a scheduled CancelAllOrders. The tx.rs comment only shows that the two fields exist. 5. Scope: the one-attempt closing cancel is a general pattern in the venue adapters, and docs/venues/order-entry/README.md:41 shows that a direct KURU2 strategy leaves orders resting until the next start. The finding is correct for Lighter and HelloTrade, but the fix applies to the shared design. 6. Documentation drift: docs/venues/order-entry/hellotrade.md:135 says `No reconnect`, but crates/venues/src/hellotrade/live.rs:194-198 and crates/venues/src/hellotrade/live/recovery.rs:183 do a reconnect with the 60 s limit. The attack path in the finding agrees with the code, not with this page. 7. Location: the HelloTrade message text `check the account by hand` is at crates/venues/src/hellotrade/live.rs:221. Line 218 is the `if let Err(error) = self.cancel_all_on_new_session().await` line. The other locations are correct. Correction from a verifier: 1. Attack path step 3: the closing cancel-all is not the only attempt. In the 60-second reconnect window, each retry opens a session and sends a cancel-all (crates/venues/src/lighter/live/recovery.rs:99-113; crates/venues/src/hellotrade/live/recovery.rs:228-233). The closing attempt is one more attempt after that window. The weakness is that no attempt occurs after the fatal. 2. Attack path step 1: the traffic stop must be longer than 60 seconds. The adapter first must detect the loss: a failed send or ping, or the silence limit of 60 seconds on Lighter (crates/venues/src/lighter/live.rs:73) and 30 seconds on HelloTrade (crates/venues/src/hellotrade/live.rs:57). The 60-second reconnect window starts after detection. 3. Impact: 28 days and 30 days are the upper limits. The exposure ends when an operator cancels the orders or starts the strategy again. State the time as 'until an operator acts, with a maximum of 28 or 30 days'. 4. Add one case for HelloTrade: a shutdown that occurs during recovery returns `SessionEnd::Shutdown` (crates/venues/src/hellotrade/live/recovery.rs:193). The shutdown branch then makes one attempt on the current socket, discards the result, and does not try a new session (crates/venues/src/hellotrade/live.rs:204-206). An operator who stops the strategy during an outage gets no message that orders remain. 5. The rate-limit statement needs a qualification: a rate limit does not cause the fatal. It causes the closing cancel-all to fail when a fatal occurs for a different reason. 6. Add to the recommendation: docs/venues/order-entry/hellotrade.md:136 says `No reconnect`, but the code recovers a lost connection (crates/venues/src/hellotrade/live.rs:196-200). Correct this page when you add the exposure and the manual cancel procedure.

<a id="ven-04"></a>
### VEN-04 · Medium · A Lighter fill against the liquidation order of another account stops the venue

- Severity: Medium. Status: Verified. Category: denial-of-service.
- Components: Lighter fill attribution (crates/venues/src/lighter/orders/updates.rs)
- Locations: `crates/venues/src/lighter/orders/updates.rs:299`, `crates/venues/src/lighter/orders/updates.rs:42`, `crates/venues/src/lighter/live.rs:411`, `crates/venues/src/lighter/live.rs:292`, `crates/venues/src/lighter/orders.rs:29`

**Attacker.** A market participant. The attacker controls a second Lighter account, or waits for the liquidation of any account.

**Preconditions.** The strategy has a resting order on the market. Lighter reports the fill of that order against a liquidation order with type liquidation on account_all_trades. The repository does not confirm this payload live. The market data code shows that Lighter liquidation trades take liquidity from the book.

**Attack path.**

1. The Quoter rests an order at or near the best price.
2. The attacker opens a small position with high leverage on a second account and lets it reach liquidation.
3. Lighter matches the liquidation order with the resting order. The trade record names the strategy account as bid or ask and has type liquidation.
4. on_message passes the record to apply_trade (crates/venues/src/lighter/orders/updates.rs:37-43).
5. apply_trade returns a fatal error for each type that is not trade. It does this before it reads the client order index (updates.rs:299-302).
6. on_frame makes the error a SessionEnd::Fatal (crates/venues/src/lighter/live.rs:411-417). Session::run reports the fatal, sends one cancel-all, and refuses each later request (live.rs:292-301).

**Impact.** The strategy stops until an operator starts it again, because strategy units use Restart=no (docs/operations/users-and-permissions.md:89). The adapter does not count the fill and emits no Filled event for it. Filled events of earlier trades in the same message are also lost, because on_message returns the error. A competitor can repeat the action at the cost of one small liquidation. Liquidation cascades stop the strategy in the periods of highest volatility.

**Evidence.**

- `crates/venues/src/lighter/orders/updates.rs:299-301`: `` `let kind = trade["type"].as_str().unwrap_or("trade");` `if kind != "trade" {` `return Err(fatal(format!("Lighter {kind} of the account: {trade}")));` crates/venues/src/lighter/orders.rs:29-31 (the code reads each other type as an event of this account): `A trade for an index this run did not issue is fatal, and so is one liquidating or deleveraging the account.` docs/venues/market-data/lighter.md:12-14: `Trades lead the book ... Liquidations arrive in the same trade message` crates/market_data/src/lighter.rs:379: `for trade in message.trades.into_iter().chain(message.liquidation_trades) {` crates/market_data/src/replay/level_archive_tests.rs:128-137: a Lighter trade with tradeType liquidation is a book trade (`assert!(book_trade)`). crates/venues/src/lighter/order_entry_tests.rs:868-873: a liquidation record for an open order of this run is fatal. docs/venues/order-entry/lighter.md:272-273: the account_all_trades payloads are not checked live. ``

**Existing mitigations.** The stop is fail-safe: the venue sends a cancel-all for the market. A restart reads the position from the account.

**Recommendation.** Treat a record with a type that is not trade as a liquidation of this account only when the account is the taker of the record, or when the record names no open client order index of this run. Count a maker fill of a tracked order as a normal fill. Confirm the account_all_trades payload for a liquidation trade on the venue before the release.

**Verification.** 2 of 2 verifier checks confirm the weakness. Correction from a verifier: No change to the severity. Two notes on the attack path. 1. The attacker cannot select the maker. The liquidation order fills the best-priced resting orders, so the attack works only when the Quoter rests at or near the best price. Normal liquidations of other accounts cause the same stop with no attacker. 2. The statement that the adapter does not count the fill has a limited effect: the strategy stops, and the next start reads the position from the account. The lost Filled events affect only the post-trade records of that run. Correction from a verifier: 1. State the dependency as a precondition that is not proven in the repository: the finding is real only if Lighter sends the maker a trade record with a type that is not trade. The code and its test make this record fatal, so the weakness is in the code if the venue sends it. Confidence is medium for this reason. 2. The same fatal occurs in recovery, because Session::settle applies the trade history through the same apply_trade (crates/venues/src/lighter/live/recovery.rs:144-147). 3. The attacker must make the liquidation order match the resting order of the strategy. This is practical only when that order is at the best price. A liquidation of any account by normal market movement has the same effect. 4. The quote for crates/venues/src/lighter/orders.rs covers lines 29-31. 5. The adapter position does not include the liquidation fill, but the adapter keeps the position changes of earlier trades in the same message while their Filled events are lost (updates.rs:346 runs before the error returns). The bot stops, and a restart reads the position from the account.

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
### VEN-12 · Low · Hyperliquid signed actions have no expiry, and signed orders on other venues stay valid longer than necessary

- Severity: Low. Status: Verified. Category: cryptography-signing.
- Components: Hyperliquid signing (signing.rs) and recovery after a reconnect (live/recovery.rs, orders/settle.rs, orders.rs)
- Locations: `crates/venues/src/hyperliquid/signing.rs:78`, `crates/venues/src/hyperliquid/signing.rs:120`, `crates/venues/src/hyperliquid/live/recovery.rs:147`, `crates/venues/src/hyperliquid/orders/settle.rs:127`, `crates/venues/src/hyperliquid/orders.rs:654`, `crates/venues/src/hyperliquid/orders.rs:795`, `crates/venues/src/hellotrade/orders.rs:38`, `crates/venues/src/hellotrade/orders.rs:272`

**Impact.** One or more orders rest at old prices without management. A participant can fill them when the price moves against the account. An IOC order that lands late trades immediately at its limit. The loss is limited by the size of the held orders. The strategy stops after the fill.

**Evidence.**

- `crates/venues/src/hyperliquid/signing.rs:78`: `` `("expiresAfter", Wire::Nil),` crates/venues/src/hyperliquid/signing.rs:120: `let signature = self.sign_with_nonce(&action, nonce, None)?;` crates/venues/src/hyperliquid/signing.rs:14-15: `exchange keeps each signer's 100 highest and refuses one it has seen or one at or below the smallest of them`. crates/venues/src/hyperliquid/live/recovery.rs:18-20: `One sent but never acknowledged may or may not have arrived; if orderStatus never knows its cloid, it is rejected`. crates/venues/src/hyperliquid/live/recovery.rs:147: `match self.orders.lose(cloid, now_timestamp_ns()) {` crates/venues/src/hyperliquid/orders/settle.rs:127: `reason: RejectReason::NotSent("Hyperliquid never received the order".to_owned()),` crates/venues/src/hyperliquid/orders.rs:654-657: `if !self.orders.contains_key(&cloid) { // Another run's order, or one of ours that has ended. return Ok(()); }` crates/venues/src/hyperliquid/orders.rs:795-797: `return Err(fatal(format!("Hyperliquid filled an order this strategy did not place: {fill}")));` ``

**Recommendation.** Set `expiresAfter` on order and modify actions to a few seconds after the signing time. `action_hash` already supports the field (signing.rs:158). Keep the cloids that `lose` writes off. When an order update or an `orderStatus` reply shows one of them as open, cancel it and stop. Read `orderStatus` for these cloids again some time after recovery.

**Verification.** 2 of 2 verifier checks confirm the weakness. 2 reviewers reported it independently. Correction from a verifier: 1. Step 7 is not always immediate. If a different placement has no venue order ID at that time, `apply_fill` parks the fill (crates/venues/src/hyperliquid/orders.rs:791-793). `check_parked_fills` then returns the fatal error on a later message (orders.rs:545, orders.rs:856-861). The result is the same. 2. The 60 s close, the nonce window of 100, and the acceptance of a late action are venue behaviors. The repository states them only in comments (live.rs:57, signing.rs:12-14). The code cannot prove them. 3. The attack path must add one step: the attacker must also drop the packets from the venue to the strategy on the old connection. If not, the host of the strategy answers them with a reset and the venue closes the old connection before the release. 4. Add crates/venues/src/hyperliquid/orders.rs:511 to the locations. REST actions also have no expiry.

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
### VEN-17 · Info · The HelloTrade order entry page says that a lost connection is fatal with no reconnect, but the adapter reconnects and continues to trade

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

<a id="ven-18"></a>
### VEN-18 · Info · The Hyperliquid adapter makes few cross-checks on venue data: asset index, fill price, fill size, and batch status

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
