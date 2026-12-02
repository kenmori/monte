# On-chain order entry

This file has the findings with the prefix `CHN` of the security review of commit `471d225f`. [README.md](README.md) has the summary, the method, and the meaning of each field.

| ID | Severity | Status | Finding |
| --- | --- | --- | --- |
| [CHN-01](#chn-01) | High | Verified; Risk accepted | Crystal and Perpl order entry accept fills, market units, resting orders, and the starting position from one RPC endpoint with no second source |
| [CHN-02](#chn-02) | High | Verified; Risk accepted | KURU2 order entry builds fills, order state, and startup cancels from receipts and reads of one RPC endpoint, and no later step reconciles them |
| [CHN-03](#chn-03) | High | Verified; Risk accepted | KURU2 order entry takes the price and size scales from one RPC endpoint with no pinned value and no second source |
| [CHN-04](#chn-04) | High | Verified; Fixed | The KURU2 adapter reads the receipt of any transaction hash that Kuru Relay returns as the result of its intent |
| [CHN-05](#chn-05) | Medium | Verified | A Kuru Relay error code equal to the internal SIGNING_CLOSED marker makes the send worker drop a sent call with no event |
| [CHN-06](#chn-06) | Medium | Verified | A stored transport fault blocks the sweep of resting orders that follows a fatal error on Crystal and on Perpl direct order entry |
| [CHN-07](#chn-07) | Medium | Verified | On-chain order entry signs the gas price that the RPC node reports as the maximum fee and the priority fee, and no default fee cap exists |
| [CHN-08](#chn-08) | Medium | Verified | One exchange transaction with an oversized request field stops each forwarded-mode Perpl venue |
| [CHN-09](#chn-09) | Medium | Verified | The limit on consecutive poll failures cannot trip when polling reads run on the reader thread |
| [CHN-10](#chn-10) | Medium | Verified | The strategy process drops a KURU2 maker fill that is lost, late, or matches no order, and does not reconcile the position with the account |
| [CHN-11](#chn-11) | Medium | Verified | Crystal fill accounting compares f64 quantities with no tolerance, so a fill that is valid in raw units can stop the venue |
| [CHN-12](#chn-12) | Medium | Verified | RPC, Kuru Relay, and venue REST clients read response bodies with no size limit, and gzip bodies expand automatically |
| [CHN-13](#chn-13) | Medium | Verified | The KURU2 Relay adapter reads a failed copy of an intent (NonceTooLow) as a final reject, because it does not bind the Relay transaction hash to the signed intent |
| [CHN-14](#chn-14) | Medium | Verified | The on-chain order entry transport accepts an empty eth_getLogs answer for a block behind the head, so a venue can lose order events with no error |
| [CHN-15](#chn-15) | Low | Verified | KURU2 order entry does not validate the market parameters that it reads; a zero or very large value causes a panic or a hang |
| [CHN-16](#chn-16) | Low | Verified | KURU2 trading startup trusts the AccountCore address that the configured market contract returns and does not compare it with the pinned address |
| [CHN-17](#chn-17) | Low | Verified | KURU_RELAY_URL accepts a cleartext http URL and any host, also on the production chain |
| [CHN-18](#chn-18) | Low | Verified | RPC response bodies and error messages go into error text, the journal, and the strategy log with no limit and no filter |
| [CHN-19](#chn-19) | Low | Verified | The JSON-RPC client and other configurable endpoints accept plain-text schemes, and the client follows redirects and uses a constant request id |
| [CHN-20](#chn-20) | Low | Verified | The Perpl REST client follows redirects and sends its API key and signature headers to the redirect target |
| [CHN-21](#chn-21) | Low | Verified | The check of a forwarded request log does not include leverage or the last execution block, and covers post-only and IOC only by their effects |
| [CHN-22](#chn-22) | Low | Verified | The forwarded sweep after a fatal error numbers its cancels below the last forwarded request ID of the account |
| [CHN-23](#chn-23) | Low | Verified | A send that does not reach a node leaves a nonce gap that no code fills |
| [CHN-24](#chn-24) | Low | Verified | Account reads at startup and in the sweep use the latest block on each call and are not pinned to one block |
| [CHN-25](#chn-25) | Low | Verified | Direct order transactions have no execution deadline, so a delayed transaction stays valid |
| [CHN-26](#chn-26) | Low | Verified | Forwarded-mode Perpl does not bind the contract and the chain that it reads to the deployment that the API key trades on |
| [CHN-27](#chn-27) | Low | Verified | In relay mode each KURU2 cancel goes through the Relay, so an unreachable Relay leaves the orders resting |
| [CHN-28](#chn-28) | Low | Verified | KURU2 Relay order entry takes each intent deadline and nonce from the host clock with no comparison with block time, so a clock error makes each cancel invalid |
| [CHN-29](#chn-29) | Low | Verified | KURU2 direct order entry has no shutdown sweep, no slot read-back, and no method to cancel a signed transaction |
| [CHN-30](#chn-30) | Low | Verified | KURU2 order entry and kuru2_onboard sign for the chain ID that the RPC node reports |
| [CHN-31](#chn-31) | Low | Verified | KURU2 startup checks the TRADE permission of the trading key on venue.account_id, but does not check the owner of that account |
| [CHN-32](#chn-32) | Low | Verified | The Crystal adapter ignores order events and fills of the account that agree with no tracked order |
| [CHN-33](#chn-33) | Low | Verified | The Crystal adapter reports each reverted transaction as Reverted, so post-only orders that cross count toward the burst stop of the strategy |
| [CHN-34](#chn-34) | Low | Verified | The KURU2 receipt reader finds Relay outcome logs by topic only and does not check the address that emits them |
| [CHN-35](#chn-35) | Low | Verified | The KURU2 receipt reader reports an unknown operation outcome as an ended order, also when the receipt has a live record of the account |
| [CHN-36](#chn-36) | Low | Verified | The KURU2 startup cancel does not fence each intent of an earlier run, and the shutdown sweep trusts the host clock |
| [CHN-37](#chn-37) | Low | Verified | The Perpl adapter reports a liquidator cancel as an expiry and does not detect a liquidation or a position that the fills do not explain |
| [CHN-38](#chn-38) | Low | Verified | The blocking RPC client applies its timeout to the response head and to the body separately, so one on-chain send can run longer than MAX_SEND_DURATION |
| [CHN-39](#chn-39) | Low | Verified | With `onchain_blocks` set to `proposed`, KURU2 maker fills come from blocks that are not final, and no code corrects them |
| [CHN-40](#chn-40) | Low | Verified | Fixed KURU2 gas limits let a market participant make an order that trades on arrival run out of gas |
| [CHN-41](#chn-41) | Low | Verified | Perpl orders have no expiry, and the forwarded sweep has only the trading socket that failed |
| [CHN-42](#chn-42) | Info | Verified | Perpl forwarded order entry uses unchecked narrowing and addition on values from the config and the venue API |
| [CHN-43](#chn-43) | Info | Verified | The Crystal adapter has no funded order on record, and no test verifies its call encodings against the chain |
| [CHN-44](#chn-44) | Info | Verified | The on-chain clientOrderId of KURU2 is an unsalted hash of the internal order IDs |
| [CHN-45](#chn-45) | Info | Verified | Perpl direct order entry does not detect forwarded requests for the account, and the docs do not tell the operator to revoke forwarding |

<a id="chn-01"></a>
### CHN-01 · High · Crystal and Perpl order entry accept fills, market units, resting orders, and the starting position from one RPC endpoint with no second source

- Severity: High. Status: Verified. Category: trust-in-external-data.
- Decision: Risk accepted. The owners accept this risk. Each Strategy process and each recorder uses an RPC endpoint that the operator runs or trusts, and the system does not defend against a malicious or compromised endpoint. The weakness stays in the code.
- Components: Shared on-chain transport (crates/venues/src/evm/transport.rs); Crystal order entry (crates/venues/src/crystal); Perpl order entry (crates/venues/src/perpl); Starting position read (crates/runtime/src/venue_position.rs, crates/venues/src/wallet_balances.rs); Per-order caps (crates/execution/src/limits.rs)
- Locations: `crates/venues/src/evm/transport.rs:635`, `crates/venues/src/evm/transport.rs:656`, `crates/venues/src/crystal/venue/reconcile.rs:202`, `crates/venues/src/crystal/rpc.rs:133`, `crates/venues/src/crystal/abi.rs:76`, `crates/venues/src/crystal/rpc.rs:171`, `crates/runtime/src/venue_position.rs:47`, `crates/venues/src/perpl/rpc.rs:242`

The on-chain order entry adapters read market units, resting orders, the starting position, logs, and receipts from the one endpoint in `RPC_URL`. Each check compares an answer of the endpoint only with a different answer of the same endpoint. A malicious or compromised endpoint can thus forge or hide fills, make the adapter stop tracking a resting order, give false token decimals that make a sell order larger than the per-order caps, hide resting orders at startup, and set a false starting position. No component compares the strategy position with the account during a run.

**Attacker.** A malicious or compromised RPC node or RPC provider that the strategy process uses in normal operation. An attacker on the network path is a weaker variant: it needs a plain HTTP `RPC_URL`, which is not the documented default.

**Preconditions.** A Crystal or Perpl strategy uses the endpoint as `RPC_URL`. The design has only one endpoint, thus this is the normal condition. The false market units, the hidden resting orders, and the false starting position need the attacker at startup. The network-path variant also needs an `RPC_URL` with the http scheme.

**Attack path.**

1. False fill: `RpcTransport::poll_once` reads the logs of each block with `eth_getLogs` (crates/venues/src/evm/transport.rs:635). For each log it checks only the block hash (crates/venues/src/evm/transport.rs:656) and that one transaction index has one transaction hash (crates/venues/src/evm/transport.rs:669). It builds a receipt with `success: true` (crates/venues/src/evm/transport.rs:666).
2. The endpoint relays the transactions of the strategy, thus it knows the cloid, price, and size of each resting order. It returns a `Fill` log with the router address, the market topic, the owner topic, and these values.
3. The Crystal `apply` function accepts the log, because side, price, and size agree with the live tracked order (crates/venues/src/crystal/venue/reconcile.rs:174). It emits `OrderEvent::Filled` (crates/venues/src/crystal/venue/reconcile.rs:202). When `remaining` is 0, it sets the order to not live (crates/venues/src/crystal/venue/reconcile.rs:201), but the real order stays on the book. A false partial fill changes the position and keeps the order tracked.
4. The strategy changes its position and its quotes from the false fill. A strategy with a second venue sends a real hedge order there. A market participant, possibly the same attacker, then trades against quotes that the strategy prices from the false position.
5. Easier variant: an `OrdersUpdated` log with kind 0 or 1 and no pending action sets the tracked order to not live and emits `Expired`, with no price check and no size check (crates/venues/src/crystal/venue/reconcile.rs:150). A later true fill of that order has no live owner, and `apply` skips it with no error (crates/venues/src/crystal/venue/reconcile.rs:170).
6. Hidden fill and false receipt: the transport accepts an empty `eth_getLogs` answer for a block below the head (crates/venues/src/evm/transport.rs:650). It uses the `status` and the `logs` of a receipt as given (crates/venues/src/evm/transport.rs:679, crates/venues/src/evm/transport.rs:683). The only identity check is the transaction hash (crates/venues/src/evm/transport.rs:555).
7. False market units: `CrystalMarketParams::fetch` reads `getMarket` and each token `decimals()` through the endpoint (crates/venues/src/crystal/rpc.rs:49, crates/venues/src/crystal/rpc.rs:86). `connect` reads them again through the same endpoint and compares the two answers (crates/venues/src/crystal/rpc.rs:133). The endpoint adds k to the base decimals and multiplies the scale factor by 10^k. `raw_price` gives the same value (crates/venues/src/crystal/abi.rs:58), thus the tick check passes (crates/runtime/src/crystal.rs:63).
8. `GuardedExecutionVenue::submit` checks the quantity of the request before the conversion (crates/execution/src/limits.rs:120, crates/execution/src/limits.rs:45). `raw_base` then multiplies by ten to the power of the false base decimals (crates/venues/src/crystal/abi.rs:76). A sell order is 10^k times the checked quantity. A buy order does not change, because `resting_size` divides by the false scale factor (crates/venues/src/crystal/abi.rs:86). `base()` divides each fill by the false scale (crates/venues/src/crystal/abi.rs:111), thus the strategy counts only a fraction of each partial sell fill.
9. Perpl has the same pattern: `PerplMarketParams::fetch` takes `price_decimals` and `lot_decimals` from the endpoint (crates/venues/src/perpl/rpc.rs:116, crates/venues/src/perpl/rpc.rs:117), `check_market_and_account` compares them with a second read through the same endpoint (crates/venues/src/perpl/rpc.rs:242), and `raw_lot` scales each order with `lot_decimals` (crates/venues/src/perpl/abi.rs:47).
10. Startup: a zero answer for `addressToUserId` makes the Crystal `resting_orders` return no order (crates/venues/src/crystal/rpc.rs:171), and startup then sends no cancel (crates/venues/src/resting_at_startup.rs:76). `venue_starting_positions` reads the balances or the position through the same `RPC_URL` (crates/runtime/src/venue_position.rs:47, crates/runtime/src/wallet_telemetry.rs:241) and gives the result to the strategy as the starting position (crates/runtime/src/venue_position.rs:108). Its one call site is at startup (crates/runtime/src/bin/algo_mm_bot/multi_venue.rs:477).

**Impact.** The strategy trades from a false position. False fills move its quotes and cause real hedge orders on a second venue. Real orders that the adapter no longer tracks stay on the book at old prices, and no component cancels them during the run. False decimals make a sell order a power of ten larger than `max_order_quantity`, and the position limits count from the same false data. A false startup answer leaves old orders resting or sets a false starting position. The endpoint cannot sign and cannot move funds directly. A loss occurs when a market participant trades against orders that the strategy prices or sizes from false data. On the Crystal spot venue, the venue balances of the account bound that loss, and the base balance bounds the size of a sell order. On Perpl, the collateral of the account bounds the loss. The weakness is in the shared on-chain transport, thus each venue on that transport has the same trust in the endpoint.

**Evidence.**

- `crates/venues/src/crystal/rpc.rs:133`: `if !ChainMarket::read(transport.json_rpc(), &router_address, &market)?.matches(params) {` The second read of the market parameters uses the same endpoint as the first read. An endpoint that gives the same false values two times passes.
- `crates/venues/src/evm/transport.rs:656`: `if string(log, "blockHash")? != hash {` The block hash comparison is the only content check on a log. The hash itself comes from a header answer of the same endpoint, and the transport does not calculate it.
- `crates/venues/src/crystal/venue/reconcile.rs:202`: `events.push(OrderEvent::Filled {` A `Fill` log that agrees with a live tracked order becomes a fill of the strategy with no check against the chain.
- `crates/venues/src/crystal/abi.rs:76`: `let value = scaled(quantity, ten(self.base_decimals), BigUint::from(1u8))?;` The raw order size uses the base decimals that the endpoint gave. The per-order caps apply before this conversion.
- `crates/venues/src/crystal/rpc.rs:171`: `if read_uint(&user)? == 0 {` A zero answer from the endpoint makes startup find no resting order, thus startup sends no cancel.
- `crates/venues/src/perpl/rpc.rs:242`: `let perpetual = read_perpetual(transport.json_rpc(), &exchange_address, params.perp_id)?;` The Perpl startup check reads the units again through the same endpoint.

**Existing mitigations.** The transport checks the chain ID answer at startup (crates/venues/src/evm/transport.rs:254). Each transaction carries the chain ID of the transport and sends no value (crates/venues/src/evm/transport.rs:758, crates/venues/src/evm/transport.rs:764), thus the endpoint cannot get the key or transfer funds. The transport checks the receipt transaction hash (crates/venues/src/evm/transport.rs:555), the parent hash of each block (crates/venues/src/evm/transport.rs:611), and the block hash of each log (crates/venues/src/evm/transport.rs:656). These checks give consistency between answers of one endpoint. They do not prove that the data is from the chain. On Crystal, a `Fill` whose cloid has a live tracked order stops the venue when side, price, or size is different (crates/venues/src/crystal/venue/reconcile.rs:181). A `Fill` whose cloid has no live tracked order does not stop the venue: `apply` skips it (crates/venues/src/crystal/venue/reconcile.rs:170). On Perpl, a maker fill of an order that the venue does not hold stops the venue (crates/venues/src/perpl/venue/reconcile.rs:367). The Crystal fatal sweep and the next startup cancel resting orders, but they read the order list through the same endpoint (crates/venues/src/crystal/mod.rs:50, crates/venues/src/crystal/mod.rs:68). The quick start gives an HTTPS endpoint (docs/quickstart.md:124), and the HTTP client checks TLS certificates. The Crystal documentation says that no funded order has been placed through the adapter yet (docs/venues/order-entry/crystal.md:185).

**Recommendation.** 1. Pin the units. Add the expected token decimals, scale factor, and token addresses to the Crystal venue config, and the expected `price_decimals` and `lot_decimals` to the Perpl venue config, or take them from the recorded market definition. Make `CrystalMarketParams::fetch` and `PerplMarketParams::fetch` refuse a different chain answer. 2. Add a reconciliation on a timer in the strategy process. For Crystal, read the base balance, subtract `target_base_quantity`, and compare the result with the strategy position. For Perpl, read `getPosition` and compare. When the difference is larger than a tolerance, make the venue fatal so that the strategy stops and cancels its orders. 3. Add an optional second endpoint (a new secrets variable next to `RPC_URL`) for the startup reads in `connect`, `resting_orders`, and `venue_starting_positions`, and for the timed reconciliation. Refuse to start when the two endpoints disagree. 4. In `rpc_url` (crates/venues/src/evm/fees.rs:31), refuse a URL that is not https unless the host is loopback. 5. Say in docs/venues/order-entry/crystal.md and the Perpl page that the endpoint must be one that the operator controls or trusts. A `logsBloom` check against a header from the same endpoint does not stop this attacker, because the endpoint can also make the header.

**Verification.** Three verifiers examined the Crystal member and all three confirmed it at high severity; two had high confidence and one had medium confidence. They corrected these points: false decimals enlarge only sell orders, the endpoint cannot move funds directly, a false fill stops tracking only when `remaining` is 0, and the network-path variant is medium because it needs a plain HTTP `RPC_URL`. The Perpl member and the shared-transport member had no verifier; the writer of this entry read each Perpl line that this entry cites, and no verifier examined the Perpl attack path from start to end.

**Related entries.** [CHN-32](#chn-32)

<a id="chn-02"></a>
### CHN-02 · High · KURU2 order entry builds fills, order state, and startup cancels from receipts and reads of one RPC endpoint, and no later step reconciles them

- Severity: High. Status: Verified. Category: trust-in-external-data.
- Decision: Risk accepted. The owners accept this risk. Each Strategy process and each recorder uses an RPC endpoint that the operator runs or trusts, and the system does not defend against a malicious or compromised endpoint. The weakness stays in the code.
- Components: KURU2 receipt conversion and receipt poller (crates/venues/src/kuru/mod.rs, crates/venues/src/kuru/sync_send.rs); KURU2 receipt reader (crates/venues/src/kuru/v2/receipt.rs); KURU2 startup slot read (crates/venues/src/kuru/v2/startup.rs); Held fills of the account (crates/runtime/src/bin/algo_mm_bot/kuru_live.rs); Starting position (crates/runtime/src/venue_position.rs)
- Locations: `crates/venues/src/kuru/mod.rs:1596`, `crates/venues/src/kuru/mod.rs:1518`, `crates/venues/src/kuru/sync_send.rs:112`, `crates/venues/src/kuru/v2/receipt.rs:83`, `crates/venues/src/kuru/v2/receipt.rs:330`, `crates/venues/src/kuru/v2/startup.rs:285`, `crates/runtime/src/bin/algo_mm_bot/kuru_live.rs:177`, `crates/runtime/src/venue_position.rs:47`

The KURU2 adapter makes order events from each receipt that the endpoint in `RPC_URL` returns. It copies the status, the transaction hash, and the logs with no validation, and the startup slot read and the balance read use the same endpoint. A hostile endpoint can thus forge fills, hide fills, report a successful transaction as reverted, and prevent the startup cancels. During a run, no code compares the slots or the balances with the strategy position.

**Attacker.** A malicious or compromised RPC node or RPC provider that the operator uses as `RPC_URL`. An attacker on the network path is a second case, but only when `RPC_URL` is a plain HTTP address. That case is a non-default configuration and is medium.

**Preconditions.** A KURU2 strategy uses the endpoint for receipts and startup reads. Kuru Relay order entry, which is the default, and direct order entry both read receipts from `RPC_URL`. With Kuru Relay, the endpoint does not carry the transactions and can only give false answers. With direct order entry, it can also hold back a transaction.

**Attack path.**

1. The strategy sends a placement. A direct send uses the answer of `eth_sendRawTransactionSync` as the receipt (crates/venues/src/evm/sync_send.rs:292, crates/venues/src/kuru/sync_send.rs:112). A send with no answer, and each Kuru Relay send, read `eth_getTransactionReceipt` from the same endpoint (crates/venues/src/kuru/mod.rs:1518).
2. The endpoint returns a receipt with status `0x1` and one `TradesPacked` log from the market address. The log holds a record with the operation index of the leg and a fill size that is not larger than the order quantity.
3. `into_kuru_receipt` copies the status, the hash, and the logs (crates/venues/src/kuru/mod.rs:1592, crates/venues/src/kuru/mod.rs:1596). `read_receipt` filters only on the market address and puts the record into the fills of the leg (crates/venues/src/kuru/v2/receipt.rs:43, crates/venues/src/kuru/v2/receipt.rs:111).
4. `leg_events` emits `Accepted` and `Filled` (crates/venues/src/kuru/v2/receipt.rs:234). `filled_event` takes the price and the quantity from the record (crates/venues/src/kuru/v2/receipt.rs:140).
5. The order manager checks only positive finite values, the fill ID, the side, and the remaining quantity (crates/execution/src/transitions.rs:129, crates/execution/src/transitions.rs:163). The strategy position and PnL change, but no trade occurred.
6. The endpoint repeats the false fill on each new placement. The position limits and the quote skew use the false position, and the strategy sends real orders from it.
7. Variant, false revert: the endpoint gives status `0x0` for a transaction that succeeded. Each leg gets a reject (crates/venues/src/kuru/v2/receipt.rs:330) and the slot of a new placement becomes free. The order rests with no order record. A later fill of it from the live stream is dropped after 30 s with a log line only (crates/runtime/src/bin/algo_mm_bot/kuru_live.rs:182).
8. Variant, hidden fill: the endpoint removes the `TradesPacked` log of an IOC. The leg gets `Accepted` and `Expired`, and the position does not change (crates/venues/src/kuru/v2/receipt.rs:254).
9. Variant, startup: the endpoint answers 0 to each `getOrderId` call, so startup sends no cancel (crates/venues/src/kuru/v2/startup.rs:300, crates/venues/src/resting_at_startup.rs:76). The balance read for the starting position uses the same endpoint (crates/runtime/src/venue_position.rs:47).

**Impact.** The attacker sets the position that the strategy acts on. The position limits and the PnL monitor use false numbers, and real orders follow from them. A forged fill is limited to the side and the remainder of one sent order, but the price and the fee in it have no limit, and the error adds up across orders. Orders can rest with no order record until a later placement uses the same slot or until a sweep through an honest endpoint. The attacker gets no key and moves no funds directly. The loss occurs through real orders on a false position, and the account balances in the market are the limit of the loss.

**Evidence.**

- `crates/venues/src/kuru/mod.rs:1596`: `success: self.status == "0x1",` The receipt status from the endpoint decides between fills and rejects, with no check.
- `crates/venues/src/kuru/mod.rs:1518`: `.nullable::<KuruRpcTransactionReceipt>("eth_getTransactionReceipt", json!([tx_hash]))?;` The receipt poller reads from the same `RPC_URL` client.
- `crates/venues/src/kuru/v2/receipt.rs:111`: `result.fills.push((fill, share));` Each `TradesPacked` record of the receipt becomes a fill of the leg.
- `crates/venues/src/kuru/v2/receipt.rs:336`: `RejectReason::Reverted(revert::REVERTED_REASON.to_owned()),` A receipt with a false status gives a reject for each leg.
- `crates/venues/src/kuru/v2/startup.rs:300`: `if order_id != 0 {` A zero answer for each slot makes startup find no resting order.
- `crates/runtime/src/bin/algo_mm_bot/kuru_live.rs:182`: `"KURU2 dropping fill {} of our order {}: no acceptance named it within {}s",` A fill of the account that no order record names is dropped with a log line. The position drift becomes permanent here.

**Existing mitigations.** The receipt reader ignores logs from other addresses (crates/venues/src/kuru/v2/receipt.rs:43). The order manager refuses a fill with the wrong side or above the order remainder, and ignores a repeated fill ID (crates/execution/src/transitions.rs:139, crates/execution/src/transitions.rs:157, crates/execution/src/transitions.rs:163). A cancel that is refused as already filled, with no fill in 60 s, starts a graceful shutdown (crates/runtime/src/bin/algo_mm_bot/live.rs:490). The live submit reject policy stops the strategy after 6 rejects in 10 s or 25 unexpected rejects in sequence (crates/strategy/src/submit_reject_policy.rs:74, crates/strategy/src/submit_reject_policy.rs:52), so the false revert variant cannot continue for a long time. A later placement takes the lowest free slot and replaces an order that rests there (crates/venues/src/kuru/v2/slots.rs:59). Startup reads the slots again after its cancels, but through the same endpoint. The documented `RPC_URL` uses HTTPS (docs/quickstart.md:124).

**Recommendation.** 1. Add a reconciliation on a timer in the strategy process. Read `getOrderId` for the 62 slots, as `RestingSlots::resting_orders` does, and the AccountCore balances with `BalanceReader::read`. Compare them with the slot book and the strategy position, and stop the strategy on a difference. Use a second independent endpoint for these reads. 2. In `KuruLiveSafetyVenue::hold_fills`, make a fill of the account that no order record names after `KURU2_HELD_FILL_NS` a fatal error. The live stream is an independent source when its recorder does not use the same endpoint. 3. In `read_receipt` and `leg_events`, make an undecodable market log, or a successful receipt with no result for a leg, a fatal error. 4. Make `rpc_url` in crates/venues/src/evm/fees.rs refuse a plain HTTP `RPC_URL` unless the host is loopback. 5. A comparison of the receipt hash with the locally computed hash finds only a defective endpoint. A hostile endpoint can return the correct hash, so do not use that comparison as the control.

**Verification.** Three verifiers examined the weakness and all three confirmed it at high. They corrected these points: a hash comparison does not stop this attacker, an order with no order record stays only until its slot is used again, a forged fill is limited to the remainder of one order, and the plain HTTP network path is medium. They added the hidden IOC fill and the dropped live stream fill.

**Related entries.** [CHN-10](#chn-10), [CHN-39](#chn-39), [REC-20](07-recorders.md#rec-20)

<a id="chn-03"></a>
### CHN-03 · High · KURU2 order entry takes the price and size scales from one RPC endpoint with no pinned value and no second source

- Severity: High. Status: Verified. Category: trust-in-external-data.
- Decision: Risk accepted. The owners accept this risk. Each Strategy process and each recorder uses an RPC endpoint that the operator runs or trusts, and the system does not defend against a malicious or compromised endpoint. The weakness stays in the code.
- Components: KURU2 startup reads (`fetch_kuru2_params`, crates/venues/src/kuru/v2/startup.rs); KURU2 tick check (`check_kuru2_tick_size`, crates/runtime/src/bin/algo_mm_bot/kuru_live.rs); Order caps (`GuardedKuruExecutionClient`, crates/venues/src/kuru/mod.rs); KURU2 price and size encoders and receipt reader (crates/venues/src/kuru/v2)
- Locations: `crates/venues/src/kuru/v2/startup.rs:29`, `crates/venues/src/kuru/v2/startup.rs:33`, `crates/runtime/src/bin/algo_mm_bot/kuru_live.rs:135`, `crates/venues/src/kuru/mod.rs:485`, `crates/venues/src/kuru/v2/mod.rs:302`, `crates/venues/src/kuru/v2/mod.rs:326`, `crates/venues/src/kuru/mod.rs:1693`, `crates/venues/src/kuru/v2/receipt.rs:140`

At startup, `fetch_kuru2_params` reads the price scale, the size scale, the tick, and the minimum notional of the market from the endpoint in `RPC_URL`. No config value, market definition, or second endpoint confirms them. A hostile endpoint returns false scales, and the strategy process then signs orders with a price and a size that are different from the values that the strategy selected and that the order caps checked. Receipt fills use the same false scales, so the recorded position does not show the error.

**Attacker.** A malicious or compromised RPC node or RPC provider that the operator uses as `RPC_URL`. The attacker gets the funds only if the attacker also rests orders in the KURU2 market. An attacker on the network path is a second case, but only when `RPC_URL` is a plain HTTP address. That case is a non-default configuration and is medium.

**Preconditions.** A KURU2 strategy process starts and reads the market through the hostile endpoint. One forged answer at startup is sufficient. Kuru Relay order entry and direct order entry are both affected. An immediate trade needs an order that can take liquidity: an Aggressor IOC, or a Quoter order without `post_only`, which is the default (crates/config/src/actor_config.rs:211).

**Attack path.**

1. The operator starts a KURU2 strategy. `kuru2_live_venue` calls `fetch_kuru2_params` and then `check_kuru2_tick_size` (crates/runtime/src/bin/algo_mm_bot/kuru_live.rs:56, crates/runtime/src/bin/algo_mm_bot/kuru_live.rs:62).
2. `fetch_kuru2_params` reads `getMarketParams()` through `client.rpc.eth_call` and keeps the price scale, the size scale, the tick, and the minimum notional (crates/venues/src/kuru/v2/startup.rs:29, crates/venues/src/kuru/v2/startup.rs:33). The only check on the answers is the market state (crates/venues/src/kuru/v2/startup.rs:48).
3. The endpoint returns a false scale, for example a price scale and a size scale that are each 10 times the true value. It answers all other calls correctly.
4. `check_kuru2_tick_size` compares the configured tick with the price scale and the chain tick (crates/runtime/src/bin/algo_mm_bot/kuru_live.rs:135). The endpoint supplies the two chain values, so the check has no independent input and passes.
5. The strategy sends an order. `check_order` compares the unscaled price and quantity with the caps (crates/venues/src/kuru/mod.rs:485).
6. `raw_price` and `raw_size` multiply by the false scales (crates/venues/src/kuru/v2/mod.rs:302, crates/venues/src/kuru/v2/mod.rs:326, crates/venues/src/kuru/mod.rs:1693). `ensure_min_notional` uses the same scales (crates/venues/src/kuru/v2/mod.rs:352). The signed order has 10 times the size and a limit price 10 times the intended price.
7. A bid at that price is marketable. The adapter sets the post-only flag only when the request asks for it (crates/venues/src/kuru/v2/mod.rs:398), so a default Quoter bid trades on arrival through the resting asks.
8. `filled_event` divides the receipt fills by the same false scales (crates/venues/src/kuru/v2/receipt.rs:140). The strategy records a fill of normal size, so the position limits do not stop the next order.

**Impact.** The price and size of each signed order are wrong by the factor that the endpoint selects. The caps `max_order_quantity` and `max_order_quote_notional` do not limit the on-chain order. The position is wrong for fills from receipts. The account pays for trades at bad prices, up to the AccountCore balance of the one account that the strategy trades. The loss amount depends on the account balance and the book depth, because nearer resting orders fill first. The signing key and other accounts are not at risk.

**Evidence.**

- `crates/venues/src/kuru/v2/startup.rs:29`: `let data = call(views::GET_MARKET_PARAMS, &[])?;` The scales come from one `eth_call` answer of the endpoint in `RPC_URL`.
- `crates/venues/src/kuru/v2/startup.rs:33`: `let size_precision = market.size_precision;` The size scale is kept with no range check and no comparison.
- `crates/runtime/src/bin/algo_mm_bot/kuru_live.rs:137`: `if (ticks - ticks.round()).abs() > 1e-9 || ticks.round() < 1.0 {` The only startup check on the scales. The price scale and the chain tick in it come from the endpoint.
- `crates/venues/src/kuru/mod.rs:485`: `.check("Kuru", action, internal_order_id, price, base_quantity)` The caps see the unscaled price and quantity.
- `crates/venues/src/kuru/v2/mod.rs:302`: `let scaled = price * params.price_precision as f64;` The signed raw price uses the scale from the endpoint.
- `crates/venues/src/kuru/v2/receipt.rs:141`: `quantity: fill.fill_size as f64 / params.size_precision as f64,` Receipt fills use the same false scale, so the recorded quantity looks normal.

**Existing mitigations.** The raw price must fit in a u32 and be a multiple of the tick that the endpoint reports (crates/venues/src/kuru/v2/mod.rs:304, crates/venues/src/kuru/v2/mod.rs:313). Maker fills come from the live stream with the scales of the recorder (crates/runtime/src/lib.rs:188), and the order manager refuses a fill that is larger than the order remainder (crates/execution/src/transitions.rs:163). This control acts only after the fill and does not cover taker fills from a receipt. With `post_only: true`, a false price scale does not cause an immediate trade, but a false size scale still rests an order above the caps. The documented `RPC_URL` uses HTTPS (docs/quickstart.md:124). The endpoint supplies the scales only at startup.

**Recommendation.** Pin the scales. Add the expected price scale, size scale, and chain tick to the KURU2 venue block of the runtime config, or read them from a checked-in market definition, and make `fetch_kuru2_params` refuse to start when the chain answer is different. As an alternative, compare the answers with a second independent endpoint, or with the `market_definition` of recorded segments when the recorder reads a different endpoint. Do not use the recorder check in crates/venues/src/kuru2/definition.rs as the only fix, because it reads the same type of endpoint data. After the scales are pinned, also apply the caps to the raw price and size in `GuardedKuruExecutionClient`. Make `rpc_url` in crates/venues/src/evm/fees.rs refuse a plain HTTP `RPC_URL` unless the host is loopback.

**Verification.** Three verifiers examined the weakness and all three confirmed it at high. They corrected the root cause: the defect is the unconfirmed scales, not the sequence of the cap check, and the caps are optional. They also corrected the impact: only receipt fills use the false scales, and the AccountCore balance of one account is the limit of the loss. One verifier traced a maker overfill error to a graceful shutdown; a second verifier did not confirm that stop.

**Related entries.** [CHN-15](#chn-15)

<a id="chn-04"></a>
### CHN-04 · High · The KURU2 adapter reads the receipt of any transaction hash that Kuru Relay returns as the result of its intent

- Severity: High. Status: Verified. Category: trust-in-external-data.
- Decision: Fixed. Pull request #525 answers a Relay call only from a receipt that carries the trading wallet's log of the intent, or from a failure. A failure is answered at once, and a check after the intent's deadline stops the strategy if the intent ran after all. A successful receipt without the log is settled from the chain once the intent has expired. A mainnet check over 336 Relay transactions confirms the wallet log on every receipt that succeeded.
- Components: KURU2 Relay order entry (crates/venues/src/kuru/v2/relay.rs, relay_send.rs, receipt.rs); Kuru receipt poller (crates/venues/src/kuru/mod.rs); KURU2 maker fill matching (crates/runtime/src/lib.rs)
- Locations: `crates/venues/src/kuru/v2/relay.rs:270`, `crates/venues/src/kuru/v2/relay_send.rs:353`, `crates/venues/src/kuru/mod.rs:1603`, `crates/venues/src/kuru/v2/receipt.rs:43`, `crates/venues/src/kuru/v2/receipt.rs:68`, `crates/venues/src/kuru/v2/receipt.rs:234`, `crates/venues/src/kuru/v2/relay.rs:326`, `crates/runtime/src/lib.rs:157`

The KURU2 adapter takes the `txHash` of a Kuru Relay reply and reads the receipt of that hash as the result of the signed intent. No code binds the receipt to the intent: the adapter does not check the trading wallet intent log, the `accountId` topic, the `clientOrderId`, the sender, or the block time. The receipt reader files each market record and each trade under its operation index for all accounts. Thus a malicious or compromised Relay forges accepts, fills, and rejects, and the strategy then quotes and applies its position limits on a false position.

**Attacker.** A malicious or compromised Kuru Relay (a venue endpoint in normal use). An attacker on the network path has the same position only when `KURU_RELAY_URL` has an `http` value, which is not the default.

**Preconditions.** The KURU2 venue uses Relay order entry, which is the default (crates/venues/src/kuru/v2/startup.rs:150). The attacker controls the reply to `POST /relay`. `RPC_URL` can be honest. The attacker knows the hash of one successful transaction of a different account in the same KURU2 market, or makes such a transaction with its own account. The transaction can be old.

**Attack path.**

1. The strategy process signs an intent and `submit_with_authorization` posts it to `/relay` (crates/venues/src/kuru/v2/relay.rs:267). The Relay reads the side, the price, and the size of each operation in the payload.
2. The attacker does not broadcast the intent. The attacker answers with status `BROADCAST` and a `txHash` H. H is a successful transaction of a different account in the same market, whose operation 0 filled a quantity that is not larger than the order quantity.
3. The Relay client accepts the reply and reads no other field (crates/venues/src/kuru/v2/relay.rs:268-270). `run_worker` gives H and the pending legs to the receipt poller without a check (crates/venues/src/kuru/v2/relay_send.rs:353, 375). `SubmittedKuruTransaction` does not contain the intent nonce, the `clientOrderId`, or the trading key (crates/venues/src/kuru/mod.rs:700).
4. The poller reads the receipt of H from `RPC_URL` (crates/venues/src/kuru/mod.rs:1089). The receipt type keeps no sender and no target (crates/venues/src/kuru/mod.rs:1556), and the conversion keeps only the first topic of each log (crates/venues/src/kuru/mod.rs:1603).
5. `bundled_intents` only counts wrapper outcome logs, so a receipt with zero or one such log passes (crates/venues/src/kuru/v2/receipt.rs:459-460).
6. `read_receipt` filters the logs by market address only (crates/venues/src/kuru/v2/receipt.rs:43). It uses `ctx.account_id` only for the slot book and the delete sets (crates/venues/src/kuru/v2/receipt.rs:55, 84). It files each tagged record and each trade under `operation_index` for all accounts (crates/venues/src/kuru/v2/receipt.rs:68, 111).
7. `leg_events` returns `Accepted` and one `Filled` event for each trade for a `Place` leg or an `Ioc` leg with outcome `Filled` (crates/venues/src/kuru/v2/receipt.rs:234-236, 249-252). `filled_event` takes the side from the leg, so the side check of the order manager always passes (crates/venues/src/kuru/v2/receipt.rs:135).
8. The order manager accepts the fill because the quantity is not above the remaining quantity (crates/execution/src/transitions.rs:163). The engine adds the fill to the position (crates/strategy/src/engine.rs:766). The account on the venue does not change. The attacker can use the same H for each new intent.
9. Other confirmed paths. If operation 0 of H rests an order of the attacker account, the `Place` leg gets `Accepted` with that foreign order ID (crates/venues/src/kuru/v2/receipt.rs:225), and `kuru2_fill_order` then matches live stream trades on that order by instrument and venue order ID only (crates/runtime/src/lib.rs:156-157). If the Relay broadcasts the real intent and returns a different hash, each `Place` leg gets a reject and each `Cancel` leg gets `OrderAlreadyFilled` while the real orders rest and the real fills get no record (crates/venues/src/kuru/v2/receipt.rs:171, 176-182). The `candidateTxHash` of a `BROADCAST_RESULT_UNKNOWN` reply goes to the same poller with no check (crates/venues/src/kuru/v2/relay.rs:326-329, crates/venues/src/kuru/v2/relay_send.rs:194-196).

**Impact.** The attacker forges accepts, taker fills, and maker fills, or hides real fills and real resting orders. The position in the strategy then differs from the position on the venue. The strategy quotes, skews, hedges, and applies its position limits on a false position, on KURU2 and on a second venue of the same strategy. This can cause real loss. The drift stays until a restart, because the strategy counts its position from its own fills (crates/runtime/src/venue_position.rs:3) and no code compares the position with the account during a run. The attacker gets no key and cannot withdraw funds: the loss comes from the orders that the strategy sends, and the account balance and the order caps limit it.

**Evidence.**

- `crates/venues/src/kuru/v2/relay.rs:270`: `(Some("BROADCAST"), Some(tx_hash)) => Ok(Submitted::Broadcast { tx_hash }),` The client accepts any `txHash` string of the reply. No field binds the hash to the intent.
- `crates/venues/src/kuru/v2/relay_send.rs:353`: `Ok(submitted) => Sent::Transaction(submitted.tx_hash().to_owned()),` The worker gives the hash to the receipt poller without a check.
- `crates/venues/src/kuru/mod.rs:1603`: `topic0: log.topics.first().cloned().unwrap_or_default(),` The receipt conversion drops the `accountId` topic and the `executor` topic of each log.
- `crates/venues/src/kuru/v2/receipt.rs:43`: `if !log.address.eq_ignore_ascii_case(&ctx.market_address) {` The market address is the only filter on a log of the receipt.
- `crates/venues/src/kuru/v2/receipt.rs:68`: `let result = results.entry(record.operation_index).or_default();` The reader files each tagged record under its operation index, for records of all accounts.
- `crates/venues/src/kuru/v2/receipt.rs:234`: `Some(Outcome::Filled) => std::iter::once(accepted(tx_hash.clone()))` A `Filled` outcome in a foreign transaction gives `Accepted` and the fills of that transaction for the leg of the strategy.

**Existing mitigations.** The default Relay URL uses HTTPS, so a network-path attacker needs a non-default `http` value in `KURU_RELAY_URL`. The signature of the intent binds the account, the market, the nonce, the deadline, and the operations, and the trading key holds no funds. `bundled_intents` stops the strategy when a receipt has more than one wrapper outcome log (crates/venues/src/kuru/v2/receipt.rs:456). The order manager refuses a fill above the remaining quantity, and that error causes a graceful shutdown (crates/execution/src/transitions.rs:163). The side check does not protect receipt fills, because the side comes from the leg. An order in pending fill for 60 s causes a graceful shutdown (crates/runtime/src/bin/algo_mm_bot/live.rs:490), but this limit starts only after a cancel reject with `OrderAlreadyFilled`, not after a forged `Filled` outcome. The submit reject policy stops the strategy after repeated rejects. The lost-reply path binds a transaction to an intent with the wallet log (crates/venues/src/kuru/v2/lost_intent.rs:159-165); the normal path does not use that check. None of these controls stops the main path.

**Recommendation.** Add the intent header (nonce, `clientOrderId`, deadline) and the trading key address to `SubmittedKuruTransaction` in crates/venues/src/kuru/mod.rs. In the receipt path of crates/venues/src/kuru/v2/receipt.rs, accept a success receipt only when it contains the trading wallet intent log: log address equal to the trading key, topic `WALLET_INTENT_RAN_TOPIC0`, and the nonce and the `clientOrderId` of the intent, as `intent_log_tx` in crates/venues/src/kuru/v2/lost_intent.rs does. Keep all log topics in `KuruTransactionLog`. In `read_receipt`, use a market log only when its `accountId` topic is the configured account and its `clientOrderId` is that of the call. Do not make a reject final from a receipt that does not contain the wallet intent log: settle the call with the lost-reply read (`read_lost_intent`, `lastSeenOrderNonce` at a finalized block after the deadline), or stop with a fatal. Apply the same checks to the `candidateTxHash` of a `BROADCAST_RESULT_UNKNOWN` reply. Refuse a hash that is already pending and a hash that is not 32 bytes of hex. As a second control, compare the position of the strategy with the account base balance during the run and stop on a difference, and make a maker fill of the account that matches no order after `KURU2_HELD_FILL_NS` a fatal.

**Verification.** Three verifiers examined the weakness and all three confirmed the main path and the severity high. They corrected these points: the variant with a failure topic from a contract that is not the wrapper is not confirmed and is removed; the variant with one hash for two intents needs `KURU2_ADDITIONAL_TRADING_KEYS`, which is not the default; a forged maker fill needs a foreign order on the same side and a trade not above the remaining quantity; the side check and the 60 s pending fill limit do not stop a forged taker fill; and a failure receipt is not final before the deadline, so the recommendation uses the lost-reply read. The writer of this entry confirmed each quote at the cited line.

**Related entries.** [CHN-13](#chn-13)

<a id="chn-05"></a>
### CHN-05 · Medium · A Kuru Relay error code equal to the internal SIGNING_CLOSED marker makes the send worker drop a sent call with no event

- Severity: Medium. Status: Verified. Category: input-validation.
- Components: KURU2 Relay send worker (crates/venues/src/kuru/v2/relay_send.rs); Kuru Relay client (crates/venues/src/kuru/v2/relay.rs); Signing gate marker (crates/venues/src/kuru/v2/shutdown.rs)
- Locations: `crates/venues/src/kuru/v2/relay_send.rs:355`, `crates/venues/src/kuru/v2/relay_send.rs:359`, `crates/venues/src/kuru/v2/relay.rs:302`, `crates/venues/src/kuru/v2/shutdown.rs:24`, `crates/venues/src/kuru/v2/relay_send.rs:178`, `crates/venues/src/kuru/v2/relay_send.rs:204`

The Kuru Relay client copies the `code` string of a refusal reply into `RelayError.code`. The send worker uses the same field and the string `SIGNING_CLOSED` as its local marker for an intent that the signing gate did not sign. A Relay that answers a signed intent with this code makes the worker skip the call: no event, no fatal error, and no receipt poll. The orders of the call stay in pending submit or pending cancel, and the Relay can still broadcast the signed intent.

**Attacker.** A malicious or compromised Kuru Relay. An attacker on the network path qualifies only when an operator sets `KURU_RELAY_URL` to an http URL.

**Preconditions.** The KURU2 venue uses `order_entry` `relay`, which is the default (docs/architecture/kuru-relay.md:277). The attacker controls the body of a refusal reply to the Relay request.

**Attack path.**

1. `Kuru2Relay::submit` signs the intent and posts it to the Relay (crates/venues/src/kuru/v2/relay_send.rs:186, crates/venues/src/kuru/v2/relay_send.rs:191).
2. The attacker receives the signed intent and answers with a refusal body that has `status` REJECTED, `code` SIGNING_CLOSED, and `retryable` false.
3. `RelayClient::post` treats the reply as a refusal (crates/venues/src/kuru/v2/relay.rs:296) and copies the remote `code` string into `RelayError.code` (crates/venues/src/kuru/v2/relay.rs:302). No allowlist filters the code.
4. `submit` returns the error because it is not retryable (crates/venues/src/kuru/v2/relay_send.rs:204).
5. `run_worker` compares the code with the local marker and runs `continue` (crates/venues/src/kuru/v2/relay_send.rs:355, crates/venues/src/kuru/v2/relay_send.rs:359). This arm is before `resolve_failed_send` (crates/venues/src/kuru/v2/relay_send.rs:361), so the worker sends no event and no fatal error.
6. The attacker broadcasts the intent inside its 10 s deadline (crates/venues/src/kuru/v2/relay_send.rs:34), or does not.

**Impact.** The orders of the call stay in pending submit or pending cancel with no response. The Quoter does not act on a side that has an order in pending submit (crates/actors/src/quoter.rs:248), so that side stops. The order slots of the call stay reserved, because only a settle releases them (crates/venues/src/kuru/v2/slots.rs:85). If the attacker broadcasts the intent, the orders rest on the book with no venue order ID in the strategy, so the strategy cannot cancel them. The runtime drops a fill of such an order after 30 s with only a log line (crates/runtime/src/bin/algo_mm_bot/kuru_live.rs:182), so the position drifts. No fatal error stops the strategy, and the log line says that the shutdown sweep began, which misleads the operator. The exposure is limited to the orders of the calls that the attacker answers this way. The Relay cannot forge an intent, and no key or direct fund transfer is possible.

**Evidence.**

- `crates/venues/src/kuru/v2/relay.rs:302`: `code: value["code"].as_str().unwrap_or("HTTP_ERROR").to_owned(),` The error code comes from the remote reply with no filter.
- `crates/venues/src/kuru/v2/shutdown.rs:24`: `pub(super) const SIGNING_CLOSED: &str = "SIGNING_CLOSED";` The local marker is a string in the same namespace as the remote codes.
- `crates/venues/src/kuru/v2/relay_send.rs:178`: `code: SIGNING_CLOSED.to_owned(),` The signing gate makes its local refusal as a `RelayError` with this code. No field tells a local error from a remote error.
- `crates/venues/src/kuru/v2/relay_send.rs:354`: `// Shutting down: the call was never signed, so nothing went out.` The worker assumes that the code proves that nothing went out. A remote reply breaks this assumption.
- `crates/venues/src/kuru/v2/relay_send.rs:355`: `Err(error) if error.code == SIGNING_CLOSED => {` Local control flow depends on a string that the Relay can set.
- `crates/venues/src/kuru/v2/relay_send.rs:359`: `continue;` The worker drops the call with no event, no fatal error, and no receipt poll.

**Existing mitigations.** The default Relay URLs use https (crates/venues/src/kuru/v2/relay.rs:20), which limits the attacker to the Relay. Each intent has a 10 s deadline. Each other refusal code goes to `resolve_failed_send`, which gives a fatal error or a chain read. The shutdown sweep and the next startup cancel each occupied slot. No control covers the strategy while it runs.

**Recommendation.** Do not use a remote code string for local control flow. In `Kuru2Relay::submit` (crates/venues/src/kuru/v2/relay_send.rs:176), return a typed local error when the signing gate refuses, for example an enum variant or a field that `RelayClient::post` cannot set, and match that type in `run_worker` (crates/venues/src/kuru/v2/relay_send.rs:355). In `RelayClient::post` (crates/venues/src/kuru/v2/relay.rs:302), accept only codes from an allowlist of Relay codes, and map each other code, which includes the local codes `SIGNING_CLOSED`, `TRANSPORT`, and `CONNECT`, to a lost reply that settles from the chain or to a fatal error.

**Verification.** Two verifiers examined the weakness, traced the full path in the code, and confirmed it at medium with high confidence and no corrections. One verifier added that a refusal of the login requests with the same code also drops the call with no response, although no intent goes out in that case.

<a id="chn-06"></a>
### CHN-06 · Medium · A stored transport fault blocks the sweep of resting orders that follows a fatal error on Crystal and on Perpl direct order entry

- Severity: Medium. Status: Verified. Category: risk-control-bypass.
- Components: RpcTransport fault handling (crates/venues/src/evm/transport.rs); Order-entry worker stop and sweep (crates/venues/src/evm/live.rs); Crystal fatal sweep (crates/venues/src/crystal/mod.rs, crates/venues/src/crystal/rpc.rs); Perpl direct fatal sweep (crates/venues/src/perpl/mod.rs, crates/venues/src/perpl/rpc.rs)
- Locations: `crates/venues/src/evm/transport.rs:740`, `crates/venues/src/evm/transport.rs:503`, `crates/venues/src/evm/transport.rs:384`, `crates/venues/src/crystal/rpc.rs:204`, `crates/venues/src/perpl/rpc.rs:353`, `crates/venues/src/evm/live.rs:179`, `crates/venues/src/crystal/mod.rs:68`, `docs/venues/order-entry/README.md:41`

A refused send stores a fault in `RpcTransport`, and no code clears it. The fault stops the venue, and the worker then runs the sweep that cancels the resting orders of the account. The sweep sends its cancels through the same transport, and `send` returns the stored fault before it signs. Thus the sweep always fails for the fault class that the documentation names as a usual stop cause, and the orders stay on the book with no strategy to manage them.

**Attacker.** No attacker is necessary: one RPC rate limit, connection error, or node refusal starts the condition. A market participant who trades against the orders that stay gets the benefit. An RPC endpoint or an attacker on the network path can cause one refused send, but that party can already block cancels.

**Preconditions.** A Crystal venue, or a Perpl venue with direct order entry, has resting orders. One send gets an answer that the transport classifies as refused: a connection error, an HTTP status that is not a server error (for example 429), or a JSON-RPC error other than the sync send time limit. A confirmed nonce above the local sequence, or a send that cannot start, stores the same fault.

**Attack path.**

1. A send gets a refusal. A connection error, an HTTP status that is not a server error, and a JSON-RPC error are not marked as possibly live (crates/venues/src/evm/rpc.rs:78, crates/venues/src/evm/rpc.rs:94, crates/venues/src/evm/rpc.rs:105), and the send thread reports `SendOutcome::Refused` (crates/venues/src/evm/sync_send.rs:326).
2. `collect_sent` stores the fault (crates/venues/src/evm/transport.rs:503). The outside sender check and a send that cannot start also store a fault (crates/venues/src/evm/transport.rs:435, crates/venues/src/evm/transport.rs:793). No code clears it.
3. `check_health` returns the fault (crates/venues/src/crystal/venue.rs:442, crates/venues/src/perpl/venue.rs:458), and `Worker::poll` calls `stop` (crates/venues/src/evm/live.rs:278). The stopped worker answers each later request locally (crates/venues/src/evm/live.rs:213), so the shutdown cancels of the strategy are not sent.
4. `Worker::stop` calls `sweep_after_fatal` (crates/venues/src/evm/live.rs:179). The sweep reads the resting orders and calls `send_and_await_receipts` (crates/venues/src/crystal/rpc.rs:204, crates/venues/src/perpl/rpc.rs:353).
5. `send_and_await_receipts` calls `send` for each cancel (crates/venues/src/evm/transport.rs:384). `send` returns the stored fault before it signs (crates/venues/src/evm/transport.rs:740). The sweep runs one time only (crates/venues/src/crystal/venue.rs:111), and the worker logs `could not sweep its resting orders`.
6. The strategy process exits. The documented unit has `Restart=no` (docs/operations/users-and-permissions.md:89). The orders stay on the book until an operator cancels them or starts the strategy again.
7. The market price moves through the old prices, and a market participant fills the orders.

**Impact.** Resting orders stay at old prices with no manager for an unlimited time. The result is a trading loss that the size of the resting orders limits, and a position that no strategy manages. The comparison table in the documentation states that the worker cancels the resting orders after a fatal error, so an operator can believe that the account is flat. A second, smaller gap exists: a transaction that got no receipt stays valid on the chain, the transport only fails the poll after the pending time limit (crates/venues/src/evm/transport.rs:546), and no component replaces it, so it can land after the sweep.

**Evidence.**

- `crates/venues/src/evm/transport.rs:740`: `if let Some(fault) = &self.fault {` `send` returns the stored fault on line 741, before it signs or sends.
- `crates/venues/src/evm/transport.rs:503`: `self.fault.get_or_insert(fault);` A refused send stores the fault. No code clears it.
- `crates/venues/src/evm/transport.rs:384`: `.map(|(data, gas_limit)| self.send(data, gas_limit))` The sweep path sends each cancel through the same `send`.
- `crates/venues/src/crystal/rpc.rs:204`: `self.transport.send_and_await_receipts(calls)` The Crystal sweep cancels through the transport that has the fault. The Perpl direct sweep does the same at crates/venues/src/perpl/rpc.rs:353.
- `crates/venues/src/evm/live.rs:186`: `"{} could not sweep its resting orders after its fatal error ({error}); \` The only result of the failed sweep is this log line, which tells the operator to check the account by hand.
- `docs/venues/order-entry/crystal.md:118`: `- **Any send error the node returns**, including a nonce error, stops the` The documentation names a send error as a usual stop cause; this is the fault class for which the sweep cannot send.

**Existing mitigations.** The worker logs the failed sweep and tells the operator to check the account by hand (crates/venues/src/evm/live.rs:185), and the venue pages say the same (docs/venues/order-entry/crystal.md:127). The next startup cancels the resting orders of the account (crates/venues/src/crystal/mod.rs:50). The sweep can send after a fatal error that stores no transport fault, for example a reconcile error. A test confirms that a send after a fault fails (crates/venues/src/evm/transport/tests.rs:407); the sweep test does not use the real transport, so it does not show the defect.

**Recommendation.** Give `RpcTransport` a send path for the sweep that does not return the stored fault at crates/venues/src/evm/transport.rs:740 when the fault is a refused send. Before the sweep sends, read `eth_getTransactionCount` again and reset the local nonce sequence. In `Worker::stop` (crates/venues/src/evm/live.rs:177), try the sweep again for a limited time when it fails. For each transaction that has no receipt, send a replacement with the same nonce and a higher fee, for example a cancel. Add a test of `sweep_after_fatal` that uses the real `RpcTransport` after a refused send. Until the fix, correct docs/venues/order-entry/README.md:41 and the Crystal and Perpl pages to say that the sweep does not run after a send error.

**Verification.** Two verifiers examined the Crystal path and confirmed it at medium with no change to the claims. They added that the primary case is a fault with no attacker, that the sweep works only after a fatal error that stores no transport fault, and that the late-transaction gap is a secondary case. The Perpl direct path comes from members with no verdict; the writer of this entry confirmed in the code that it uses the same `send_and_await_receipts` function.

**Related entries.** [CHN-22](#chn-22), [CHN-41](#chn-41)

<a id="chn-07"></a>
### CHN-07 · Medium · On-chain order entry signs the gas price that the RPC node reports as the maximum fee and the priority fee, and no default fee cap exists

- Severity: Medium. Status: Verified. Category: trust-in-external-data.
- Components: Shared EVM fee selection (crates/venues/src/evm/fees.rs); RpcTransport::send for Crystal and Perpl direct order entry (crates/venues/src/evm/transport.rs); KuruRpcTransactionClient::sign_transaction for KURU2 direct order entry (crates/venues/src/kuru/mod.rs); Secrets table in docs/operations/live-strategies.md
- Locations: `crates/venues/src/evm/fees.rs:134`, `crates/venues/src/evm/fees.rs:161`, `crates/venues/src/evm/fees.rs:153`, `crates/venues/src/evm/fees.rs:129`, `crates/venues/src/evm/transport.rs:749`, `crates/venues/src/kuru/mod.rs:1465`, `crates/runtime/src/onchain.rs:38`, `docs/operations/live-strategies.md:167`

When no fee cap is set, `GasFees::current` returns the `eth_gasPrice` answer of the RPC node as the maximum fee and as the priority fee of each signed transaction. The only limit on the answer is the u64 range, and no code compares a new answer with the last one or with a ceiling. The documentation gives the two cap variables as not required, so the default setup of Crystal and of Perpl with `direct` order entry has this exposure. A malicious RPC node can make the wallet pay its native gas balance as fees in one transaction or in a small number of transactions, and no risk control stops on gas spend.

**Attacker.** A malicious or compromised RPC node behind `RPC_URL`. An attacker on the network path has the same position only when `RPC_URL` uses the `http` scheme, which is not the documented default.

**Preconditions.** The venue sends its own transactions: Crystal, Perpl with `order_entry` `direct` (the Perpl default), or KURU2 with `order_entry` `direct` (not the KURU2 default). `MAX_FEE_PER_GAS_WEI` and `MAX_PRIORITY_FEE_PER_GAS_WEI` are not set. For KURU2, the venue config also sets no `max_fee_per_gas_gwei` and no `max_priority_fee_per_gas_gwei`. The documented KURU2 `direct` example sets a priority fee, so an operator who copies that example is not exposed. The wallet holds a native balance for gas.

**Attack path.**

1. The operator starts a live strategy process with only the private key and `RPC_URL` in the secrets file, as docs/operations/live-strategies.md:170 describes. `FeeCaps::from_env` returns no cap (crates/runtime/src/onchain.rs:38).
2. `GasFees::start` reads `eth_gasPrice` from the RPC node, and `refresh_gas_price` reads it again each second and stores each answer without a comparison (crates/venues/src/evm/fees.rs:153).
3. The RPC node knows the wallet address from the nonce requests and knows the gas limits, which are constants in the source for Crystal and Perpl. It answers `eth_gasPrice` with a price P near the native balance divided by the gas limit. `fetch_gas_price` accepts each value that fits in u64 (crates/venues/src/evm/fees.rs:161).
4. With no caps, `GasFees::current` returns (P, P) (crates/venues/src/evm/fees.rs:134).
5. `RpcTransport::send` puts the two values into the EIP-1559 transaction and signs it (crates/venues/src/evm/transport.rs:749, crates/venues/src/evm/transport.rs:767). `KuruRpcTransactionClient::sign_transaction` does the same for KURU2 `direct` (crates/venues/src/kuru/mod.rs:1465).
6. The strategy process sends the signed transaction to the same endpoint with `eth_sendRawTransactionSync` (crates/venues/src/evm/sync_send.rs:292). The RPC node sends it to the chain.
7. The repository states that Monad charges `gas_limit * min(max_fee, base_fee + priority_fee)` (crates/venues/src/evm/fees.rs:7). With the two fees equal to P, the charge is the gas limit times P. If P is too high for the gas limit of the next action, the send fails and the venue stops; a lower P empties the balance in a small number of transactions.

**Impact.** The wallet loses its native gas balance as fees. The loss has the native balance of that wallet as its limit: each transaction has value 0 (crates/venues/src/evm/transport.rs:764), and trading funds, collateral, and keys are not reachable on this path. The attacker gets the funds only if the attacker produces the block or cooperates with the block producer; for other attackers the result is a loss for the operator with no gain. The gas total in the strategy status uses the receipt price from the same endpoint (crates/venues/src/evm/gas_spent.rs:19), so the endpoint can also hide the spend from the operator. After the loss the wallet cannot pay for cancels, but this is not an added capability, because the same endpoint can already drop cancel transactions. With `MAX_FEE_PER_GAS_WEI` alone, the endpoint can still make each transaction pay the full cap, because the priority fee is then equal to the capped price (crates/venues/src/evm/fees.rs:129).

**Evidence.**

- `crates/venues/src/evm/fees.rs:134`: `(None, None) => (gas_price(), gas_price()),` With no caps, the RPC gas price is the maximum fee and the priority fee.
- `crates/venues/src/evm/fees.rs:161`: `u64::try_from(wei).map_err(|_| EvmError::new(format!("gas price {wei} exceeds u64")))` The u64 range is the only limit on the reported price.
- `crates/venues/src/evm/fees.rs:153`: `Ok(wei) => cache.store(wei, Ordering::Relaxed),` Each new answer replaces the last value without a check, one time each second.
- `crates/venues/src/evm/transport.rs:749`: `let (max_fee_per_gas, max_priority_fee_per_gas) = self.fees.current();` The Crystal and Perpl send path signs with these values. crates/venues/src/kuru/mod.rs:1465 has the same line for KURU2 direct order entry.
- `crates/venues/src/evm/fees.rs:7`: `` //! Monad charges `gas_limit * min(max_fee, base_fee + priority_fee)`. Either `` The charge rule that makes a priority fee equal to the maximum fee pay the full maximum fee.
- `docs/operations/live-strategies.md:170`: `` - An on-chain strategy needs only `STRATEGY_PRIVATE_KEY` and `RPC_URL`; a `` The documented minimum setup has no fee cap. Lines 167 and 168 give the two cap variables as not required.

**Existing mitigations.** Two fixed caps make the code ignore the RPC gas price (crates/venues/src/evm/fees.rs:126). A priority fee cap alone keeps the tip fixed, and the charge then follows the real base fee of the chain (crates/venues/src/evm/fees.rs:133); the documented KURU2 `direct` example sets one (docs/venues/order-entry/kuru2.md:226). `FeeCaps::validate` refuses a maximum fee of 0 and a priority fee above the maximum fee. KURU2 uses Kuru Relay by default, and Perpl `forwarded` holds no key; these modes sign no transaction with these fees. Gas limits for Crystal and Perpl are constants and do not come from the RPC node. The documented `RPC_URL` example uses https (docs/quickstart.md:124). Gas spend goes to the strategy status only (crates/runtime/src/bin/algo_mm_bot/live.rs:1036); no limit reads it.

**Recommendation.** In `GasFees::current` (crates/venues/src/evm/fees.rs), do not use the RPC gas price as the priority fee: use a fixed built-in tip in the `(None, None)` and `(Some(max_fee), None)` branches, so that the charge follows the real base fee. Apply a built-in absolute ceiling to `gas_price()` and refuse to sign above it. Make `MAX_FEE_PER_GAS_WEI` mandatory for a live run in `OnchainSecrets::claim` and in the KURU2 direct path, or add `max_fee_per_gas_gwei` to the Crystal and Perpl venue config as KURU2 has. Add a gas budget for each run that sets `Stopped` mode, and calculate it from the gas limit times the signed maximum fee, not from receipt or balance data of the same endpoint. A check against the last accepted price is not sufficient alone, because the endpoint supplies the first value and can increase it in small steps. Refuse an `http` `RPC_URL` in `JsonRpc::new` unless the host is a loopback address. Add the cap to the minimum secrets in docs/operations/live-strategies.md and in the Crystal and Perpl order entry pages.

**Verification.** Five verifier verdicts on two members confirmed the path from the `eth_gasPrice` answer to the signed transaction and found no check that blocks it. Two verdicts gave high and three gave medium; this entry takes medium, because the loss has the native gas balance as its limit and the attacker gains only as a block producer. The verifiers removed the claim that Crystal native trading funds are in reach, limited the default exposure to Crystal and Perpl `direct`, and could not confirm from the repository that one transaction is always sufficient.

**Related entries.** [RSK-23](06-risk.md#rsk-23)

<a id="chn-08"></a>
### CHN-08 · Medium · One exchange transaction with an oversized request field stops each forwarded-mode Perpl venue

- Severity: Medium. Status: Verified. Category: denial-of-service.
- Components: Perpl order entry, forwarded mode: event decoder (crates/venues/src/perpl/events.rs); Perpl receipt reconcile (crates/venues/src/perpl/venue/reconcile.rs); Shared on-chain order entry worker (crates/venues/src/evm/live.rs)
- Locations: `crates/venues/src/perpl/events.rs:239`, `crates/venues/src/perpl/events.rs:237`, `crates/venues/src/perpl/abi.rs:197`, `crates/venues/src/perpl/venue/reconcile.rs:153`, `crates/venues/src/perpl/venue/reconcile.rs:200`, `crates/venues/src/perpl/venue.rs:252`, `crates/venues/src/perpl/rpc.rs:427`, `crates/venues/src/evm/live.rs:278`

A forwarded-mode Perpl venue reads the order request logs of all accounts, and it decodes each log before it compares the account. The decoder returns an error when a request field is larger than `u64` or `u128`, and the venue makes that error a fatal. The exchange writes the request log from the values of the caller before it validates them, so one transaction from a market participant stops each forwarded-mode strategy. The Perpl recorder saturates the same fields for this reason, but order entry does not.

**Attacker.** A market participant who can send one `execOrders` transaction to the Perpl exchange. No other position is necessary.

**Preconditions.** A strategy runs a Perpl venue with `order_entry` `forwarded`. This mode is not the default: `Direct` has `#[default]` (crates/config/src/lib.rs:727-728). The mode is documented and one config field enables it. The exchange contract is not in the repository. The repository shows a mined log with an oversized value only for `orderDescId` (crates/market_data/src/perpl/tests.rs:185-186). The other fields follow from the recorder comment.

**Attack path.**

1. The attacker sends `execOrders` from an account of the attacker. One request has an `orderDescId` of 2^64 or more. The call uses `uint256` for these fields (crates/venues/src/perpl/abi.rs:194).
2. The exchange writes the request log before it validates the request. The recorder code states this (crates/market_data/src/perpl/mod.rs:315).
3. A forwarded venue uses a log filter with every order event topic, which includes the requests of other accounts (crates/venues/src/perpl/rpc.rs:427, crates/venues/src/perpl/events.rs:198). The transport returns the transaction of the attacker as a receipt.
4. `apply` decodes each log before it reads the account (crates/venues/src/perpl/venue/reconcile.rs:153). The account check comes later (crates/venues/src/perpl/venue/reconcile.rs:200).
5. `decode` reads the request fields with `read_u64` and `read_u128` (crates/venues/src/perpl/events.rs:237-244). `read_u64` returns the error "Perpl ABI integer exceeds u64" (crates/venues/src/perpl/abi.rs:197).
6. `try_poll` stores the error in `health` (crates/venues/src/perpl/venue.rs:252). The worker calls `self.stop(fatal)` (crates/venues/src/evm/live.rs:278). The strategy gets a fatal and the venue sweeps its resting orders.
7. The attacker sends the transaction again after each restart.

**Impact.** Each transaction stops all forwarded-mode strategies on Perpl. The cost for the attacker is the gas of one transaction. Each strategy keeps its open perpetual position, with no quotes, until an operator starts it again. No funds move and no key leaks. Direct mode is not affected, because its filter has only maker fills and removals (crates/venues/src/perpl/events.rs:184-191).

**Evidence.**

- `crates/venues/src/perpl/events.rs:239`: `desc_id: u64_at(2)?,` The decoder reads the caller-chosen request fields strictly. Lines 237, 238, 240, 243, and 244 do the same for `perp_id`, `account_id`, `order_id`, `price`, and `lot`.
- `crates/venues/src/perpl/abi.rs:197`: `word_to_u64(word).ok_or_else(|| error("Perpl ABI integer exceeds u64"))` A value above `u64` is an error, not a saturated value.
- `crates/venues/src/perpl/venue/reconcile.rs:153`: `if let Some(event) = decode(log, cx.exchange)? {` The decode error of a log from any account leaves `apply` with `?`.
- `crates/venues/src/perpl/venue/reconcile.rs:200`: `if account_id != cx.account_id {` The account check occurs only after all logs of the receipt are decoded.
- `crates/venues/src/perpl/venue.rs:252`: `self.health = Some(e);` The error latches the venue as not healthy. `check_health` returns it and the worker stops the venue.
- `crates/market_data/src/perpl/mod.rs:315`: `/// verbatim: the exchange emits the request log before validating it, and` The recorder documents the premise. `caller_word_to_u64` at line 321 saturates the same fields, because a decode failure lets a caller stop recording with one transaction.

**Existing mitigations.** Order entry has no mitigation for this input. The recorder has the correction for the same data (crates/market_data/src/perpl/mod.rs:321-322). The sweep after the fatal cancels the resting orders (crates/venues/src/evm/live.rs:177-179). Forwarded mode is not the default, and the documentation says that the forwarded adapter has not yet traded live (docs/venues/order-entry/perpl.md:324-325).

**Recommendation.** In `decode` (crates/venues/src/perpl/events.rs:236-245), read the fields of `Kind::Request` and `Kind::RequestV2` with a saturating read, as `caller_word_to_u64` does in crates/market_data/src/perpl/mod.rs:321. Read `account_id` in the same tolerant manner, so that a request of another account still decodes and still ends the current scope in `apply` (crates/venues/src/perpl/venue/reconcile.rs:199). For a request of this account, let the comparison with the pending request refuse a saturated value. Do not make a decode failure of a log from another account a fatal. Add a test in crates/venues/src/perpl/tests/forwarded.rs with a request log from another account that has an `orderDescId` of 2^64.

**Verification.** Two verifiers examined the full path and both confirmed it at medium with no correction to the claim. They noted that forwarded mode is not the default, that the repository shows an oversized value on the chain only for `orderDescId`, and that the test line with a request log of another account is crates/venues/src/perpl/tests/forwarded.rs:139.

<a id="chn-09"></a>
### CHN-09 · Medium · The limit on consecutive poll failures cannot trip when polling reads run on the reader thread

- Severity: Medium. Status: Verified. Category: risk-control-bypass.
- Components: Shared on-chain order-entry worker (crates/venues/src/evm/live.rs); RpcTransport polling and its Reader (crates/venues/src/evm/transport.rs, crates/venues/src/evm/transport/reader.rs); Crystal and Perpl order entry, which use this worker
- Locations: `crates/venues/src/evm/live.rs:258`, `crates/venues/src/evm/live.rs:268`, `crates/venues/src/evm/transport.rs:817`, `crates/venues/src/evm/transport.rs:813`, `crates/venues/src/evm/transport/reader.rs:108`, `crates/venues/src/evm/live.rs:109`, `crates/venues/src/crystal/venue.rs:200`, `docs/venues/order-entry/crystal.md:121`

The on-chain order-entry worker stops the venue after 20 consecutive failed polls. The worker always starts the reader thread, and each poll that waits for an RPC answer returns success, which sets the failure count to 0. Each failed poll has a minimum of one waiting run before it, so the count goes 0, 1, 0, 1 and the stop never runs. A persistent poll error thus leaves a Crystal or Perpl strategy online with no fills and no acknowledgements from the venue, and its resting orders stay on the book.

**Attacker.** No attacker is necessary. A chain reorganization, a transaction with no receipt, or an RPC read fault starts the condition. A market participant who trades against the resting orders at old prices gets the benefit. A malicious RPC endpoint gets little more from this defect, because it can already hide logs with false answers.

**Preconditions.** A Crystal or Perpl strategy trades in live mode. A poll error occurs that does not go away and that does not set a transport fault. Examples are the error for a chain reorganization, the error for a pending transaction that has no receipt after the pending time limit, and the error for a late receipt behind the event cursor.

**Attack path.**

1. `spawn_live_venue` always starts the reader thread with `venue.read_off_thread()?` (crates/venues/src/evm/live.rs:109). Crystal and Perpl both start through this function (crates/venues/src/crystal/live.rs:25, crates/venues/src/perpl/live.rs:25).
2. The first read of each new poll has no answer. `Reader::read` sets `waiting` and returns `None` (crates/venues/src/evm/transport/reader.rs:108).
3. `RpcTransport::poll` sees `take_waiting()` and returns `Ok(Vec::new())` (crates/venues/src/evm/transport.rs:813, crates/venues/src/evm/transport.rs:817).
4. The venue passes this result (crates/venues/src/crystal/venue.rs:200). `Worker::poll` counts it as a good poll and sets `poll_failures` to 0 (crates/venues/src/evm/live.rs:258).
5. The answer arrives. The next run returns the real error, and `Worker::poll` sets `poll_failures` to 1 (crates/venues/src/evm/live.rs:262).
6. `Reader::finish` clears the answers (crates/venues/src/evm/transport/reader.rs:140). The next poll starts with a waiting run again.
7. The count never gets above 1. The comparison with `max_consecutive_poll_failures` (crates/venues/src/evm/live.rs:268) is never true for a limit of 2 or more. The default is 20 (crates/venues/src/evm/live.rs:50).
8. The persistent errors only return `Err` (crates/venues/src/evm/transport.rs:548, crates/venues/src/evm/transport.rs:564, crates/venues/src/evm/transport.rs:585). They set no transport fault, so `check_health` stays `Ok` (crates/venues/src/crystal/venue.rs:442).

**Impact.** The fail-stop does not operate. The venue reports no fatal error and the worker does not cancel the resting orders. While the error persists, polling returns no events, so the strategy gets no acceptance and no fill from that venue. Fills on resting orders do not get to the position or to the limits that use it, and orders stay on the book at old prices. The only sign is a repeated log line that says the poll failed 1 time in a row. The impact is bounded by the resting orders and their unseen fills until an operator stops the strategy.

**Evidence.**

- `crates/venues/src/evm/live.rs:258`: `self.poll_failures = 0;` Each `Ok` result of a poll resets the count. A waiting run also returns `Ok`.
- `crates/venues/src/evm/live.rs:268`: `if self.poll_failures >= self.settings.max_consecutive_poll_failures {` The stop needs the count to get to the limit. The count never gets above 1.
- `crates/venues/src/evm/transport.rs:817`: `return Ok(Vec::new());` A poll run that waits for an RPC answer returns success with no receipts.
- `crates/venues/src/evm/transport/reader.rs:108`: `self.waiting = true;` A read with no answer marks the run as waiting. This occurs for the first read of each new poll.
- `crates/venues/src/evm/live.rs:109`: `venue.read_off_thread()?;` The live worker always starts the reader thread, so the waiting run is always there in production.
- `docs/venues/order-entry/crystal.md:121`: `- **A failed poll is retried**; 20 consecutive failures stop the order-entry` The documentation promises the stop that the code cannot do.

**Existing mitigations.** A transport fault still stops the venue through `check_health` (crates/venues/src/evm/live.rs:277). A refused send sets such a fault, so an endpoint that fails all requests is usually caught when it also receives the sends. A reconcile error also stops the venue (crates/venues/src/crystal/venue.rs:219). A stopped reader thread fails the poll with no waiting run (crates/venues/src/evm/transport/reader.rs:120). The test of the limit uses a mock transport with no reader (crates/venues/src/crystal/live/tests.rs:165), so it does not show the defect.

**Recommendation.** In `RpcTransport::poll` (crates/venues/src/evm/transport.rs:808), report the waiting state apart from a completed poll, for example with a separate result variant. In `Worker::poll` (crates/venues/src/evm/live.rs:254), set `poll_failures` to 0 only when a poll completes. Add a time limit to `LiveSettings`: call `self.stop` when no poll completes in a set number of seconds. Add a worker test that uses the real `RpcTransport` with `read_off_thread` and an endpoint whose read always fails.

**Verification.** Two verifiers examined one member, traced each step in the code, and confirmed it at medium with high confidence. The second member has no verdict, but it describes the same defect and the code supports it. The verifiers corrected two points: an endpoint that does not answer reads is a weak example when sends use the same endpoint, and a malicious RPC endpoint gets little from this defect, so the primary case is a fault with no attacker.

**Related entries.** [CHN-23](#chn-23), [CHN-25](#chn-25)

<a id="chn-10"></a>
### CHN-10 · Medium · The strategy process drops a KURU2 maker fill that is lost, late, or matches no order, and does not reconcile the position with the account

- Severity: Medium. Status: Verified. Category: trust-in-external-data.
- Components: KURU2 passive fill derivation (crates/runtime/src/lib.rs); KuruLiveSafetyVenue::hold_fills (crates/runtime/src/bin/algo_mm_bot/kuru_live.rs); MultiLiveVenue::on_market_data_packet (crates/runtime/src/bin/algo_mm_bot/multi_venue.rs); Order manager retention (crates/execution/src/manager.rs); On-chain recorder live publish (crates/market_data/src/onchain/engine.rs)
- Locations: `crates/runtime/src/lib.rs:160`, `crates/runtime/src/bin/algo_mm_bot/kuru_live.rs:177`, `crates/runtime/src/bin/algo_mm_bot/multi_venue.rs:405`, `crates/runtime/src/lib.rs:218`, `crates/execution/src/manager.rs:21`, `crates/runtime/src/bin/algo_mm_bot.rs:1752`, `crates/market_data/src/onchain/engine.rs:657`, `docs/architecture/prod-strategy-architecture.md:310`

KURU2 maker fills come only from trade updates on the live stream, which Core NATS delivers on a best-effort basis with no redelivery. A fill in a lost envelope, a fill in a block that a restarted recorder does not publish, and a fill that matches no order in the order manager do not reach the position. An unmatched fill of the account is dropped with one stderr line, and the strategy continues. No code compares the position with the account after startup, so the position, the position limits, and the PnL use a wrong number until the next start.

**Attacker.** The primary cause is a fault with no attacker: a Core NATS drop, a recorder restart, or a recorder stall. A market participant who trades against an order of the account gets the benefit of the wrong position. A local user or a compromised service account that can flood the NATS server on the host can cause the loss, but that party can also publish forged trade updates, which is a stronger attack.

**Preconditions.** The Strategy trades KURU2. A trade partly fills a resting order of the strategy. The envelope with that trade is lost, or the recorder restarts during the block of the trade, or the trade arrives after the order manager removes the order, or the order manager has no open or `Canceled` order with that venue order ID.

**Attack path.**

1. A KURU2 order of the strategy rests. A market participant partly fills it on the chain.
2. Lost envelope: Core NATS drops the envelope with the trade. `FeedSequences::observe` reports the gap, the strategy process cancels its open orders, and the feed is held for 10 s (crates/runtime/src/bin/algo_mm_bot.rs:1533, crates/runtime/src/bin/algo_mm_bot.rs:1752). The cancel receipt gives `CancelAccepted` with no remaining quantity (crates/venues/src/kuru/v2/receipt.rs:166). The order is `Canceled` with no fill, and no source sends the trade again.
3. Recorder restart: the on-chain recorder does not publish catch-up blocks on the live stream (crates/market_data/src/onchain/engine.rs:657). A publisher session change with no missing sequence does not hold the feed (crates/runtime/src/bin/algo_mm_bot.rs:1727). A partial fill in a block of the restart interval never arrives, and no gap is reported.
4. Late trade: the recorder stalls and continues in the same run. After the feed silence limit the strategy process cancels all orders, and the order manager removes each canceled order after 120 s (crates/execution/src/manager.rs:21). The recorder then publishes the old trade, and `kuru2_fill_order` finds no order (crates/runtime/src/lib.rs:160).
5. `kuru2_unmatched_own_fills` returns the fill and `hold_fills` holds it (crates/runtime/src/bin/algo_mm_bot/multi_venue.rs:405). `hold_fills` drops it when a later packet has a fill of the account and the fill is older than 30 s. The only record is one `eprintln!` line (crates/runtime/src/bin/algo_mm_bot/kuru_live.rs:181).
6. The strategy continues to quote with a position that does not include the fill.

**Impact.** The position, the position limits, the skew, the PnL, and the drawdown use a wrong number until the next start. The account has an exposure that the strategy does not know. Each event is limited to the remaining quantity of one order, but events can add. The lost-envelope path writes an error line for the gap in the strategy log; the wrong position itself has no error. Startup reads the base balance of the account, so a restart corrects the drift.

**Evidence.**

- `docs/architecture/prod-strategy-architecture.md:310`: `- There is no separate fill polling. The live stream follows finalized blocks,` The live stream is the only source of KURU2 maker fills.
- `crates/runtime/src/lib.rs:162`: `.or_else(|| named().find(|order| order.status == OrderStatus::Canceled))` A fill matches only an open or `Canceled` order that the order manager still holds. An `Expired` order does not match, although the order manager accepts a fill for it (crates/execution/src/transitions.rs:143).
- `crates/runtime/src/bin/algo_mm_bot/kuru_live.rs:182`: `"KURU2 dropping fill {} of our order {}: no acceptance named it within {}s",` An unmatched fill of the account is dropped with a stderr line. No strategy log entry and no stop follow.
- `crates/execution/src/manager.rs:21`: `pub const PRUNED_ORDER_RETENTION_NS: Timestamp = 120 * 1_000_000_000;` A canceled order leaves the order manager after 120 s; a later fill for it matches no order.
- `crates/runtime/src/bin/algo_mm_bot.rs:1636`: `/// envelope, so a jump means Core NATS dropped something: best effort, with no` The comment continues with 'redelivery' on line 1637: a lost envelope is not sent again.
- `crates/market_data/src/onchain/engine.rs:657`: `if self.live && !output.live.is_empty() {` Only a block that goes out live is published; a catch-up block after a restart is not.

**Existing mitigations.** For a full fill, a cancel that the venue rejects as already filled puts the order in `PendingFill`, and after 60 s without the fill the strategy process starts a graceful shutdown (crates/runtime/src/bin/algo_mm_bot/live.rs:490). This does not cover a partial fill. A fill for a canceled order counts while the order manager holds the order (crates/execution/src/transitions.rs:222). A held fill is applied when a later acceptance names its order (crates/runtime/src/bin/algo_mm_bot/kuru_live.rs:196). Startup reads the position from the account (crates/runtime/src/venue_position.rs:35). The documented NATS server listens on the loopback address only (docs/operations/nats-server.md:3). The wallet telemetry shows the account balances to the operator, but the strategy does not compare them.

**Recommendation.** Change `hold_fills` (crates/runtime/src/bin/algo_mm_bot/kuru_live.rs:177) to return each fill that passes `KURU2_HELD_FILL_NS`, and make that a fatal error with a strategy log entry, as AGENTS.md:225 requires for a fill that no order explains. Run the age check on each loop pass, not only when a later packet has a fill of the account. Let `kuru2_fill_order` (crates/runtime/src/lib.rs:160) also match an `Expired` order. Compare the KURU2 position with the account base balance at regular intervals, after each feed gap, and after each publisher session change, with the same read that startup uses, and stop on a difference. After a gap or a session change, read the trades of the account for the lost blocks from the chain.

**Verification.** Two verifiers examined the lost and late fill paths and confirmed them at medium. They corrected the attacker to a fault with no attacker as the primary case, added the recorder restart path, and added that `hold_fills` runs only when a later packet has a fill of the account and that the gap itself is logged. The two other members have no verdict; the writer of this entry confirmed their statements about the dropped unmatched fill and the `Expired` status in the code, and removed the claim that no later step corrects the drift.

**Related entries.** [CHN-02](#chn-02), [CHN-39](#chn-39), [REC-01](07-recorders.md#rec-01), [REC-20](07-recorders.md#rec-20)

<a id="chn-11"></a>
### CHN-11 · Medium · Crystal fill accounting compares f64 quantities with no tolerance, so a fill that is valid in raw units can stop the venue

- Severity: Medium. Status: Verified. Category: denial-of-service.
- Components: Crystal order entry reconcile (crates/venues/src/crystal/venue/reconcile.rs); Crystal unit conversion (crates/venues/src/crystal/abi.rs); EVM order entry worker (crates/venues/src/evm/live.rs)
- Locations: `crates/venues/src/crystal/venue/reconcile.rs:196`, `crates/venues/src/crystal/venue/reconcile.rs:189`, `crates/venues/src/crystal/venue/reconcile.rs:233`, `crates/venues/src/crystal/venue/reconcile.rs:268`, `crates/venues/src/crystal/abi.rs:111`, `crates/venues/src/crystal/venue.rs:343`, `crates/venues/src/crystal/venue.rs:219`, `crates/venues/src/evm/live.rs:277`

The Crystal adapter checks each fill with exact integers and then checks it again with f64 quantities and no tolerance. The conversion from raw base units to f64 does not round-trip, so a fill that is correct in raw units can be larger than the f64 remainder by one unit in the last place. The adapter then returns a fatal error and the venue worker stops. An IOC order with a quantity that does not round-trip causes this with no attacker, and a taker can probably cause it on a resting sell order with the fill sizes that the taker selects.

**Attacker.** A market participant who buys from a resting sell order of the strategy on Crystal. The IOC case needs no attacker.

**Preconditions.** Taker path: the strategy rests a sell order on a market whose base token has 18 decimals. The venue contract lets a taker leave a remainder smaller than the f64 error of the order size (approximately 1e5 raw units for a quantity of 1000). The repository does not contain the contract source, so this rule is probable and not proven. The taker must first take the orders ahead of the target order at that price. IOC path: the strategy sends an IOC order with a quantity for which the f64 conversion of the raw size is not equal to the quantity, and one Trade log reports the complete fill.

**Attack path.**

1. The strategy rests a sell order of quantity Q. The adapter stores the raw size as an integer and the remainder as the f64 request quantity (crates/venues/src/crystal/venue.rs:342, crates/venues/src/crystal/venue.rs:343).
2. The taker buys the order in parts. Each Fill log passes the exact integer checks (crates/venues/src/crystal/venue/reconcile.rs:179).
3. For each fill that leaves a remainder, the adapter computes the fill quantity as an f64 from the raw paid amount and subtracts it from the f64 remainder (crates/venues/src/crystal/venue/reconcile.rs:189, crates/venues/src/crystal/venue/reconcile.rs:199).
4. The taker selects the amounts so that the last partial fill leaves a very small raw remainder. For Q = 1000 with 18 decimals, six fills of 142857142857142857142 raw units and one fill of 142857142857142857147 raw units give a seventh quantity of 142.85714285714286, which is larger than the f64 remainder of 142.8571428571427. For Q = 619.886004, one fill of all but 1 raw unit is sufficient, because the f64 quantity is 619.8860040000001.
5. The adapter returns the error for a fill that exceeds the remaining quantity (crates/venues/src/crystal/venue/reconcile.rs:196) and stores it as the venue health (crates/venues/src/crystal/venue.rs:219).
6. The worker reads the health, latches the fatal error, and sweeps the resting orders (crates/venues/src/evm/live.rs:277, crates/venues/src/evm/live.rs:179). The strategy sends this venue no more orders.
7. Variant: a first fill of all but 1 raw unit can report the full f64 quantity and set the f64 remainder to 0.0 while the order stays live. A later fill of the last raw unit then fails at the integer check (crates/venues/src/crystal/venue/reconcile.rs:181) or at the f64 check (crates/venues/src/crystal/venue/reconcile.rs:196), if the contract emits such a fill.
8. Proven case with no attacker: for a complete IOC fill, the f64 quantity can be one unit in the last place above the request quantity, and the adapter returns the IOC overfill error (crates/venues/src/crystal/venue/reconcile.rs:233). It can also be one unit below, and the adapter then emits Expired after the complete fill (crates/venues/src/crystal/venue/reconcile.rs:268), which the order manager refuses for a filled order (crates/execution/src/transitions.rs:269).

**Impact.** A Crystal venue worker stops with a fatal error on a fill that is valid on chain. The strategy stops trading on that venue until an operator restarts it, because the documented service unit has Restart=no (docs/operations/users-and-permissions.md:89). The sweep cancels the resting orders, and a restart reads the spot position from the account balance (docs/operations/live-strategies.md:348), so no fill stays lost. The loss is trading time and operator work. If the venue rule holds, a taker can repeat the attack after each restart for the cost of a small purchase and gas. In a standard-library model, a complete IOC fill gives one of the two failure results for approximately 19 to 25 percent of quantities with up to 6 decimals.

**Evidence.**

- `crates/venues/src/crystal/venue/reconcile.rs:196`: `if quantity <= 0.0 || quantity > order.remaining {` The f64 comparison has no tolerance. The error on the next line is fatal for the venue.
- `crates/venues/src/crystal/venue/reconcile.rs:189`: `params.base(paid)` For a sell order with a remainder, the fill quantity is an f64 conversion of the raw paid amount.
- `crates/venues/src/crystal/abi.rs:111`: `raw as f64 / 10f64.powi(self.base_decimals as i32)` The conversion from raw base units to f64 does not round-trip for many quantities.
- `crates/venues/src/crystal/venue/reconcile.rs:233`: `if quantity > order.remaining {` The IOC overfill check uses the same f64 comparison with no tolerance.
- `crates/venues/src/crystal/venue/reconcile.rs:268`: `if order.remaining > 0.0 {` A complete IOC fill that converts to one unit in the last place below the quantity leaves a positive f64 remainder, and the adapter emits Expired.
- `crates/venues/src/crystal/venue.rs:219`: `self.health = Some(e);` A reconcile error becomes the venue health. The worker then stops the venue (crates/venues/src/evm/live.rs:277).

**Existing mitigations.** The integer checks on the raw size, the paid amount, and the remainder are exact (crates/venues/src/crystal/venue/reconcile.rs:179). The order manager accepts a fill inside a relative slack (crates/execution/src/transitions.rs:117, used at crates/execution/src/transitions.rs:163), but the adapter fails before it emits the event. After the fatal error, the worker sweeps the resting orders (crates/venues/src/evm/live.rs:179), and production wires the sweep (crates/venues/src/crystal/mod.rs:61). The exposure of the taker path is limited to sell orders with an 18-decimal base token: for a buy order the raw size is in 6-decimal quote units, and 1 raw unit is much larger than the f64 error.

**Recommendation.** In `apply` in crates/venues/src/crystal/venue/reconcile.rs, decide the validity of a fill only with the integer fields (`raw_size`, `paid`, `remaining`). Derive the reported f64 quantity from the integers and limit it to `order.remaining` in place of the error at line 196. For an IOC order, keep the raw base size in `Order`, subtract the raw `base` amount of each Trade log, apply the overfill check at line 233 to the integers, and emit `Expired` at line 268 only when the raw remainder is not zero. Add tests in crates/venues/src/crystal/tests.rs for sell-side partial fills that leave 1 raw unit and for IOC quantities that do not round-trip.

**Verification.** Two verifiers examined the weakness, and each confirmed the code path, both arithmetic examples, and the medium severity. They corrected the entry as follows: the taker path depends on a venue contract rule that the repository does not show, the exposure is on the sell side with an 18-decimal base token only, a repeat needs an operator restart, and the IOC defect is the proven case. The writer of this entry reproduced both examples and the IOC rate with a standard-library model. The verifiers did not trace the strategy code after the worker stops, and the repository does not show how many Trade logs the venue emits for one IOC.

<a id="chn-12"></a>
### CHN-12 · Medium · RPC, Kuru Relay, and venue REST clients read response bodies with no size limit, and gzip bodies expand automatically

- Severity: Medium. Status: Verified. Category: denial-of-service.
- Components: JSON-RPC client (crates/venues/src/evm/rpc.rs); Kuru Relay client (crates/venues/src/kuru/v2/relay.rs); Balance reader (crates/venues/src/wallet_balances.rs); Venue REST clients (crates/venues/src/live_session.rs, crates/venues/src/lighter/live/rest.rs); Recorder RPC client (crates/market_data/src/evm_rpc.rs); Strategy unit template (docs/operations/users-and-permissions.md)
- Locations: `crates/venues/src/evm/rpc.rs:85`, `Cargo.toml:68`, `crates/venues/src/kuru/v2/relay.rs:292`, `crates/venues/src/wallet_balances.rs:98`, `crates/venues/src/evm/rpc.rs:93`, `crates/venues/src/kuru/v2/relay.rs:303`, `crates/venues/src/live_session.rs:194`, `docs/operations/users-and-permissions.md:89`

Each HTTP client of the strategy process reads the full response body into memory and no code checks the length. The workspace enables the reqwest `gzip` feature and no client disables it, so a small gzip body can expand to a very large body. A malicious RPC endpoint, Kuru Relay, or venue REST API can thus make the strategy process use all available memory, and the kernel can then stop the process with no graceful shutdown. The error paths also copy remote text into errors and logs with no length limit.

**Attacker.** A malicious or compromised RPC endpoint, Kuru Relay, or venue REST API that the strategy process or a recorder calls in normal operation. An attacker on the network path is possible only when the operator sets an `http` URL.

**Preconditions.** The strategy process sends a request to the endpoint in normal operation. The poll reads are always a target. The gas price refresh each second is a target only when a fee cap is not set, which is the default (crates/venues/src/evm/fees.rs:104). The network-path case needs an `http` value in `RPC_URL` or `KURU_RELAY_URL`, which is a non-default operator choice. The memory exhaustion inside the request timeout is probable but not measured. It depends on the link speed and the host memory.

**Attack path.**

1. The strategy process sends a JSON-RPC request through `post_json_rpc`, for example a poll read or the gas price refresh (crates/venues/src/evm/fees.rs:146).
2. The endpoint answers with a very large body, or with a small body that has `Content-Encoding: gzip` and expands to many gigabytes. The reqwest `gzip` feature is on (Cargo.toml:68) and the client builder sets only a timeout (crates/venues/src/evm/rpc.rs:123), so the client expands the body automatically.
3. `post_json_rpc` calls `response.text()` and holds the full body in memory (crates/venues/src/evm/rpc.rs:85). The error paths then copy the body into the error text (crates/venues/src/evm/rpc.rs:93, crates/venues/src/evm/rpc.rs:98).
4. The timeouts limit the time of the transfer, not the size. The process memory grows until the kernel stops the process.
5. The documented strategy unit has `Restart=no` and no `MemoryMax` line (docs/operations/users-and-permissions.md:89), so the process does not start again and the host has no limit for its memory.
6. The same pattern is in `RelayClient::post` (crates/venues/src/kuru/v2/relay.rs:292), in `BalanceReader::read` (crates/venues/src/wallet_balances.rs:98, 117, 139), in `post_json` (crates/venues/src/live_session.rs:194), in the Lighter REST client (crates/venues/src/lighter/live/rest.rs:59), and in the recorder RPC client (crates/market_data/src/evm_rpc.rs:201).

**Impact.** The strategy process can stop by SIGKILL with no graceful shutdown. The shutdown cancels do not run, so a multi-venue strategy sends no cancel to its other venues, and the orders rest on the book until an operator starts the strategy again. A malicious RPC endpoint or Kuru Relay can already hold or drop the requests of its own venue, so the added impact is the hard stop of the full process and the memory pressure on the host. Recorders and other strategy processes on the same host can fail, but this is not certain, because the kernel usually stops the process with the largest memory use. A second effect: the `message` string of a Kuru Relay refusal goes into `RelayError` and to the logs with no length limit and no filter for control characters (crates/venues/src/kuru/v2/relay.rs:303). The unexpected-reply text at crates/venues/src/kuru/v2/relay.rs:272 formats a JSON value, which escapes control characters, so only its length is unlimited.

**Evidence.**

- `Cargo.toml:68`: `reqwest = { version = "0.12", default-features = false, features = ["blocking", "gzip", "json", "rustls-tls"] }` The workspace enables automatic gzip expansion for each reqwest client.
- `crates/venues/src/evm/rpc.rs:85`: `let body = response.text().map_err(|e| {` The JSON-RPC client reads the full body. No code checks the length.
- `crates/venues/src/kuru/v2/relay.rs:292`: `let text = response` `RelayClient::post` reads the full body with `.text()` on the next line. The client builder at lines 164-167 sets only a timeout and a keepalive.
- `crates/venues/src/kuru/v2/relay.rs:303`: `message: value["message"]` The remote `message` string goes into the error with no length limit. Only the non-JSON fallback is cut to 200 characters (line 305).
- `crates/venues/src/wallet_balances.rs:98`: `.and_then(reqwest::blocking::Response::json)` The balance reader parses a body of any size. The same call is at lines 117 and 139.
- `docs/operations/users-and-permissions.md:89`: `Restart=no` The strategy unit template (lines 72-95) has no restart and no `MemoryMax` line.

**Existing mitigations.** Each client has a time limit: 20 s for transport reads (crates/venues/src/evm/transport.rs:36), 10 s for sync sends (crates/venues/src/evm/sync_send.rs:34), 5 s for the Kuru Relay (crates/venues/src/kuru/v2/relay.rs:22), and 5 s for balance reads (crates/venues/src/wallet_balances.rs:89). The KURU2 transaction client passes no timeout (crates/venues/src/kuru/mod.rs:1373), so only the library default applies there. TLS protects the path when the URL uses https, and the default Kuru Relay URLs use https (crates/venues/src/kuru/v2/relay.rs:20). A non-JSON Kuru Relay error body is cut to 200 characters (crates/venues/src/kuru/v2/relay.rs:305). The Live Viewer escapes log text (crates/live_viewer/src/ui/viewer.js:1250). The Live Viewer unit already has a memory limit (src/algo_trading/deployment/services.py:458), but the strategy unit does not.

**Recommendation.** In `post_json_rpc` (crates/venues/src/evm/rpc.rs), `RelayClient::post` (crates/venues/src/kuru/v2/relay.rs), `BalanceReader::read` (crates/venues/src/wallet_balances.rs), `post_json` (crates/venues/src/live_session.rs), the Lighter REST client, and `post_once` (crates/market_data/src/evm_rpc.rs), read the body through a reader with a byte limit and stop at the limit. Examples: 8 MiB for JSON-RPC, 1 MiB for venue REST, 64 KiB for the Kuru Relay. Call `.gzip(false)` on each client builder, or remove the `gzip` feature at Cargo.toml:68, or count the expanded bytes. Cut the body to a short length in the error text at crates/venues/src/evm/rpc.rs:93 and crates/venues/src/evm/rpc.rs:98. Cut the Kuru Relay `message` string with `truncate` and remove control characters before it goes to an error or a log. Add a `MemoryMax` line to the strategy unit template in docs/operations/users-and-permissions.md, as src/algo_trading/deployment/services.py:458 does for the Live Viewer unit.

**Verification.** Two verifiers examined the JSON-RPC and balance reader paths and confirmed them at medium, and one verifier examined the Kuru Relay path and confirmed it at low; no verifier examined the report that adds the venue REST and recorder clients, but the writer of this entry read those lines and the code supports them. The verifiers corrected the impact (the added effect is a hard stop with no cancels to the other venues, and the failure of other processes is possible, not certain), limited the control-character claim to the `message` path, and noted that no verifier measured the memory exhaustion inside the timeouts. One verifier put the severity at the low end of medium.

**Related entries.** [CHN-18](#chn-18), [REC-21](07-recorders.md#rec-21)

<a id="chn-13"></a>
### CHN-13 · Medium · The KURU2 Relay adapter reads a failed copy of an intent (NonceTooLow) as a final reject, because it does not bind the Relay transaction hash to the signed intent

- Severity: Medium. Status: Verified. Category: trust-in-external-data.
- Components: KURU2 Relay order entry (crates/venues/src/kuru/v2/receipt.rs, relay.rs, relay_send.rs); KURU2 revert classification (crates/venues/src/kuru/revert.rs); KURU2 held maker fills (crates/runtime/src/bin/algo_mm_bot/kuru_live.rs)
- Locations: `crates/venues/src/kuru/v2/receipt.rs:327`, `crates/venues/src/kuru/revert.rs:165`, `crates/venues/src/kuru/v2/relay.rs:270`, `crates/venues/src/kuru/v2/relay.rs:307`, `crates/venues/src/kuru/v2/relay_send.rs:204`, `crates/venues/src/kuru/v2/lost_intent.rs:161`, `crates/runtime/src/bin/algo_mm_bot/kuru_live.rs:179`, `docs/architecture/kuru-relay.md:253`

The receipt worker polls the transaction hash that the Relay returns, and `events_from_receipt` rejects each leg of the call when that transaction has an intent failure. When two transactions carry the same signed intent, the second fails with `NonceTooLow()`. If the Relay reports the second hash, the strategy reads orders that rest, cancels that ran, or an IOC that filled as rejected. Only `StaleAuthorizationEpoch()` makes a fatal, so the strategy continues with a wrong order state and a wrong position.

**Attacker.** A malicious, compromised, or faulty Kuru Relay. A Relay that broadcasts one intent two times has this effect. A faulty Relay that marks a refusal `retryable` after it scheduled a broadcast has the same effect, because the worker then sends the same signed intent again.

**Preconditions.** The KURU2 venue uses `order_entry` `relay`, which is the default (crates/config/src/lib.rs:212). Two transactions carry the same signed intent. The Relay reports the hash of the copy that lands second.

**Attack path.**

1. The worker signs an intent and posts it to the Relay (crates/venues/src/kuru/v2/relay_send.rs:191).
2. The Relay broadcasts the intent in two transactions. As an alternative, the Relay answers a refusal with `retryable` true (crates/venues/src/kuru/v2/relay.rs:307), and the worker sends the same signed payload again, a maximum of `MAX_RETRIES` times (crates/venues/src/kuru/v2/relay_send.rs:204).
3. The first transaction runs. Its orders rest, its cancels run, or its IOC fills. The second transaction fails with `NonceTooLow()`.
4. The Relay answers `BROADCAST` with the hash of the second transaction (crates/venues/src/kuru/v2/relay.rs:270). The receipt worker polls only that hash (crates/venues/src/kuru/v2/relay_send.rs:353).
5. `events_from_receipt` settles the slots of the call and returns a `Reverted` reject for each leg (crates/venues/src/kuru/v2/receipt.rs:304-329).
6. `stale_authorization` finds no `StaleAuthorizationEpoch()` text, so no fatal occurs (crates/venues/src/kuru/revert.rs:165). The strategy continues. The slot map shows the slots as free, and the orders of the first transaction rest with no venue order ID in the strategy.

**Impact.** Orders rest that the strategy does not know. The bot holds the maker fills of such an order and drops them after 30 s (crates/runtime/src/bin/algo_mm_bot/kuru_live.rs:179), so the position drifts with no fatal. For an IOC, the adapter reads taker fills only from the receipt, and the held-fill path takes only maker fills (crates/runtime/src/lib.rs:228). Thus the strategy loses the taker fill immediately, and an actor that sends the IOC again increases the drift. A cancel that ran reads as rolled back. The next cancel of that order reads `OrderAlreadyFilled` (crates/venues/src/kuru/v2/receipt.rs:171), and the strategy requests a shutdown after 60 s (crates/runtime/src/bin/algo_mm_bot/live.rs:490). The drift is bounded by the size of the affected calls.

**Evidence.**

- `crates/venues/src/kuru/v2/receipt.rs:327`: `.map(|leg| rolled_back(leg, RejectReason::Reverted(reason.clone())))` Each leg of a call with an intent failure becomes a final reject. No check finds out if a different transaction ran the same intent.
- `crates/venues/src/kuru/revert.rs:165`: `reason.message().ends_with("StaleAuthorizationEpoch()")` This is the only intent failure that makes a fatal.
- `crates/venues/src/kuru/revert.rs:321`: `assert!(stale_authorization(&[other], "0xaa").is_none());` The unit test asserts that `NonceTooLow()` is not fatal (`other` is built at line 320 with `NonceTooLow()`).
- `crates/venues/src/kuru/v2/relay.rs:270`: `(Some("BROADCAST"), Some(tx_hash)) => Ok(Submitted::Broadcast { tx_hash }),` The adapter takes the transaction hash from the reply of the Relay with no check against the signed intent.
- `crates/venues/src/kuru/v2/relay_send.rs:204`: `if !error.retryable || retries >= MAX_RETRIES || expired {` The worker sends the same signed payload again when the Relay says `retryable` (the flag comes from the reply at crates/venues/src/kuru/v2/relay.rs:307).
- `docs/architecture/kuru-relay.md:253`: `` Whichever lands second fails with `NonceTooLow`, and if that is the one `` The documentation states the hazard. Line 254 continues: "being polled, an order that rests reads as rejected."

**Existing mitigations.** The worker does not resend after a timeout or a connection that fails after it was set up (crates/venues/src/kuru/v2/relay.rs:88-99). Each trading key keeps one intent in flight (crates/venues/src/kuru/v2/relay_send.rs:390-392). A `Reverted` reject is an unexpected reject (crates/execution/src/reject.rs:92), and the submit reject policy stops the strategy at 6 rejects in 10 s or 25 in a row (crates/strategy/src/submit_reject_policy.rs:52, 74-76). The next placement in the freed slot replaces the unknown order, because each op binds `ANY_ORDER_ID` (crates/venues/src/kuru/v2/intent.rs:136). Thus the exposure time of a resting order is usually short. These mitigations limit the impact. They do not block the path.

**Recommendation.** Before `events_from_receipt` reads a receipt, find the wallet log that has the nonce and the `clientOrderId` of the signed intent in that receipt, as `intent_log_tx` does in crates/venues/src/kuru/v2/lost_intent.rs:159-165. If the log is absent, or if the intent failure is `NonceTooLow()`, do not reject the legs. Settle the call from the chain as `lost_intent.rs` does, and answer from the receipt of the transaction that ran the intent. Make a fatal when the read cannot tell, next to the `revert::stale_authorization` call in the receipt poll worker (crates/venues/src/kuru/mod.rs:1114). Apply the same rule to IOC intents. After a resend that follows a `retryable` refusal, confirm from the chain that only one copy ran.

**Verification.** Two verifiers examined the weakness, and both confirmed it at medium with changes. They made the missing binding between the Relay hash and the signed intent the root cause, added the lost taker fill of an IOC, and limited the exposure time by the slot reuse. They removed the attacker who copies a signed intent from a pending transaction, because the trading wallet contract is not in the repository.

**Related entries.** [CHN-04](#chn-04)

<a id="chn-14"></a>
### CHN-14 · Medium · The on-chain order entry transport accepts an empty eth_getLogs answer for a block behind the head, so a venue can lose order events with no error

- Severity: Medium. Status: Verified. Category: trust-in-external-data.
- Components: Shared on-chain transport (crates/venues/src/evm/transport.rs); Perpl order entry, forwarded and direct mode (crates/venues/src/perpl/venue/forwarding.rs, reconcile.rs); Crystal order entry (crates/venues/src/crystal/rpc.rs)
- Locations: `crates/venues/src/evm/transport.rs:650`, `crates/venues/src/evm/transport.rs:642`, `crates/venues/src/evm/transport.rs:589`, `crates/venues/src/evm/transport.rs:637`, `crates/venues/src/perpl/venue/forwarding.rs:370`, `crates/venues/src/perpl/venue/forwarding.rs:378`, `crates/venues/src/perpl/venue/reconcile.rs:367`, `crates/market_data/src/onchain/proposed_logs.rs:3`

`poll_once` reads the head, each block header, and the logs of each block in separate RPC requests, which a load balancer can send to different nodes. A node answers an empty list for a block hash that it does not have. The transport refuses an empty answer only for the head block, or when a receipt of this account has a matching log. For each other block it accepts the empty answer and moves its cursor, so the events of that block are lost. A forwarded-mode Perpl venue has no receipts of its own and no second check, so it rejects a request whose order rests on the book.

**Attacker.** An RPC provider whose load-balanced nodes do not agree. No malice is necessary. A malicious RPC node gets no new capability from this weakness, because the transport does not authenticate logs.

**Preconditions.** `RPC_URL` points to a set of nodes behind a load balancer. The quick start points it to a public endpoint (docs/quickstart.md:124). The node that answers `eth_getLogs` does not have a block that is one or more blocks behind the head that a different node reported. The account has no receipt with a matching log in that block. The strongest path needs Perpl `order_entry` `forwarded`, which is not the default (crates/config/src/lib.rs:727-728). The repository measures the empty answer only for proposed blocks. It has no measurement for blocks behind the head.

**Attack path.**

1. `poll_once` reads the head with `eth_blockNumber` (crates/venues/src/evm/transport.rs:589).
2. For a block below the head, a node that has the block answers the header request. A node that does not have the block answers `eth_getLogs` by block hash with an empty list (crates/venues/src/evm/transport.rs:635-638).
3. The guard refuses an empty answer only when the block is the head or when a receipt of this account has a matching log (crates/venues/src/evm/transport.rs:650). A forwarded venue sends no transaction, so it has no receipts. The transport records the block as loaded with no events and moves `next_block` (crates/venues/src/evm/transport.rs:702, 719).
4. The block had the request log and the placement log of a forwarded request. The request stays pending. When `loaded_through` reaches its last block, `settle_forwarded` removes it and reports `RejectReason::NotSent` (crates/venues/src/perpl/venue/forwarding.rs:370-386).
5. The order rests on the book. The strategy received a reject and places a second order.
6. A later maker fill of the first order stops the venue with "Perpl fill of an order this venue does not hold" (crates/venues/src/perpl/venue/reconcile.rs:367). The strategy does not count that fill. The stop starts the sweep of the resting orders, and the next startup reads the position from the account.

**Impact.** In forwarded mode, an order rests that no strategy manages, with a size that the order size limit bounds. Its fill is not counted, and the position is wrong until the venue stops or restarts. If no fill occurs, the order stays on the book until the next startup cancels it. A missed block can also hold a cancel or change request, which the venue then rejects as not sent although it ran. In forwarded mode and in direct mode, a maker fill or a removal of a tracked resting order in the missed block is lost with no error, and the position drifts. In direct mode a later reuse of the order number can stop the venue (crates/venues/src/perpl/venue/reconcile.rs:277-280), but that check depends on chance. Crystal order entry reads its order events through the same transport (crates/venues/src/crystal/rpc.rs:121), so a fill by another user in such a block can be lost in the same manner.

**Evidence.**

- `crates/venues/src/evm/transport.rs:650`: `if logs.is_empty() && (block >= head || ours_logged) {` The only guard on an empty answer. A block below the head with no matching receipt of this account passes.
- `crates/venues/src/evm/transport.rs:642`: `` // A node answers `[]` for a block hash it does not have, so an empty `` The code states the node behavior. Lines 643-644 state that the empty answer is trusted when the block is behind the head.
- `crates/venues/src/evm/transport/tests.rs:213`: `` /// Our own receipt has logs in a block, so a node answering `[]` for it has not `` Line 214 continues: "caught up, however far behind the head the block is." The code thus knows that distance from the head is not proof.
- `crates/venues/src/perpl/venue/forwarding.rs:370`: `.filter(|(_, pending)| pending.last_block.is_some_and(|last| last <= loaded))` A pending forwarded request expires when the loaded cursor passes its last block. An API order report with an order ID only records the ID (lines 299-304). It does not keep the request pending.
- `crates/venues/src/perpl/venue/reconcile.rs:367`: `.ok_or_else(|| error("Perpl fill of an order this venue does not hold"))?;` A later fill of the lost order is a fatal, and the events of that receipt are dropped.
- `crates/market_data/src/onchain/proposed_logs.rs:7`: `//! against mainnet, 6-17% of proposed blocks came back empty that way while` The recorder measured the empty answer on proposed blocks and uses `eth_getBlockReceipts` with a `logsBloom` check for this reason. The order entry transport has no such check.

**Existing mitigations.** The transport does not accept an empty answer for the head block. It reads a block again when a receipt of this account has a log that the filter matches (crates/venues/src/evm/transport.rs:645-652). It retries on a null header (crates/venues/src/evm/transport.rs:604-607). It checks the parent hash of each block and the block hash of each log, but these checks do not detect an empty answer. After the forwarded venue stops on the unknown fill, its fatal sweep cancels the resting orders of the account through the API (crates/venues/src/perpl/mod.rs:162-180).

**Recommendation.** In `poll_once` (crates/venues/src/evm/transport.rs:635-653), accept an empty log answer only when the block header agrees. Read `logsBloom` from the header that the loop already has, and read the logs again when the bloom has the contract address and a filter topic. As an alternative, read the logs with `eth_getBlockReceipts` by block hash and compare the receipt blooms with the header `logsBloom`, as crates/market_data/src/onchain/proposed_logs.rs does. A smaller change is to refuse an empty answer until a second read agrees, or until the block is a fixed number of blocks behind `self.head`. In `settle_forwarded` (crates/venues/src/perpl/venue/forwarding.rs:366-387), keep a request pending when the API reported an order ID for it, and stop the venue on that difference.

**Verification.** Two verifiers examined the Perpl member and both confirmed it at medium with changes. They added the silent loss of maker fills and of cancel or change requests in forwarded mode, the sweep after the stop, and the chance check in direct mode, and they removed the weight on the malicious RPC node. No verifier examined the Crystal member. The writer of this entry confirmed only that Crystal uses the same transport and the same guard.

<a id="chn-15"></a>
### CHN-15 · Low · KURU2 order entry does not validate the market parameters that it reads; a zero or very large value causes a panic or a hang

- Severity: Low. Status: Verified. Category: input-validation.
- Components: fetch_kuru2_params; check_kuru2_tick_size; QuoteScales
- Locations: `crates/venues/src/kuru/v2/startup.rs:34`, `crates/runtime/src/bin/algo_mm_bot/kuru_live.rs:137`, `crates/venues/src/kuru/v2/mod.rs:313`, `crates/venues/src/kuru/v2/startup.rs:53`, `crates/venues/src/kuru/v2/startup.rs:113`, `crates/venues/src/kuru2/quote.rs:33`, `crates/venues/src/kuru/v2/startup.rs:78`, `crates/venues/src/kuru2/definition.rs:99`

`fetch_kuru2_params` accepts a `tickSize` of 0, a zero multiplier or precision, and a `quoteTokenDecimals` of any `u32` value. A tick of 0 passes the floating-point check in `check_kuru2_tick_size` and then the first order panics on a remainder by zero; a zero product panics in `ilog10`; a very large decimals value makes `QuoteScales::new` compute a very large power for each order. The effect is a strategy process that stops by panic or hangs, in place of a clean startup error.

**Impact.** The strategy process panics at startup or at its first order, or hangs, with no graceful shutdown. The effect is loss of availability only. A hostile RPC endpoint can already stop a strategy with errors.

**Evidence.**

- `crates/runtime/src/bin/algo_mm_bot/kuru_live.rs:137`: `if (ticks - ticks.round()).abs() > 1e-9 || ticks.round() < 1.0 {` With a tick of 0, `ticks` is infinite and the difference is NaN, so the two comparisons are false and startup continues.
- `crates/venues/src/kuru/v2/mod.rs:313`: `if u64::from(raw) % ctx.tick_size != 0 {` The remainder panics for a tick of 0 at the first order.

**Recommendation.** In `fetch_kuru2_params` (crates/venues/src/kuru/v2/startup.rs), call `kuru2::definition::resolve` or apply the same checks: tick and precision above 0, `checked_mul` for the multiplier and the precision, an upper limit of 38 for the quote decimals, and `u64::try_from` for `root_of_signer`. Do the check in `check_kuru2_tick_size` with integers, or refuse a result that is not finite.

**Verification.** One verifier examined the weakness and confirmed all four code paths at low severity. The verifier noted that the `ilog10` panic occurs before the startup cancel, the same as a clean error, and did not verify that no order rests at the first-order panic for a strategy with a second venue. A second report of the zero tick has no verdict; its claim about the shared unit helpers is not used here.

**Related entries.** [CHN-03](#chn-03)

<a id="chn-16"></a>
### CHN-16 · Low · KURU2 trading startup trusts the AccountCore address that the configured market contract returns and does not compare it with the pinned address

- Severity: Low. Status: Verified. Category: trust-in-external-data.
- Components: KURU2 order entry startup (crates/venues/src/kuru/v2/startup.rs, crates/venues/src/kuru/v2/relay_send.rs); KURU2 receipt reader (crates/venues/src/kuru/v2/receipt.rs); Runtime config validation (crates/config/src/validation.rs)
- Locations: `crates/venues/src/kuru/v2/startup.rs:58`, `crates/venues/src/kuru/v2/startup.rs:66`, `crates/venues/src/kuru/v2/relay_send.rs:87`, `crates/venues/src/kuru/v2/relay_send.rs:77`, `crates/venues/src/kuru/v2/wallet.rs:48`, `crates/venues/src/kuru/v2/receipt.rs:43`, `crates/config/src/validation.rs:1481`

Config validation requires only a non-empty `venue.market_address`. KURU2 startup reads `accountCore()` from that address and sends each account, permission, and authorization epoch read to the address that it returns. `Deployment::for_chain` holds the correct AccountCore address for the known chains, but the trading path uses only its `trading_wallet` field. A contract that is not a Kuru market can thus answer each startup check for itself.

**Impact.** With `order_entry` `direct`, the trading key sends transactions with value 0 to the attacker contract, pays gas, and reads its logs, so the strategy process records false accepts and false taker fills from the receipts. The Position and the PnL of the strategy are then false, which can cause a drawdown stop or can cause real orders on a second venue. With Kuru Relay, the signed intent binds the attacker address as the market, but the repository does not show if Kuru Relay executes an intent for an address that is not a registered market. No signed data moves the AccountCore balance directly.

**Evidence.**

- `crates/venues/src/kuru/v2/startup.rs:66`: `.eth_call(&account_core, &encode_call(signature, words))?)` Each permission read goes to the address that `accountCore()` of the configured market returns (read at lines 55 to 61).
- `crates/venues/src/kuru/v2/relay_send.rs:77`: `let expected = Deployment::for_chain(tx_client.chain_id)?.trading_wallet;` The Relay path uses only the pinned trading wallet address. It reads `accountCore()` from `context.market_address` at lines 84 to 92 and does not compare it with the pinned `account_core`.

**Recommendation.** In `fetch_kuru2_params` (crates/venues/src/kuru/v2/startup.rs) and `Kuru2Relay::connect` (crates/venues/src/kuru/v2/relay_send.rs), compare the `accountCore()` answer of the market with `Deployment::for_chain(chain_id).account_core` and stop on a difference. Use the pinned address for the permission and epoch reads, and keep the `KURU_ACCOUNT_CORE` override explicit. Ask the pinned AccountCore or the Kuru registry if `market_address` is a registered market. Give the Crystal `router_address` and the Perpl `exchange_address` the same pinned defaults for each known chain.

**Verification.** One verifier examined the weakness and confirmed each code fact and the severity low. The verifier limited the certain false-fill impact to `order_entry` `direct` and to taker trades from receipts; the Relay impact is not verifiable from the repository.

**Related entries.** [RSK-16](06-risk.md#rsk-16)

<a id="chn-17"></a>
### CHN-17 · Low · KURU_RELAY_URL accepts a cleartext http URL and any host, also on the production chain

- Severity: Low. Status: Verified. Category: network-transport.
- Components: Kuru Relay client (crates/venues/src/kuru/v2/relay.rs); KURU2 onboarding (crates/venues/src/kuru/v2/onboard.rs)
- Locations: `crates/venues/src/kuru/v2/relay.rs:33`, `crates/venues/src/kuru/v2/relay.rs:164`, `crates/venues/src/kuru/v2/relay.rs:283`, `crates/venues/src/kuru/v2/relay.rs:688`, `crates/venues/src/kuru/v2/relay_send.rs:111`, `docs/architecture/kuru-relay.md:285`

`base_url` returns the value of `KURU_RELAY_URL` after a trim and does not check the scheme, the host, or the chain. The HTTP client does not set `https_only`, and a unit test pins that an `http` URL is accepted. If an operator sets a cleartext URL, an attacker on the network path can read, delay, drop, or replay each signed intent before its deadline, read the bearer token and the login signature, and change the Relay replies (for example the transaction hash).

**Impact.** The attacker gets the position of a malicious Relay for the trading session and for the onboarding grant. The repository does not show what the bearer token permits without a signed intent, because each Relay call also carries an EIP-712 intent that the trading key signs.

**Evidence.**

- `crates/venues/src/kuru/v2/relay.rs:34`: `return Ok(url.trim().trim_end_matches('/').to_owned());` The configured URL is returned with no scheme, host, or chain check.
- `crates/venues/src/kuru/v2/relay.rs:688`: `base_url(Some("http://relay.local/".into()), 1).unwrap(),` A test pins that a cleartext http URL is accepted.

**Recommendation.** In `base_url` (crates/venues/src/kuru/v2/relay.rs), refuse a URL whose scheme is not `https`, and permit `http` only for a loopback host. Set `.https_only(true)` on the client builder in `RelayClient` when the URL is not loopback. Print the Relay host at startup and in the onboarding plan. Refuse an override on the production chain ID unless an explicit flag is set. Add a warning to the `KURU_RELAY_URL` row in docs/architecture/kuru-relay.md.

**Verification.** One verifier examined the weakness and confirmed it at severity low. The verifier removed the claim that the bearer token alone lets the attacker act as the wallet, and restated the impact as read, delay, drop, or replay of signed intents and changed replies.

**Related entries.** [CHN-19](#chn-19), [DIS-13](12-disclosure.md#dis-13), [KEY-09](03-keys.md#key-09), [REC-22](07-recorders.md#rec-22)

<a id="chn-18"></a>
### CHN-18 · Low · RPC response bodies and error messages go into error text, the journal, and the strategy log with no limit and no filter

- Severity: Low. Status: Verified. Category: information-disclosure.
- Components: JSON-RPC client errors (crates/venues/src/evm/rpc.rs, crates/venues/src/evm/hex.rs); EVM worker and sender logs (crates/venues/src/evm/live.rs, crates/venues/src/evm/sync_send.rs); Strategy log (crates/runtime/src/bin/algo_mm_bot/live.rs)
- Locations: `crates/venues/src/evm/rpc.rs:93`, `crates/venues/src/evm/rpc.rs:98`, `crates/venues/src/evm/rpc.rs:85`, `crates/venues/src/evm/rpc.rs:102`, `crates/venues/src/evm/hex.rs:20`, `crates/venues/src/evm/transport.rs:501`, `crates/venues/src/evm/live.rs:264`, `crates/runtime/src/bin/algo_mm_bot/live.rs:310`

The JSON-RPC client reads the full response body with no size limit and copies it, and the node error message, into error text. That text goes to the journal and, for a fatal error, to the strategy log on NATS that the Live Viewer shows. An RPC endpoint or a gateway in front of it can thus write false log lines, fill the journal, or use much memory with a compressed body; a gateway that repeats the request path can disclose an API key in the RPC URL.

**Impact.** False lines in the journal can mislead an operator during an incident. A large body, also from a small gzip body that expands, can fill the journal or stop the bot process. The module comment says that errors do not repeat the endpoint URL, but the body is not under that control.

**Evidence.**

- `crates/venues/src/evm/rpc.rs:93`: `format!("rpc {method} failed with HTTP {status}: {body}"),` The full body from response.text() at line 85 goes into the error message. Line 98 does the same for a decode failure.
- `crates/runtime/src/bin/algo_mm_bot/live.rs:310`: `.error(now_timestamp_ns(), format!("fatal {reason}: {error}"));` The fatal error text goes to the strategy log, which the process publishes on NATS.

**Recommendation.** In post_json_rpc_with_timeout (crates/venues/src/evm/rpc.rs), read a bounded number of bytes from the response and not the full body. Cut the body, the node error message, and the hex values in crates/venues/src/evm/hex.rs to a short length, for example 200 characters, and replace control characters. Remove the path and query of the RPC URL from the text. Publish a fixed text to NATS and keep the detail in the local journal.

**Verification.** One verifier examined the weakness and confirmed it at low severity with high confidence. The verifier added the memory impact of a gzip body and the node error message path, required a size limit at the read, and made the API key leak conditional on a gateway that repeats the path. A second report of the same weakness has no verdict, and the code supports its statements.

**Related entries.** [CHN-12](#chn-12), [REC-21](07-recorders.md#rec-21)

<a id="chn-19"></a>
### CHN-19 · Low · The JSON-RPC client and other configurable endpoints accept plain-text schemes, and the client follows redirects and uses a constant request id

- Severity: Low. Status: Verified. Category: network-transport.
- Components: JsonRpc client (crates/venues/src/evm/rpc.rs); RPC_URL input (crates/venues/src/evm/fees.rs); Kuru Relay client (crates/venues/src/kuru/v2/relay.rs); Recorder websocket, ClickHouse, and Databento clients (crates/market_data)
- Locations: `crates/venues/src/evm/rpc.rs:123`, `crates/venues/src/evm/fees.rs:31`, `crates/venues/src/evm/rpc.rs:72`, `crates/venues/src/evm/rpc.rs:35`, `crates/venues/src/kuru/v2/relay.rs:33`, `crates/venues/src/kuru/v2/relay.rs:286`, `crates/market_data/src/recorder_websocket.rs:169`, `crates/market_data/src/clickhouse.rs:183`

rpc_url returns the RPC_URL value with no scheme check, and JsonRpc::new builds a default reqwest client that sets only a timeout. The client thus accepts http, follows redirects, and adds a Referer header that keeps the URL path, which can hold an API key. Each request uses the id 1 and the client does not read the response id; the Kuru Relay URL, recorder websocket URLs, the ClickHouse client, and the Databento backfill also accept plain-text schemes.

**Impact.** With http, a network attacker reads and changes each RPC request and response and has the position of a malicious RPC endpoint. A redirect can disclose the URL path and the signed transactions to a third host. The constant id has no direct attack, because HTTP pairs each response with its request. For the other endpoints, a plain-text URL exposes the relay session token, database credentials, or the vendor API key.

**Evidence.**

- `crates/venues/src/evm/rpc.rs:123`: `let mut builder = reqwest::blocking::Client::builder();` Only the timeout is set, at line 125. No HTTPS-only mode, redirect policy, or Referer option is set.
- `crates/venues/src/evm/fees.rs:31`: `fn rpc_url(lookup: &Lookup) -> Result<String, EvmError> {` The function returns the RPC_URL value with no check of the scheme.

**Recommendation.** In rpc_url (crates/venues/src/evm/fees.rs) and base_url (crates/venues/src/kuru/v2/relay.rs), refuse http for a host that is not loopback, unless an explicit option permits it. In JsonRpc::new, set https_only(true) when the option is off, redirect(Policy::none()), and referer(false). Apply the same scheme check to connect_websocket, the ClickHouse client, and the Databento backfill config. Use a new id for each JSON-RPC request and compare the id of the response.

**Verification.** One verifier examined the JSON-RPC client and confirmed it at low severity with high confidence and no correction; the verifier read the pinned reqwest defaults for redirects and the Referer header. The report on the other endpoints has no verdict; the writer of this entry confirmed the cited relay, websocket, ClickHouse, and Databento lines.

**Related entries.** [CHN-17](#chn-17), [DIS-13](12-disclosure.md#dis-13), [REC-22](07-recorders.md#rec-22)

<a id="chn-20"></a>
### CHN-20 · Low · The Perpl REST client follows redirects and sends its API key and signature headers to the redirect target

- Severity: Low. Status: Verified. Category: secret-exposure.
- Components: Perpl order forwarding: REST client for the startup read of open orders (crates/venues/src/perpl/forward/startup.rs); Perpl REST request signing (crates/venues/src/perpl/forward/signing.rs)
- Locations: `crates/venues/src/perpl/forward/startup.rs:31`, `crates/venues/src/perpl/forward/startup.rs:37`, `crates/venues/src/perpl/forward/signing.rs:60`, `crates/venues/src/perpl/forward/signing.rs:63`, `crates/venues/src/perpl/forward/mod.rs:50`, `Cargo.toml:68`

The function `rest_get` builds a blocking reqwest client with a timeout only. It sets no redirect policy and no `https_only` option, and it puts the API key token and the request signature in custom `X-API-*` headers. reqwest 0.12 follows redirects by default and removes only the standard credential headers on a redirect to a different host, so a 3xx answer from the API host sends these headers to a third host, or in plain text to an http URL.

**Impact.** A third host gets the long-lived API key token and one valid signature with its timestamp and nonce. The Ed25519 secret stays in the process, so the receiver cannot sign new requests, and the token alone does not permit a sign-in to the trading socket. The operator must rotate the token after such a disclosure.

**Evidence.**

- `crates/venues/src/perpl/forward/startup.rs:31`: `let client = reqwest::blocking::Client::builder()` The builder chain on lines 31 to 34 sets `.timeout(REST_TIMEOUT)` only. It sets no redirect policy and no `https_only` option.
- `crates/venues/src/perpl/forward/signing.rs:60`: `("X-API-Key", self.token.clone()),` The API key token goes in a custom header. Line 63 adds `X-API-Signature`. reqwest does not remove custom headers on a redirect to a different host.

**Recommendation.** In `rest_get` (crates/venues/src/perpl/forward/startup.rs:31), build the client with `.redirect(reqwest::redirect::Policy::none())` and `.https_only(true)`, and report a 3xx status as an error. Use the same builder in `order_ttl_blocks` (crates/venues/src/perpl/forward/mod.rs:50). Consider one shared client builder with these settings for all venue REST clients.

**Verification.** One verifier examined the weakness and confirmed the code facts and the reqwest 0.12.28 default behavior. The verifier removed the open redirect case, because the client sends one fixed URL, and stated that the token alone does not permit a sign-in. The severity stays low.

<a id="chn-21"></a>
### CHN-21 · Low · The check of a forwarded request log does not include leverage or the last execution block, and covers post-only and IOC only by their effects

- Severity: Low. Status: Verified. Category: trust-in-external-data.
- Components: Perpl order entry, forwarded mode: request log check
- Locations: `crates/venues/src/perpl/venue/reconcile.rs:563`, `crates/venues/src/perpl/events.rs:236`, `crates/venues/src/perpl/forward/mod.rs:178`, `crates/venues/src/perpl/forward/socket.rs:397`, `crates/venues/src/perpl/forward/signing.rs:69`, `crates/market_data/src/perpl/decode.rs:23`

In forwarded mode, the order frame is JSON without a signature, and the venue API and the forwarder make the on-chain request from it. check_request compares only the order type, order ID, price, and lot of the request log, although the log also has the leverage, the last execution block, the post-only flag, and the IOC flag. A request with a different leverage passes as the request of the venue, so the account can open positions at a leverage that is not the configured value, with no signal. Direct mode is not exposed, because the wallet signs the calldata.

**Impact.** The liquidation price moves nearer when the on-chain leverage is higher than the configured leverage, and the venue does not stop. A removed post-only flag is not detected while the order does not cross. A changed IOC flag stops the venue or gives a rejection by its effects.

**Evidence.**

- `crates/venues/src/perpl/venue/reconcile.rs:563`: `order_type == OrderDescType::open(order.side) as u8` The submit check compares the type, then order_id, price, and lot on lines 564 to 566. It compares no other field.
- `crates/venues/src/perpl/events.rs:236`: `Kind::Request | Kind::RequestV2 => PerplEvent::Request {` The decoder keeps words 0 to 6 of the request log. The recorder reads leverage_hdths at word 12 and last_execution_block at word 13 of the same log (crates/market_data/src/perpl/decode.rs:23, :24).

**Recommendation.** Add the post-only flag, the IOC flag, leverage_hdths, and last_execution_block to PerplEvent::Request in the decode function of crates/venues/src/perpl/events.rs. In check_request (crates/venues/src/perpl/venue/reconcile.rs), compare them with the request that the venue sent, and stop the venue on a difference.

**Verification.** One verifier examined the weakness and confirmed the missing comparison and the severity low. The verifier corrected the impact: only the leverage and the last execution block have no cover, because the flags are detected by their effects in most cases, and added the location of the unsigned send.

<a id="chn-22"></a>
### CHN-22 · Low · The forwarded sweep after a fatal error numbers its cancels below the last forwarded request ID of the account

- Severity: Low. Status: Verified. Category: risk-control-bypass.
- Components: Perpl order entry, forwarded mode: sweep after a fatal error
- Locations: `crates/venues/src/perpl/forward/startup.rs:118`, `crates/venues/src/perpl/venue/forwarding.rs:112`, `crates/venues/src/perpl/venue/forwarding.rs:158`, `crates/venues/src/perpl/mod.rs:167`, `crates/venues/src/perpl/forward/startup.rs:134`, `crates/venues/src/perpl/venue.rs:233`, `crates/venues/src/resting_at_startup.rs:95`, `crates/venues/src/evm/live.rs:186`

In forwarded mode, the sweep after a fatal error numbers its cancels from next_desc_id as it is. The sweep does not apply the dispatch rule that takes the maximum with last_forwarded + 1, and its cancel loop drops the account reports that carry the new last forwarded ID. When a second client of the account causes the fatal error with a request ID at or above the next ID of the venue, the exchange refuses each cancel, and the resting orders stay on the book until the next startup.

**Impact.** The resting orders of the venue stay on the book after the strategy stops on the error 'was not forwarded by this venue'. The only signal is a log line that tells the operator to check the account by hand. The second client can trade the account already, and the next startup cancels the orders.

**Evidence.**

- `crates/venues/src/perpl/forward/startup.rs:118`: `let rq = *self.next_rq;` The sweep cancel uses the next request ID as it is. The value comes from next_rq_and_forwarder, which returns &mut self.next_desc_id with no adjustment (crates/venues/src/perpl/venue/forwarding.rs:112).
- `crates/venues/src/perpl/venue/forwarding.rs:158`: `let rq = self.next_desc_id.max(forwarding.last_forwarded + 1);` The normal dispatch path takes the maximum with the last forwarded ID of the account. The sweep does not apply this rule.

**Recommendation.** In the fatal sweep closure in crates/venues/src/perpl/mod.rs, set the first cancel ID to the maximum of next_desc_id, last_forwarded + 1, and the time in milliseconds before the call of cancel_resting. In RestingForwardedOrders::cancel (crates/venues/src/perpl/forward/startup.rs), read ForwardReport::Account to learn the new last forwarded ID, and send a cancel again with a higher ID when the exchange refuses it as too low.

**Verification.** One verifier examined the weakness and confirmed all quotes, the trigger, and the severity low. The verifier corrected the precondition (the second request ID must be at or above the next ID of the venue, for any client), added the case in which the sweep succeeds, and added two locations. The repository does not confirm the exact refusal reason that the API reports for the cancel; each refusal leaves the order on the book.

**Related entries.** [CHN-06](#chn-06), [CHN-41](#chn-41)

<a id="chn-23"></a>
### CHN-23 · Low · A send that does not reach a node leaves a nonce gap that no code fills

- Severity: Low. Status: Verified. Category: denial-of-service.
- Components: SyncSender (crates/venues/src/evm/sync_send.rs); RpcTransport pending transactions for Crystal and Perpl (crates/venues/src/evm/transport.rs)
- Locations: `crates/venues/src/evm/sync_send.rs:316`, `crates/venues/src/evm/sync_send.rs:305`, `crates/venues/src/evm/transport.rs:159`, `crates/venues/src/evm/transport.rs:535`, `crates/venues/src/evm/transport.rs:546`, `crates/venues/src/evm/transport.rs:392`, `crates/venues/src/evm/live.rs:258`

When a send fails after the connection opens and the one resend also fails, SyncSender returns an unconfirmed result and keeps the nonce allocated. The transport does not keep the signed bytes and polls only for the receipt, so no code sends the transaction again or fills the nonce. Each later transaction has a higher nonce and cannot execute, and the venue continues to run with no fills and no cancels until an operator starts it again.

**Impact.** The venue cannot place or cancel orders, and resting orders stay on the book. The poll timeout is not fatal in live mode, because a successful poll that waits for an answer sets the failure count back to 0. Thus the strategy sees no fills of its resting orders until a restart. A sweep after a different fatal error also fails at its first poll. At restart, old transactions with higher nonces in a node pool can possibly become executable when the gap is filled; the repository cannot confirm this pool behavior.

**Evidence.**

- `crates/venues/src/evm/sync_send.rs:316`: `self.unconfirmed(&signed, &label, error.message)` After one resend, whose error is only printed, the send ends as unconfirmed. This path does not release the nonce.
- `crates/venues/src/evm/transport.rs:535`: `let receipt = self.read("eth_getTransactionReceipt", json!([hash]))?;` Polling asks only for the receipt by hash. The Pending type at line 159 holds no raw transaction bytes.

**Recommendation.** Add the raw signed bytes to the Pending type in crates/venues/src/evm/transport.rs and send them again at intervals in the poll while the receipt is missing. As an alternative, send a no-op transaction at the missing nonce before the sweep. Make the pending timeout a fatal error in the live worker (crates/venues/src/evm/live.rs). At startup, handle old transactions with higher nonces before the first send.

**Verification.** One verifier examined the weakness and confirmed it at low severity. The verifier corrected the precondition (a failure to connect does not cause the gap), explained why the timeout is not fatal in live mode, added the possible restart effect, and limited the component to the Crystal and Perpl transport.

**Related entries.** [CHN-09](#chn-09), [CHN-25](#chn-25)

<a id="chn-24"></a>
### CHN-24 · Low · Account reads at startup and in the sweep use the latest block on each call and are not pinned to one block

- Severity: Low. Status: Verified. Category: trust-in-external-data.
- Components: BalanceReader (crates/venues/src/wallet_balances.rs); venue_starting_positions (crates/runtime/src/venue_position.rs); JsonRpc::eth_call (crates/venues/src/evm/rpc.rs); Startup cancels and sweep (crates/venues/src/resting_at_startup.rs)
- Locations: `crates/venues/src/evm/rpc.rs:171`, `crates/venues/src/wallet_balances.rs:162`, `crates/venues/src/wallet_balances.rs:165`, `crates/venues/src/wallet_balances.rs:192`, `crates/runtime/src/venue_position.rs:47`, `crates/venues/src/resting_at_startup.rs:76`, `crates/venues/src/crystal/rpc.rs:176`

Each eth_call reads at the latest block of the node that answers, and no caller shares one block number between related reads. For KURU2, the starting position is the sum of two reads (free and reserved balance) that can see different heights around the block of the startup cancels. The starting position can then be wrong by up to the size of the cancelled orders, and no later step corrects it during the run.

**Impact.** The strategy starts with a wrong position and trades to remove a position that does not exist. The error is limited to the size of the cancelled orders. The reports also state that a node that is behind can give a Crystal balance without the released tokens, or an empty read of resting orders that ends a sweep early; no verifier examined these two paths.

**Evidence.**

- `crates/venues/src/evm/rpc.rs:171`: `self.eth_call_at(to, data, "latest")` Each eth_call uses the latest block. eth_call_at at line 176 accepts a block, but the balance reader does not use it.
- `crates/venues/src/wallet_balances.rs:165`: `self.call(&core, "getSpotReservedBalance(uint40,address)", &args)?;` The second read of the pair. Line 162 reads getBalance, and lines 166-167 add the two values with no shared block.

**Recommendation.** In BalanceReader::read, read one block number first, not lower than the block of the last startup cancel receipt, and give it to each call through JsonRpc::eth_call_at. Refuse to start, or try again, when the node cannot serve that block. Read the resting orders in cancel_and_confirm at a block number in the same way.

**Verification.** One verifier examined the KURU2 balance path and confirmed it at low severity with no correction. The verifier found that the probability is small and that a malicious endpoint gets no new capability. The Crystal balance path and the sweep path come from a report with no verdict; the writer of this entry confirmed only the cited lines.

<a id="chn-25"></a>
### CHN-25 · Low · Direct order transactions have no execution deadline, so a delayed transaction stays valid

- Severity: Low. Status: Verified. Category: risk-control-bypass.
- Components: Perpl direct order entry (crates/venues/src/perpl/abi.rs); Crystal order entry (crates/venues/src/crystal/abi.rs); Startup nonce check (crates/venues/src/evm/nonce.rs)
- Locations: `crates/venues/src/perpl/abi.rs:177`, `crates/venues/src/crystal/abi.rs:219`, `crates/venues/src/evm/nonce.rs:27`, `crates/venues/src/evm/nonce.rs:4`, `crates/venues/src/evm/transport.rs:548`, `crates/venues/src/perpl/venue/forwarding.rs:165`

A direct Perpl order sets lastExecutionBlock to 0, and the Crystal order calls have no deadline argument. A signed order transaction that an RPC node holds stays valid while its nonce is free, and it can execute at an old price after a restart. The startup check for pending transactions compares two counts from the same endpoint, and the module comment says that the pending count often omits a transaction.

**Impact.** One order rests or executes at an old limit price, and the new run does not track it. The first transaction of the new run with the same nonce then gets a nonce error, which stops the venue. The loss is limited to one order at its limit price.

**Evidence.**

- `crates/venues/src/perpl/abi.rs:176`: `// lastExecutionBlock: none.` The next line encodes uint_word(0). A direct request has no last execution block.
- `crates/venues/src/evm/nonce.rs:28`: `if next != rpc.hex_u64("eth_getTransactionCount", json!([owner, "latest"]))? {` The startup control compares the pending count and the latest count of one endpoint. The endpoint can report equal counts.

**Recommendation.** In PerplCall::encode (crates/venues/src/perpl/abi.rs), set lastExecutionBlock to the head block plus a small number of blocks, as forwarded mode does. For Crystal calls, which have no deadline argument, send a no-op transaction at each uncertain nonce before the venue reports the timeout. Write the hash and nonce of each unconfirmed transaction to disk, and make next_nonce_none_pending check them at startup.

**Verification.** One verifier examined the weakness and confirmed all quotes, the attack path, and the low severity, with no correction. The verifier could not confirm the contract semantics of lastExecutionBlock or the transaction pool behavior of the chain from the repository. A second report of the same weakness has no verdict, and the code supports its statements.

**Related entries.** [CHN-09](#chn-09), [CHN-23](#chn-23)

<a id="chn-26"></a>
### CHN-26 · Low · Forwarded-mode Perpl does not bind the contract and the chain that it reads to the deployment that the API key trades on

- Severity: Low. Status: Verified. Category: input-validation.
- Components: Perpl order entry, forwarded mode: config assembly (crates/runtime/src/perpl.rs); Perpl startup checks and chain read (crates/venues/src/perpl/mod.rs, crates/venues/src/perpl/rpc.rs, crates/venues/src/perpl/events.rs); Runtime config validation (crates/config/src/validation.rs)
- Locations: `crates/venues/src/perpl/mod.rs:144`, `crates/runtime/src/perpl.rs:62`, `crates/runtime/src/perpl.rs:161`, `crates/venues/src/perpl/rpc.rs:223`, `crates/venues/src/perpl/events.rs:209`, `crates/venues/src/perpl/venue/forwarding.rs:370`, `crates/config/src/validation.rs:1313`

In forwarded mode, the Perpl API of the configured `network` sends each order to the exchange of its own deployment, but the venue reads fills and order state from `venue.exchange_address` on chain 143. The only link between the two sides is the account ID, and the contract at the configured address supplies that value. A wrong or hostile `exchange_address` thus makes real resting orders invisible to the venue, which reports them as not sent and does not count their fills in the Position.

**Impact.** Orders collect on the real book while the venue rejects each request as not sent at its last block, and the Quoter sends new orders. The Position, the skew, and the PnL monitor do not include the real fills, so the position limits use false data until the run ends. The next startup cancels the invisible orders through the API, which limits the effect to one run. A person who controls the runtime config already controls the trading parameters.

**Evidence.**

- `crates/venues/src/perpl/mod.rs:144`: `if account_id != snapshot.account_id {` This comparison is the only link between the API side and the chain side. The contract at the configured address supplies `account_id` through `rpc::connect_watching` at line 143.
- `crates/venues/src/perpl/events.rs:209`: `if !log.address.eq_ignore_ascii_case(exchange) {` The venue drops each log that is not from the configured address, so it does not see the logs of the real exchange.

**Recommendation.** In `build_perpl_live_venue` (crates/runtime/src/perpl.rs), take the exchange address and the chain ID for forwarded mode from `network` as fixed constants, and refuse a different `venue.exchange_address`; or read the exchange address from the API and compare it. Refuse `network` `testnet` in `perpl_api_config` until `rpc::connect_watching` can use the testnet chain ID. In `settle_forwarded` (crates/venues/src/perpl/venue/forwarding.rs), stop the venue when the API reports an order ID for a request that the chain read does not show before its last block.

**Verification.** One verifier examined the weakness and confirmed each code fact and the severity low. The verifier corrected one detail: with `network` `testnet` and a testnet node, the sign-in and the startup cancels through the API can run before the chain check refuses the node.

<a id="chn-27"></a>
### CHN-27 · Low · In relay mode each KURU2 cancel goes through the Relay, so an unreachable Relay leaves the orders resting

- Severity: Low. Status: Verified. Category: denial-of-service.
- Components: KURU2 Relay send (crates/venues/src/kuru/v2/relay_send.rs); KURU2 shutdown sweep and startup cancel (crates/venues/src/kuru/v2/startup.rs, crates/venues/src/resting_at_startup.rs)
- Locations: `crates/venues/src/kuru/v2/relay_send.rs:411`, `crates/venues/src/kuru/v2/relay_send.rs:259`, `crates/venues/src/kuru/v2/startup.rs:318`, `crates/venues/src/resting_at_startup.rs:86`, `docs/architecture/kuru-relay.md:208`

With `order_entry: relay`, each cancel, including the shutdown sweep, is a signed intent that the client posts to the Relay, and no direct fallback exists. When the Relay is unreachable, the strategy cancels fail, `relay_startup_call` returns the first Relay error, `cancel_and_confirm` stops at that error, and the process exits with its orders at their last prices. A refused connection gives an immediate fatal, and a silent packet drop most probably goes through the lost-reply path first, but the result is the same: no cancel reaches the chain.

**Impact.** The strategy cannot cancel its quotes while the Relay is unreachable, and a market participant can trade against the stale orders. The loss is limited to the resting orders. The documentation states that the shutdown cancels still go out, which is true only when the Relay is reachable.

**Evidence.**

- `crates/venues/src/kuru/v2/relay_send.rs:411`: `.map_err(relay_error)?` The sweep cancel returns the first Relay error and has no other send path.
- `crates/venues/src/resting_at_startup.rs:86`: `venue.cancel(&orders)?;` The cancel loop stops at the first cancel error.

**Recommendation.** Add a fallback cancel path for relay mode: an emergency command that cancels each occupied slot with a direct transaction from a funded key that has the trade permission on the account. In the caller of the shutdown sweep (crates/runtime/src/bin/algo_mm_bot/multi_venue.rs), try the sweep again for a limited time before the exit and raise an alert when it fails. State in docs/architecture/kuru-relay.md that a Relay outage leaves orders resting.

**Verification.** One verifier examined the weakness and confirmed it at severity low with changes. The verifier corrected the error class: only a refused or reset connection or a name-resolution failure gives the immediate fatal, and a silent drop most probably gives a timeout that goes through the lost-reply path, which the verifier did not run to confirm.

**Related entries.** [CHN-28](#chn-28), [CHN-36](#chn-36)

<a id="chn-28"></a>
### CHN-28 · Low · KURU2 Relay order entry takes each intent deadline and nonce from the host clock with no comparison with block time, so a clock error makes each cancel invalid

- Severity: Low. Status: Verified. Category: risk-control-bypass.
- Components: crates/venues (KURU2 order entry through Kuru Relay); crates/runtime (algo_mm_bot graceful shutdown); docs/architecture/kuru-relay.md; docs/operations/users-and-permissions.md
- Locations: `crates/venues/src/kuru/v2/relay_send.rs:173`, `crates/venues/src/kuru/v2/relay_send.rs:153`, `crates/venues/src/kuru/v2/relay.rs:358`, `crates/venues/src/kuru/v2/shutdown.rs:107`, `crates/venues/src/kuru/v2/shutdown.rs:52`, `crates/venues/src/kuru/v2/lost_intent.rs:74`, `docs/architecture/kuru-relay.md:265`, `docs/operations/users-and-permissions.md:76`

`Kuru2Relay::submit` takes the deadline and the nonce of each KURU2 intent from the host clock, and no code compares the host clock with a block timestamp before it signs. If the host clock is more than `KURU_RELAY_DEADLINE_SECS` (default 10 s) behind block time, each intent is expired when it is signed, cancels and the shutdown sweep included, and Relay mode has no other cancel path, so the resting orders stay on the book. One forward clock read latches the nonce in the process and makes the shutdown sweep sleep and the lost-intent sleep as long as the clock error, because the two sleeps have no upper limit.

**Impact.** The strategy process cannot cancel its resting KURU2 orders while the clock is wrong. A market participant can take these orders at old prices. The loss limit is the adverse price move on the orders that rest at that time, within the risk limits of the Strategy. After a forward clock read of X that is corrected, the cancel outage is approximately X, and a stop through systemd can end the process before the sweep. The statement in docs/architecture/kuru-relay.md:265 that the wait is at most 10 s is not true after a forward clock read.

**Evidence.**

- `crates/venues/src/kuru/v2/relay_send.rs:173`: `deadline: (now_ms() / 1000) + self.deadline.as_secs(),` The deadline of each intent comes from the host clock. `now_ms` reads `SystemTime::now()` (crates/venues/src/kuru/v2/relay.rs:358). Cancels, shutdown cancels, and the sweep cancel all go through this `submit`.
- `crates/venues/src/kuru/v2/relay_send.rs:153`: `self.last_nonce = now_ms().max(self.last_nonce + 1);` The nonce comes from the host clock and never goes down in the process, so one forward clock read stays until a restart or until real time gets to the latched value.

**Recommendation.** In `Kuru2Relay::connect`, and at intervals during the run, read the timestamp of the latest block and compare it with the host clock. Refuse to start, hold quoting, and raise an alarm when the difference is above a small limit (for example 2 s). In `Kuru2Relay::submit`, calculate the deadline from the block timestamp plus `Instant` time since the read. In `next_nonce`, limit the lead of the nonce against block time. Give the sleeps at crates/venues/src/kuru/v2/shutdown.rs:107 and crates/venues/src/kuru/v2/lost_intent.rs:74 an upper limit of the configured deadline plus `BLOCK_TIME_MARGIN`. Add `After=time-sync.target` to the unit example in docs/operations/users-and-permissions.md, and state in the deployment documents that the prod host must have an authenticated time source. Correct docs/architecture/kuru-relay.md:265, or make it true with the sleep limit.

**Verification.** Two verifiers examined the weakness and confirmed each code fact: the clock source of the deadline and the nonce, the absence of a block time comparison before signing, and the two sleeps without a limit. One verifier gave medium and one gave low; this entry takes low, because the attacker must control the host time source and the loss has a limit. The verifiers corrected the impact (the adverse price move on the resting orders, not their full size) and the forward case (a cancel outage of approximately the clock error, not a permanent one). The trading wallet contract is not in the repository, so the deadline check and the nonce lead limit come only from code comments and error names, and the minimum clock error for the latched nonce case is not confirmed.

**Related entries.** [CHN-27](#chn-27), [CHN-36](#chn-36)

<a id="chn-29"></a>
### CHN-29 · Low · KURU2 direct order entry has no shutdown sweep, no slot read-back, and no method to cancel a signed transaction

- Severity: Low. Status: Verified. Category: risk-control-bypass.
- Components: KURU2 direct sends; KURU2 receipt poller; algo_mm_bot graceful shutdown
- Locations: `crates/venues/src/kuru/mod.rs:898`, `crates/venues/src/kuru/mod.rs:816`, `crates/venues/src/kuru/mod.rs:688`, `crates/venues/src/kuru/mod.rs:1180`, `crates/venues/src/evm/sync_send.rs:324`, `crates/runtime/src/bin/algo_mm_bot/kuru_live.rs:15`, `crates/runtime/src/bin/algo_mm_bot/live.rs:403`, `docs/venues/order-entry/kuru2.md:123`

With `venue.order_entry` set to `direct`, a signed KURU2 transaction has no deadline and stays valid until the wallet uses its nonce. The receipt poller waits up to 330 s for a transaction with an unused nonce, the shutdown grace is 5 s, and `sweep_after_shutdown` does nothing without Relay. Resting orders can thus stay on the book, or a late transaction can land, with no strategy process to manage them until the next startup cancel.

**Impact.** Resting orders stay on the book at old prices after the strategy process exits. An order from a late transaction rests with no order record. The exposure is bounded by the order sizes and ends at the next startup cancel.

**Evidence.**

- `crates/venues/src/kuru/mod.rs:898`: `None => Ok(None),` `sweep_after_shutdown` sends no cancels when there is no Relay sweep, which is the case for direct order entry (line 816 to line 826 give `None`).
- `crates/venues/src/evm/sync_send.rs:322`: `// The node rejected it, so this nonce never lands. Later sends` The sender treats each node error that is not a nonce error as proof that the transaction does not land, and releases the nonce at line 324.

**Recommendation.** In the direct branch of `sweep_after_shutdown` (crates/venues/src/kuru/mod.rs), read the slots after the shutdown cancels, cancel each occupied slot as the startup does, and return an error if a slot stays occupied. In the receipt poller, send an unconfirmed transaction again at intervals while its nonce is unused. To cancel a kept transaction, send a packed cancel of all occupied slots at the same nonce with a higher fee. In `SyncSender::run` (crates/venues/src/evm/sync_send.rs), do not release the nonce on a node error until a nonce read confirms that the transaction did not land.

**Verification.** One verifier examined the weakness and confirmed each quote and each mitigation with no corrections. The verifier kept the severity at low because the setting is not the default, the documentation states the limit, and a hostile RPC endpoint can already withhold each cancel.

**Related entries.** [RSK-02](06-risk.md#rsk-02), [RSK-07](06-risk.md#rsk-07)

<a id="chn-30"></a>
### CHN-30 · Low · KURU2 order entry and kuru2_onboard sign for the chain ID that the RPC node reports

- Severity: Low. Status: Verified. Category: trust-in-external-data.
- Components: KuruRpcTransactionClient::try_new (crates/venues/src/kuru/mod.rs); Kuru Relay intent signing (crates/venues/src/kuru/v2/relay_send.rs); Onboarding::new and the kuru2_onboard binary (crates/venues/src/kuru/v2/onboard.rs, crates/runtime/src/bin/kuru2_onboard.rs)
- Locations: `crates/venues/src/kuru/mod.rs:1376`, `crates/venues/src/kuru/mod.rs:1330`, `crates/venues/src/kuru/mod.rs:1468`, `crates/venues/src/kuru/v2/onboard.rs:84`, `crates/venues/src/kuru/v2/relay_send.rs:186`, `crates/runtime/src/bin/kuru2_onboard.rs:58`, `docs/venues/order-entry/kuru2.md:208`, `crates/venues/src/evm/transport.rs:254`

`KuruRpcTransactionClient::try_new` and `Onboarding::new` take the chain ID from `eth_chainId` when `KURU_CHAIN_ID` is not set, which is the default, and no code compares the answer with an expected chain, as `RpcTransport::connect` does for Crystal and Perpl. The value goes into each EIP-1559 transaction of `direct` order entry, into the EIP-712 domain of each Kuru Relay intent, and into the TRADE grant and the EIP-7702 authorization of `kuru2_onboard`. A malicious RPC node can thus get signed data that is valid on a chain that the operator did not intend.

**Impact.** With `order_entry` `direct`, each startup cancel and each order gives the RPC node a signed transaction for the reported chain, with a nonce and a fee that the same node supplies. The loss is gas on that chain; the transaction has value 0 and a target address from the venue config, and the attacker gets the fee only as a block producer there. With `kuru2_onboard`, the owner key can sign a TRADE grant and the trading key can sign an EIP-7702 delegation for the other network. An order on a mainnet market from a testnet session is not a supported result, because the intent and the transaction bind the market address from the config. Without key reuse on a second chain, the result is a failed start.

**Evidence.**

- `crates/venues/src/kuru/mod.rs:1376`: `None => rpc.hex_u64("eth_chainId", json!([]))?,` Live KURU2 order entry takes the chain ID from the RPC node when the config has none. No comparison follows. Line 1468 signs with it.
- `crates/venues/src/kuru/v2/onboard.rs:84`: `None => rpc.hex_u64("eth_chainId", json!([]))?,` Onboarding does the same. crates/runtime/src/bin/kuru2_onboard.rs:58 always passes no chain ID.

**Recommendation.** Add a required network or chain ID value to the KURU2 venue config and to `kuru2_onboard`. In `KuruRpcTransactionClient::try_new` and `Onboarding::new`, compare the `eth_chainId` answer with that value and refuse to start on a mismatch, as `RpcTransport::connect` does at crates/venues/src/evm/transport.rs:254. Change the default for `KURU_CHAIN_ID` in docs/venues/order-entry/kuru2.md:208 to agree.

**Verification.** Three verifier verdicts on two members confirmed the code facts; two gave low and one gave medium, and this entry takes low. The verifiers removed the claim of mainnet orders from a testnet session, limited the onboarding and Relay exposure to a swap between chains 143 and 10143, and added that the attacker gains the fee only as a block producer on the other chain.

<a id="chn-31"></a>
### CHN-31 · Low · KURU2 startup checks the TRADE permission of the trading key on venue.account_id, but does not check the owner of that account

- Severity: Low. Status: Verified. Category: authorization.
- Components: KURU2 order entry startup (crates/venues/src/kuru/v2/startup.rs, crates/venues/src/kuru/v2/relay_send.rs); algo_mm_bot KURU2 venue assembly (crates/runtime/src/bin/algo_mm_bot/kuru_live.rs); KURU2 order entry documentation
- Locations: `crates/venues/src/kuru/v2/startup.rs:77`, `crates/venues/src/kuru/v2/startup.rs:91`, `crates/venues/src/kuru/v2/relay_send.rs:97`, `crates/runtime/src/bin/algo_mm_bot/kuru_live.rs:39`, `docs/venues/order-entry/kuru2.md:15`, `docs/operations/live-strategies.md:211`

KURU2 startup uses the configured `venue.account_id` when it is present, and the only account check is that the trading key has the TRADE permission on that account. No trading-path code compares the configured account with the account of an owner, so each account owner who grants TRADE to the trading key makes the checks pass. The strategy process then quotes on an account that its operator does not own, and its recorded Position does not agree with the real balances of the operator. The intent binds the account and the trading key has no withdraw permission, so no direct theft occurs.

**Impact.** The strategy process manages the orders and the funds of a foreign account, and it records the fills of that account as its Position. In a strategy with several venues that share one Position, these fills can move the quotes on a second venue; this effect is a deduction from the design and is not traced in code. The owner of the foreign account can also stop the strategy with a grant or a revocation.

**Evidence.**

- `crates/venues/src/kuru/v2/startup.rs:77`: `Some(account_id) => account_id,` The configured account has priority over `rootAccountIdOf(signer)`. The only check that follows is `isAuthorizedAccountSignerById` at line 91, with the refusal at line 101.
- `crates/runtime/src/bin/algo_mm_bot/kuru_live.rs:39`: `if order_entry == Kuru2OrderEntry::Relay && account_id.is_none() {` The runtime refuses only a Relay config that has no `account_id`. It does not compare the value with an owner.

**Recommendation.** Add a public `venue.owner_address` field to the Kuru2 venue config (or let `kuru2_onboard` write it), and make `fetch_kuru2_params` in crates/venues/src/kuru/v2/startup.rs require `rootAccountIdOf(owner_address) == account_id`. Change the sentence at docs/venues/order-entry/kuru2.md:15 to say that startup checks the TRADE permission, not the owner. Replace the literal account number at docs/operations/live-strategies.md:211 with a placeholder.

**Verification.** One verifier examined the weakness and confirmed each code fact and the severity low. The verifier corrected three points: the documentation sentence is not fully false because startup does refuse a key with no TRADE permission, the copied document example needs an active grant from the owner of that account, and the several-venue impact is a plausible deduction that is not traced in code.

<a id="chn-32"></a>
### CHN-32 · Low · The Crystal adapter ignores order events and fills of the account that agree with no tracked order

- Severity: Low. Status: Verified. Category: risk-control-bypass.
- Components: Crystal order entry reconcile (crates/venues/src/crystal/venue/reconcile.rs); Crystal startup cancels (crates/venues/src/crystal/rpc.rs)
- Locations: `crates/venues/src/crystal/venue/reconcile.rs:170`, `crates/venues/src/crystal/venue/reconcile.rs:307`, `crates/venues/src/crystal/venue/reconcile.rs:115`, `crates/venues/src/crystal/venue/reconcile.rs:220`, `crates/venues/src/crystal/rpc.rs:176`, `crates/venues/src/crystal/venue.rs:44`

The Crystal `apply` function skips an `OrdersUpdated` entry or a `Fill` log of the account when the cloid is 0 or no live tracked order has the cloid, and it skips a `Trade` log with no pending submit. It gives no event and no error; the venue stops only when the cloid has a live tracked order and the side, price, or size is different (crates/venues/src/crystal/venue/reconcile.rs:181). Startup lists only cloid orders, thus a fill of an order that the adapter does not track changes the account balance but not the strategy position until the next startup, although the repository rule says that a fill the strategy did not place is fatal (AGENTS.md:225).

**Impact.** The strategy position goes away from the account balance with no signal until the next startup. The effect is accounting drift, with no direct theft.

**Evidence.**

- `crates/venues/src/crystal/venue/reconcile.rs:170`: `let Some(id) = cloid_owner(state, cloid, None)? else {` The `Fill` branch continues with the next event when no live tracked order owns the cloid. The `OrdersUpdated` branch at line 115 and the `Trade` branch at line 220 have the same pattern.
- `crates/venues/src/crystal/venue/reconcile.rs:307`: `if cloid == 0 {` `cloid_owner` returns `Ok(None)` for cloid 0, and also for a cloid that no live or pending tracked order has (line 313).

**Recommendation.** In `apply` (crates/venues/src/crystal/venue/reconcile.rs), return a fatal error for each `OrdersUpdated`, `Fill`, and `Trade` event of the account that agrees with no tracked order, as the Perpl adapter does for a fill of an order that it does not hold. In `resting_orders` (crates/venues/src/crystal/rpc.rs:166), also read the orders of the account that have no cloid, and refuse to start when one rests.

**Verification.** One verifier examined the weakness and confirmed the code facts and the low severity with medium confidence. The verifier noted that the late-transaction precondition is mostly closed by the startup refusal of pending transactions, that the contract code is not in the repository, and that the rule in AGENTS.md is at lines 225 to 227.

**Related entries.** [CHN-01](#chn-01)

<a id="chn-33"></a>
### CHN-33 · Low · The Crystal adapter reports each reverted transaction as Reverted, so post-only orders that cross count toward the burst stop of the strategy

- Severity: Low. Status: Verified. Category: denial-of-service.
- Components: Crystal order entry reconcile (crates/venues/src/crystal/venue/reconcile.rs); Submit-reject policy (crates/strategy/src/submit_reject_policy.rs); Reject classification (crates/execution/src/reject.rs)
- Locations: `crates/venues/src/crystal/venue/reconcile.rs:425`, `crates/venues/src/crystal/venue/reconcile.rs:33`, `crates/execution/src/reject.rs:92`, `crates/strategy/src/submit_reject_policy.rs:223`, `crates/strategy/src/submit_reject_policy.rs:74`, `crates/strategy/src/engine.rs:737`, `crates/venues/src/crystal/venue.rs:276`, `docs/venues/order-entry/crystal.md:42`

The Crystal adapter does not decode the cause of a reverted transaction and reports each one as `RejectReason::Reverted`, which has the kind `Unexpected`. The docs say that a post-only order that crosses reverts on chain, so on Crystal such rejects count toward the stop at six rejects in 10 s, while other venues report `PostOnlyWouldCross` (kind `Expected`), which that stop ignores. A market participant who places small orders that cross the next quotes of a Quoter, or a fast market, can thus put the strategy in `Stopped` mode.

**Impact.** The strategy goes to `Stopped` mode and cancels its orders until an operator sets a mode. The stop is fail-safe. Each reverted submit also costs the strategy gas.

**Evidence.**

- `crates/venues/src/crystal/venue/reconcile.rs:425`: `RejectReason::Reverted("Crystal transaction reverted".to_owned())` The function `reverted()` gives the same reason for each failed receipt. Lines 30 and 33 use it for a replace and for a submit.
- `crates/strategy/src/submit_reject_policy.rs:223`: `if kind == RejectKind::Expected {` Only `Expected` rejects return before the Actor burst count. crates/execution/src/reject.rs:92 gives `Reverted` the kind `Unexpected`, and line 74 sets the threshold to 6.

**Recommendation.** In `reconcile::apply` (crates/venues/src/crystal/venue/reconcile.rs:24), find the cause of a reverted post-only submit, for example with an `eth_call` of the same call at the block before, and report a cross as `RejectReason::PostOnlyWouldCross`. As a smaller change, classify the reverted submit as a cross when the book at the receipt block has an opposite order at or through the order price. Confirm the on-chain result of a crossing post-only submit on testnet, and add a Crystal test that shows that six such rejects in 10 s do not stop the strategy.

**Verification.** One verifier examined the weakness and confirmed each code fact. The verifier corrected the attack path: the side block makes six counted rejects harder to get, a successful replace that does not rest is already `Expected`, and the on-chain result of a crossing plain submit comes from the docs only. If such a submit succeeds with no placement, the adapter returns an error instead (crates/venues/src/crystal/venue/reconcile.rs:278).

<a id="chn-34"></a>
### CHN-34 · Low · The KURU2 receipt reader finds Relay outcome logs by topic only and does not check the address that emits them

- Severity: Low. Status: Verified. Category: trust-in-external-data.
- Components: KURU2 receipt reader (crates/venues/src/kuru/v2/receipt.rs); KURU2 receipt poller
- Locations: `crates/venues/src/kuru/v2/receipt.rs:442`, `crates/venues/src/kuru/v2/receipt.rs:321`, `crates/venues/src/kuru/v2/receipt.rs:459`, `crates/venues/src/kuru/mod.rs:1102`, `crates/venues/src/kuru/sync_send.rs:118`

`relayed_intent_outcomes` selects logs by `topic0` only and does not compare `log.address` with the address of the Relay wrapper. A contract that runs in the transaction of the strategy and emits the failure topic makes `events_from_receipt` return a reject for each leg after the reader has already marked the slots as rested. The direct send path uses the same function, although no Relay wrapper runs there. The repository does not show that a third party can run such code in the transaction.

**Impact.** The strategy gets rejects for orders that rest or fill, so the slot stays occupied and no order record names the order. With two such logs in one receipt, the receipt poller reports a fatal error and the strategy stops. The effect on the position of the strategy is not confirmed.

**Evidence.**

- `crates/venues/src/kuru/v2/receipt.rs:442`: `receipt.logs.iter().filter(|log| {` The filter at lines 442 to 448 compares only `log.topic0` with the two outcome topics. The comment at line 427 names the wrapper address, but no code uses it.
- `crates/venues/src/kuru/v2/receipt.rs:43`: `if !log.address.eq_ignore_ascii_case(&ctx.market_address) {` For comparison, the same reader takes market records only from the market address.

**Recommendation.** Pin the Relay wrapper address for each chain and require `log.address` to match it in `relayed_intent_outcomes` (crates/venues/src/kuru/v2/receipt.rs). Do not run the `relayed_intent_failure` check in `events_from_receipt` for a direct send.

**Verification.** One verifier examined the weakness and confirmed the code facts with changes. The verifier removed the hostile RPC endpoint as an attacker (it supplies the full receipt), limited the fatal error for two logs to the receipt poller, added the shutdown sweep as a partial mitigation, and marked the wrong-position impact as not proven.

<a id="chn-35"></a>
### CHN-35 · Low · The KURU2 receipt reader reports an unknown operation outcome as an ended order, also when the receipt has a live record of the account

- Severity: Low. Status: Verified. Category: trust-in-external-data.
- Components: KURU2 receipt reader (crates/venues/src/kuru/v2/receipt.rs); KURU2 packed record decoder (crates/venues/src/kuru2/packed.rs); KURU2 held fills (crates/runtime/src/bin/algo_mm_bot/kuru_live.rs)
- Locations: `crates/venues/src/kuru/v2/receipt.rs:238`, `crates/venues/src/kuru/v2/receipt.rs:71`, `crates/venues/src/kuru/v2/receipt.rs:57`, `crates/venues/src/kuru/v2/receipt.rs:387`, `crates/venues/src/kuru2/packed.rs:64`, `crates/runtime/src/lib.rs:149`, `crates/runtime/src/bin/algo_mm_bot/kuru_live.rs:182`

In `leg_events`, a `Place` leg with an outcome other than `PostOnlyNotPlaced`, `Rested`, or `Filled` goes to a catch-all arm that reports `Accepted` with the transaction hash and then `Expired`. This arm includes `Outcome::Unknown` and does not examine `result.rested`. If a KURU2 contract revision adds an outcome code for an order that rests, the order stays on the book with no order record and no cancel, and its fills are dropped after 30 s, so the position and the position limits become wrong.

**Impact.** Orders rest on the book with no order record and no cancel, and each quote update can add one more until the slots are full. Fills of these orders do not get to the position, the PnL, or the position limits until the process ends.

**Evidence.**

- `crates/venues/src/kuru/v2/receipt.rs:238`: `Some(_) => std::iter::once(accepted(tx_hash.clone()))` The catch-all arm (lines 238 to 241) adds `expired` and does not read `result.rested`. Line 71 stores the live record for the same operation.
- `crates/venues/src/kuru2/packed.rs:64`: `other => Self::Unknown(other),` The decoder keeps a code that it does not know. No order entry code stops on `Outcome::Unknown`.

**Recommendation.** In `leg_events` (crates/venues/src/kuru/v2/receipt.rs:216), list each known outcome explicitly. For `Outcome::Unknown(_)`, return a fatal error so that the strategy stops and the sweep runs. In each arm that reports `Expired`, first check `result.rested`: if a live record of the account exists, report `Accepted` with the numeric order ID and no `Expired`, or stop.

**Verification.** One verifier examined the weakness and confirmed the code path, with no corrections. The verifier stated that the trigger is hypothetical (a future contract revision) and that the slot book and the startup and shutdown cancels limit the duration.

<a id="chn-36"></a>
### CHN-36 · Low · The KURU2 startup cancel does not fence each intent of an earlier run, and the shutdown sweep trusts the host clock

- Severity: Low. Status: Verified. Category: other.
- Components: KURU2 startup cancel (crates/venues/src/kuru/v2/startup.rs, crates/venues/src/resting_at_startup.rs); KURU2 shutdown sweep (crates/venues/src/kuru/v2/shutdown.rs); Relay send (crates/venues/src/kuru/v2/relay_send.rs)
- Locations: `crates/venues/src/resting_at_startup.rs:76`, `crates/venues/src/kuru/v2/relay_send.rs:407`, `crates/venues/src/kuru/v2/startup.rs:216`, `crates/venues/src/kuru/v2/relay_send.rs:113`, `crates/venues/src/kuru/v2/shutdown.rs:100`, `docs/venues/order-entry/kuru2.md:112`

After a hard stop, a new run sends no cancel intent when no slot holds an order, and a cancel that it does send is signed with the first trading key only, so an intent that an earlier run left in flight can land after the slot read and place an order that the new run does not track. `KURU_RELAY_DEADLINE_SECS` has no upper limit, which widens this window. The shutdown sweep waits for the latest deadline plus 2 s on the host clock, not on a finalized block time as the lost-reply path does, and its total time can exceed the documented `TimeoutStopSec=60`.

**Impact.** One or a few orders rest that the new run does not track, until the next startup cancel. The documentation states that the startup cancel fences off the last run, which is true only for the first trading key and only when a cancel is sent.

**Evidence.**

- `crates/venues/src/resting_at_startup.rs:76`: `if orders.is_empty() {` With no resting order at the read, the function returns and sends no cancel intent, so no later nonce fences the earlier intents.
- `crates/venues/src/kuru/v2/shutdown.rs:100`: `let quiet_at = UNIX_EPOCH + Duration::from_secs(latest_deadline) + BLOCK_TIME_MARGIN;` The sweep wait uses the host clock and a 2 s margin.

**Recommendation.** In `cancel_kuru2_resting_at_startup` (crates/venues/src/kuru/v2/startup.rs), wait until a finalized block time is past the maximum intent deadline of an earlier run, or send a no-op intent with each trading key before the slot read. Set an upper limit for `KURU_RELAY_DEADLINE_SECS` in crates/venues/src/kuru/v2/relay_send.rs, for example 30 s. In crates/venues/src/kuru/v2/shutdown.rs, use the finalized block time as crates/venues/src/kuru/v2/lost_intent.rs does. Correct the fence statement in docs/venues/order-entry/kuru2.md and add the sweep time to the `TimeoutStopSec` guidance.

**Verification.** One verifier examined the weakness and confirmed it at severity low with no corrections. The verifier did not check the statement that the fills of such an order are dropped, so this entry does not make that statement.

**Related entries.** [CHN-27](#chn-27), [CHN-28](#chn-28)

<a id="chn-37"></a>
### CHN-37 · Low · The Perpl adapter reports a liquidator cancel as an expiry and does not detect a liquidation or a position that the fills do not explain

- Severity: Low. Status: Verified. Category: risk-control-bypass.
- Components: Perpl order entry event decoder (crates/venues/src/perpl/events.rs); Perpl receipt reconcile (crates/venues/src/perpl/venue/reconcile.rs); Starting position read (crates/runtime/src/venue_position.rs)
- Locations: `crates/venues/src/perpl/events.rs:37`, `crates/venues/src/perpl/venue/reconcile.rs:449`, `crates/venues/src/perpl/events.rs:206`, `crates/venues/src/perpl/events.rs:287`, `crates/runtime/src/venue_position.rs:27`, `crates/runtime/src/bin/algo_mm_bot/multi_venue.rs:477`, `docs/venues/order-entry/perpl.md:119`, `AGENTS.md:225`

The Perpl decoder maps `OrderCancelledByLiquidator` to a plain removal, and reconcile reports it as `OrderEvent::Expired`; no filter asks for position or liquidation logs, and the account position is read only at startup. After a liquidation the strategy keeps the position from its own fills, so its position limits, skew, and PnL use a false position until a restart. The repository rule for trading venues says that a liquidation or a position that the fills do not explain is fatal, and the other perpetual adapters obey it.

**Impact.** The Quoter places orders around a position that the account does not have. The position error is at most the liquidated position, which the position limit bounds. The liquidation is the primary loss and this weakness does not cause it.

**Evidence.**

- `crates/venues/src/perpl/events.rs:37`: `"OrderCancelledByLiquidator(uint256,uint256,uint256,uint256)",` A member of REMOVALS (line 29), so the decoder gives `PerplEvent::Removed` and keeps no record of the cause.
- `crates/venues/src/perpl/venue/reconcile.rs:449`: `events.push(OrderEvent::Expired {` Each removed order of the account becomes an expiry; no branch makes a liquidator cancel fatal.

**Recommendation.** In `decode` (crates/venues/src/perpl/events.rs), keep the cause of a removal, and in the removal loop of crates/venues/src/perpl/venue/reconcile.rs return a fatal error for `OrderCancelledByLiquidator` on this account, as the Hyperliquid, Lighter, and HelloTrade adapters do. Add the liquidation and position events of the exchange to `others_topics` and `all_topics` and stop on one for this account. Read the account position at a regular interval and stop when it differs from the starting position plus the fills. Update docs/venues/order-entry/perpl.md:119 at the same time.

**Verification.** Two verifiers examined the weakness and both confirmed the missing liquidation handler and the missing position check; one gave medium and one gave low, and this entry takes low because the precondition is itself the large loss and the added impact is bounded. One verifier removed the administrator cancel from the weakness, because that cancel does not change the position and an expiry is the correct report; the repository does not contain the exchange contract, so the logs that a liquidation writes are not confirmed.

<a id="chn-38"></a>
### CHN-38 · Low · The blocking RPC client applies its timeout to the response head and to the body separately, so one on-chain send can run longer than MAX_SEND_DURATION

- Severity: Low. Status: Verified. Category: network-transport.
- Components: SyncSender (crates/venues/src/evm/sync_send.rs); JsonRpc client (crates/venues/src/evm/rpc.rs); Crystal and Perpl fatal sweep (crates/venues/src/crystal/mod.rs, crates/venues/src/perpl/mod.rs)
- Locations: `crates/venues/src/evm/rpc.rs:125`, `crates/venues/src/evm/rpc.rs:85`, `crates/venues/src/evm/sync_send.rs:43`, `crates/venues/src/evm/sync_send.rs:131`, `crates/venues/src/evm/sync_send.rs:267`, `crates/venues/src/evm/sync_send.rs:234`, `crates/venues/src/crystal/mod.rs:67`, `crates/venues/src/evm/transport.rs:244`

`JsonRpc::new` sets the timeout on the blocking reqwest client. reqwest 0.12.28 applies that timeout one time to the wait for the response head and one more time to the read of the body, so one call with the 10 s send timeout can last 20 s, and a send with its resend can last approximately 40 s. `MAX_SEND_DURATION` is 22 s, so `await_quiesced`, `send_and_await_receipt`, and the fatal sweep of Crystal and Perpl can continue while a send is in flight, and an order can rest after the sweep.

**Impact.** Code that uses 22 s as the longest send time continues while a send is in flight. The sweep after a fatal error can read the account before the transaction lands, and the order then rests with no strategy until the next start. A startup or sweep cancel can be reported as failed although it lands. The effect makes an existing gap larger (a send with no receipt); it is not a new source of fund loss alone.

**Evidence.**

- `crates/venues/src/evm/rpc.rs:125`: `builder = builder.timeout(timeout);` The timeout is a client timeout. `request.send()` (line 77) and `response.text()` (line 85) each get a new wait of this length.
- `crates/venues/src/evm/sync_send.rs:43`: `pub(crate) const MAX_SEND_DURATION: Duration = SYNC_SEND_TIMEOUT` Lines 43 to 45 set the limit to two times `SYNC_SEND_TIMEOUT` (10 s) plus 2 s. The comment on line 41 calls it the longest time that a send can run.

**Recommendation.** Give each JSON-RPC call a total deadline: set the timeout on the request with `request.timeout(...)` for all calls in crates/venues/src/evm/rpc.rs, or measure one deadline around `send()` and `text()`. Then calculate `MAX_SEND_DURATION` from that limit. In the fatal sweep of Crystal and Perpl, do not use an empty first read as the end condition while a send is in flight or unconfirmed.

**Verification.** One verifier examined the weakness and confirmed each code fact and the reqwest 0.12.28 behavior, with no corrections. The reqwest source files are outside the repository, so this entry does not cite them as locations.

<a id="chn-39"></a>
### CHN-39 · Low · With `onchain_blocks` set to `proposed`, KURU2 maker fills come from blocks that are not final, and no code corrects them

- Severity: Low. Status: Verified. Category: trust-in-external-data.
- Components: KURU2 maker fills from the live stream (proposed channel); algo_mm_bot market data subscription
- Locations: `crates/runtime/src/lib.rs:139`, `crates/runtime/src/bin/algo_mm_bot.rs:2102`, `crates/runtime/src/bin/algo_mm_bot/multi_venue.rs:384`, `docs/reference/market-data-spec/onchain-engine.md:190`, `docs/operations/live-strategies.md:387`

KURU2 maker fills come only from trades on the live stream. When `onchain_blocks` is `proposed`, the strategy takes these trades from the proposed channel, and the documentation states that no update retracts a trade of an abandoned proposal and that the trades of the finalized blocks that a resync replaces are not published. The position of the strategy can then include a fill that did not occur, or not include a fill that occurred, until the next restart.

**Impact.** The position accounting of the strategy is wrong by at most the quantity of one order for each event. No code compares the position or the slots with the account during a run, so the error stays until the next restart.

**Evidence.**

- `crates/runtime/src/bin/algo_mm_bot.rs:2102`: `true => config.onchain_blocks.channel(),` An on-chain feed subscribes to the channel that `onchain_blocks` selects, and the maker fills at crates/runtime/src/lib.rs:139-141 come from the trades on that feed.
- `docs/reference/market-data-spec/onchain-engine.md:190`: `- Consumers have already seen the abandoned block's trades, and no update` Lines 190 to 193 state that no update retracts such a trade and that the trades of replaced finalized blocks do not reach the channel.

**Recommendation.** For a venue that takes fills from the live stream, subscribe the fill path to the default channel and use the proposed channel only for the book. As an alternative, after each resync read the slots and the balances and compare them with the strategy state, and stop on a difference. State the limit in docs/venues/order-entry/kuru2.md.

**Verification.** One verifier examined the weakness and confirmed the code facts and the documentation quotes with no corrections. The verifier kept the severity at low because the setting is not the default, the natural rate is low, and the error is bounded by one order until the next restart.

**Related entries.** [CHN-02](#chn-02), [CHN-10](#chn-10), [REC-20](07-recorders.md#rec-20)

<a id="chn-40"></a>
### CHN-40 · Low · Fixed KURU2 gas limits let a market participant make an order that trades on arrival run out of gas

- Severity: Low. Status: Verified. Category: denial-of-service.
- Components: KURU2 direct gas limits (Kuru2Gas)
- Locations: `crates/venues/src/kuru/v2/mod.rs:623`, `crates/venues/src/kuru/v2/mod.rs:68`, `crates/venues/src/kuru/v2/mod.rs:142`, `crates/venues/src/kuru/v2/mod.rs:554`, `docs/venues/order-entry/kuru2.md:243`

With direct order entry, an IOC order uses the fixed limit `gas.ioc` and a packed call uses a fixed base plus a fixed amount for each leg. The limit does not change with the number of resting orders that the order can match, so many small resting orders at the best prices can make the call run out of gas, and the chain charges the full gas limit. The gas cost of each match is in the venue contract and is not measurable from the repository.

**Impact.** The order that trades on arrival fails and each try costs the full gas limit. The submit reject policy limits the tries and then stops the strategy, so the result is a bounded gas loss and possibly a stopped strategy.

**Evidence.**

- `crates/venues/src/kuru/v2/mod.rs:623`: `gas_limit: ctx.gas.ioc,` The IOC gas limit is a fixed setting (600,000 by default at line 68), independent of the book.
- `docs/venues/order-entry/kuru2.md:242`: `with no orders yet costs more than at one that has them. A crossing order` Lines 242 to 244 state that a crossing order that matches many small resting orders can need well over `packed_per_op`.

**Recommendation.** In the IOC and packed encoders of crates/venues/src/kuru/v2/mod.rs, calculate the gas limit of an order that can trade from its value divided by the market minimum value, or limit the IOC quantity so that the worst case stays in `gas.ioc`.

**Verification.** One verifier examined the weakness and confirmed the code facts with changes. The verifier added the submit reject policy as a mitigation, reduced the impact from an unlimited loop of sends to a bounded gas loss and a strategy stop, and removed the recommendation to count rejects because that control exists.

<a id="chn-41"></a>
### CHN-41 · Low · Perpl orders have no expiry, and the forwarded sweep has only the trading socket that failed

- Severity: Low. Status: Verified. Category: risk-control-bypass.
- Components: Perpl order encoding (crates/venues/src/perpl/abi.rs); Perpl forwarded sweep (crates/venues/src/perpl/mod.rs, crates/venues/src/perpl/forward/startup.rs, crates/venues/src/perpl/forward/socket.rs)
- Locations: `crates/venues/src/perpl/abi.rs:169`, `crates/venues/src/perpl/forward/socket.rs:135`, `crates/venues/src/perpl/forward/socket.rs:338`, `crates/venues/src/perpl/forward/startup.rs:129`, `crates/venues/src/perpl/mod.rs:168`, `docs/venues/order-entry/perpl.md:48`

Each direct Perpl order is encoded with an expiry block of 0, so a resting order never leaves the book by itself. In forwarded mode, a trading socket that cannot reconnect in 60 s stores a fault, and the sweep after that fatal error sends its cancels through the same forwarder, which returns the fault. No second cancel path and no order expiry remove the orders when the strategy process stops.

**Impact.** The orders stay on the book at old prices until an operator cancels them or starts the strategy again. The loss limit is the size of the resting orders.

**Evidence.**

- `crates/venues/src/perpl/abi.rs:169`: `uint_word(0),` The comment on line 168 reads `// expiryBlock: never.`
- `crates/venues/src/perpl/forward/socket.rs:135`: `if let Some(fault) = self.fault() {` `WsForwarder::send` returns the stored socket fault on line 136, so the cancels of the forwarded sweep are not sent.

**Recommendation.** Set a short `expiryBlock` in the Perpl order encoding (crates/venues/src/perpl/abi.rs:169) and renew it with each change, so that orders leave the book when the strategy process stops. Give `RestingForwardedOrders::cancel` (crates/venues/src/perpl/forward/startup.rs:129) a second path for the sweep, for example a new socket session. Send an alert when a sweep fails.

**Verification.** No verifier examined this weakness; it comes from one member with no verdict. The writer of this entry confirmed the expiry value, the fault check in `WsForwarder::send`, and the use of the forwarder by the forwarded sweep in the code, and did not confirm the attack path from start to end.

**Related entries.** [CHN-06](#chn-06), [CHN-22](#chn-22)

<a id="chn-42"></a>
### CHN-42 · Info · Perpl forwarded order entry uses unchecked narrowing and addition on values from the config and the venue API

- Severity: Info. Status: Verified. Category: memory-numeric-safety.
- Components: Perpl forwarded order entry (crates/venues/src/perpl/forward); Perpl runtime assembly (crates/runtime/src/perpl.rs); Config validation (crates/config/src/validation.rs)
- Locations: `crates/venues/src/perpl/forward/mod.rs:178`, `crates/runtime/src/perpl.rs:205`, `crates/config/src/validation.rs:1305`, `crates/venues/src/perpl/forward/startup.rs:24`, `crates/venues/src/perpl/venue/forwarding.rs:97`, `crates/venues/src/perpl/venue/forwarding.rs:165`, `crates/venues/src/perpl/forward/mod.rs:65`, `crates/venues/src/perpl/forward/socket.rs:240`

The config validation gives `venue.leverage` no upper limit, and `ForwardedOrder::frame` narrows the leverage from u128 to u64 with `as`, so a leverage of 2^64 hundredths becomes 0, which the exchange reads as its maximum leverage. The values `last_forwarded`, the heartbeat head, and `order_ttl_blocks` come from the venue API and go through unchecked `+` (which wraps in a release build) or have only a check for above 0. There is no effect with an honest API and a sensible config, and a person who controls the config or the API can already cause equal or larger effects.

**Impact.** With the crafted leverage, forwarded orders use the maximum leverage of the exchange and not the configured value. With extreme API values, request IDs and last blocks become wrong, the venue refuses requests, and requests can stay pending longer than the 30 s that the fatal sweep waits. No new capability results, because the config owner sets leverage and limits directly and the API can refuse or delay each request already.

**Evidence.**

- `crates/venues/src/perpl/forward/mod.rs:178`: `"lv": self.leverage_hdths as u64,` The cast truncates a u128 leverage of 2^64 hundredths to 0. Validation (crates/config/src/validation.rs:1305) and `leverage_hdths` (crates/runtime/src/perpl.rs:205) set no upper limit.
- `crates/venues/src/perpl/forward/startup.rs:24`: `now_ms().max(last_forwarded + 1)` Unchecked addition on a value from the venue API. The same pattern is at crates/venues/src/perpl/venue/forwarding.rs:97 and :165.

**Recommendation.** Give `venue.leverage` an upper limit in crates/config/src/validation.rs:1305 and in `leverage_hdths` (crates/runtime/src/perpl.rs:197). Use `u64::try_from` in `ForwardedOrder::frame` (crates/venues/src/perpl/forward/mod.rs:178) and return an error on failure. Use `checked_add` for `last_forwarded + 1` (crates/venues/src/perpl/forward/startup.rs:24, crates/venues/src/perpl/venue/forwarding.rs:97) and for the last block (crates/venues/src/perpl/venue/forwarding.rs:165). Give `order_ttl_blocks` an upper limit at crates/venues/src/perpl/forward/mod.rs:65, and calculate `FATAL_SWEEP_WAIT` from it.

**Verification.** One verifier examined the weakness, confirmed each quote and line number, and confirmed severity info with no corrections. The verifier added that the wrap of `last_forwarded + 1` causes refused requests only.

<a id="chn-43"></a>
### CHN-43 · Info · The Crystal adapter has no funded order on record, and no test verifies its call encodings against the chain

- Severity: Info. Status: Verified. Category: other.
- Components: Crystal order entry adapter (crates/venues/src/crystal/); Crystal order entry documentation (docs/venues/order-entry/crystal.md); Live config validation (crates/config/src/validation.rs)
- Locations: `docs/venues/order-entry/crystal.md:4`, `docs/venues/order-entry/crystal.md:185`, `crates/venues/src/crystal/abi.rs:241`, `crates/venues/src/crystal/abi.rs:159`, `crates/venues/src/crystal/venue.rs:318`, `crates/config/src/validation.rs:482`, `crates/venues/src/crystal/tests.rs:63`

The Crystal documentation states two times that no funded order went through the adapter, and the tests use hand-made logs and no receipt or call data from the chain. The IOC call sends three zero arguments that the code does not explain, and the IOC gas limit is not measured on Crystal. Config validation requires `post_only` only for a Quoter, thus an Aggressor on a Crystal venue can send the unmeasured IOC call; the fail-closed reconcile checks stop the venue when an event differs from the model, but they do not prevent a bad taker fill.

**Impact.** A wrong model of the contract stops the venue in most cases. A wrong IOC argument can cause a taker order with a result that the operator does not expect. The repository does not contain the Crystal contract, thus the code does not show that an encoding is wrong.

**Evidence.**

- `docs/venues/order-entry/crystal.md:185`: `- **Checked live**: no funded order has been placed through the adapter yet.` The documentation states that no funded order went through the adapter. Lines 4 to 5 state the same condition.
- `crates/venues/src/crystal/abi.rs:241`: `uint((2u128 << 56) | (internal << 68)),` The IOC encoder sends a flag word. The comment at lines 235 to 236 explains the exact-output mode and STP=2. The zero arguments at lines 242, 245, and 246 have no explanation.

**Recommendation.** Before the release, send each `CrystalCall` variant on the chain with minimum size and add the call data and receipts as fixtures in crates/venues/src/crystal/tests.rs. Add a comment at the `Self::Ioc` encoder in crates/venues/src/crystal/abi.rs that explains each zero argument, and measure `IOC_GAS`. Until then, make config validation in crates/config/src/validation.rs refuse an Aggressor on a Crystal venue, or require an explicit opt-in key in `CrystalVenueConfig` for live trading.

**Verification.** One verifier examined the weakness and confirmed it at severity info. The verifier corrected four points: the comment at crates/venues/src/crystal/abi.rs:157 is about gas limits and not about argument encoding, the flag word has a partial explanation, the post-only check does not cover an Aggressor that sends IOC orders, and the example of a missing amount limit is a hypothesis because the encoder sends a price limit.

<a id="chn-44"></a>
### CHN-44 · Info · The on-chain clientOrderId of KURU2 is an unsalted hash of the internal order IDs

- Severity: Info. Status: Verified. Category: information-disclosure.
- Components: KURU2 order entry call encoding (crates/venues/src/kuru/v2); Order manager internal order ID format (crates/execution); docs/glossary.md
- Locations: `crates/venues/src/kuru/v2/mod.rs:229`, `crates/venues/src/kuru/v2/mod.rs:232`, `crates/venues/src/kuru/v2/mod.rs:550`, `crates/venues/src/kuru/v2/startup.rs:312`, `crates/execution/src/manager.rs:614`, `crates/venues/src/kuru2/packed.rs:14`, `docs/glossary.md:340`

The function `client_order_id_word` sets the on-chain `clientOrderId` to the Keccak-256 hash of the internal order IDs of the call, with no secret or salt. An internal order ID has a known format (strategy ID, actor ID, side, counter), and the startup cancel and the shutdown cancel hash the constant strings `startup-cancel` and `shutdown-cancel`. A reader of the public chain can thus confirm a guessed strategy ID and actor ID, read the order counter, and find each start and stop of a strategy process, although the glossary says that venues never see the internal order ID.

**Impact.** A reader confirms guessed strategy and actor names, reads the order counter of a run, and finds the accounts that use this framework with their start and stop times. No funds, keys, or controls are at risk. The orders and fills of the account are public on chain already.

**Evidence.**

- `crates/venues/src/kuru/v2/mod.rs:232`: `hasher.update(id.as_str().as_bytes());` The hash input is only the internal order ID bytes and a zero byte. There is no key or salt.
- `crates/venues/src/kuru/v2/startup.rs:312`: `let id = InternalOrderId::new(format!("{}-cancel", self.moment));` The startup cancel and the shutdown cancel hash a constant string, so their `clientOrderId` values are the same for every user of the framework.

**Recommendation.** In `client_order_id_word` (crates/venues/src/kuru/v2/mod.rs:229), put a random secret for each run into the hash (a keyed hash), or use a random 32-byte value for each call and keep the map to the internal order IDs in the strategy process and the post-trade records. Use the same function for the startup cancel and the shutdown cancel in crates/venues/src/kuru/v2/startup.rs:312. Correct the sentence at docs/glossary.md:340 to say that a venue can see a hash of the ID.

**Verification.** One verifier examined the weakness and confirmed it at severity info; a second reviewer reported the same weakness independently. The verifier corrected one point: the venue sees a hash of the internal order ID and not the ID, so the glossary sentence is wrong only for an ID that a reader can guess, and the fixed hashes add only a small increment.

<a id="chn-45"></a>
### CHN-45 · Info · Perpl direct order entry does not detect forwarded requests for the account, and the docs do not tell the operator to revoke forwarding

- Severity: Info. Status: Verified. Category: other.
- Components: Perpl order entry, direct mode: log filter and startup checks (crates/venues/src/perpl); EVM transport outside-sender check (crates/venues/src/evm/transport.rs); docs/venues/order-entry/perpl.md
- Locations: `crates/venues/src/perpl/rpc.rs:421`, `crates/venues/src/perpl/events.rs:185`, `crates/venues/src/perpl/rpc.rs:138`, `crates/venues/src/evm/transport.rs:428`, `docs/venues/order-entry/perpl.md:6`, `docs/venues/order-entry/perpl.md:276`, `docs/venues/order-entry/perpl.md:166`

In direct order entry, the Perpl venue subscribes only to maker fills and removals, checks only the wallet nonce for outside activity, and reads no forwarding permission at startup. If the account allowed order forwarding earlier and an API key is still valid, the holder of that key can cancel orders or send an IOC through the venue API, and the strategy gets no event, so its position can be wrong with no error. The doc page says that a change of mode needs only a config edit and a restart, and it does not tell the operator to delete the API key or to call `allowOrderForwarding(false)`.

**Impact.** The rule of one wallet for one strategy has no check for this path in direct mode. An IOC through the API changes the position with no event for the venue, so position accounting can drift without an error. The trust in the forwarder of the exchange also stays after a change back to direct mode, and the doc page does not say so.

**Evidence.**

- `crates/venues/src/perpl/rpc.rs:421`: `LogTopics(vec![others_topics()])` The direct transport filter has only the maker fill and removal topics (crates/venues/src/perpl/events.rs:185). Request logs, placements, cancels, and taker fills of a forwarded request do not reach the venue.
- `docs/venues/order-entry/perpl.md:276`: `2. **Allow forwarding once**, from the owner wallet:` The docs give only the `allowOrderForwarding(true)` step. No text tells the operator to turn the permission off or to delete the API key when the mode goes back to direct.

**Recommendation.** Add a step to docs/venues/order-entry/perpl.md: on a change back to direct mode, delete the API key and call `allowOrderForwarding(false)` from the owner wallet. In direct startup (`check_market_and_account` in crates/venues/src/perpl/rpc.rs), read the forwarding permission of the account into `ChainAccount` and refuse to start when it is on.

**Verification.** One verifier examined the weakness and confirmed it at severity info with no corrections. The verifier noted that the doc page does say that the administrator of the exchange submits forwarded orders, and that the repository does not contain the exchange contract, so what the forwarder can do without an API key is not confirmed.
